use std::path::PathBuf;
use std::process::Stdio;
use std::time::Duration;

use axum::response::sse::{Event, Sse};
use futures::StreamExt;
use serde::Deserialize;
use serde_json::{json, Value};
use tokio::io::{AsyncBufReadExt, BufReader};
use tokio::net::TcpStream;
use tokio::process::Command;
use tokio_stream::wrappers::ReceiverStream;

use crate::{error, ApiError, AppState};

#[derive(Deserialize)]
pub struct ChatRequest {
    pub thread_id: Option<String>,
    pub message: String,
}

pub async fn chat(
    state: AppState,
    request: ChatRequest,
) -> Result<Sse<ReceiverStream<Result<Event, std::convert::Infallible>>>, ApiError> {
    let message = request.message.trim().to_string();
    if message.is_empty() {
        return Err(error(axum::http::StatusCode::BAD_REQUEST, "a message is required"));
    }
    let thread_id = request
        .thread_id
        .filter(|value| !value.trim().is_empty())
        .unwrap_or_else(|| uuid::Uuid::new_v4().to_string());
    {
        let db = state.lock_db()?;
        db.save_chat_message(&thread_id, "user", &message)?;
    }
    let history = {
        let db = state.lock_db()?;
        db.list_chat(&thread_id)?
    };
    let currency = {
        let db = state.lock_db()?;
        db.settings()?.currency
    };
    ensure_sidecar(&state).await?;
    let payload = json!({
        "currency": currency,
        "messages": history.iter().map(|item| json!({
            "role": item.role,
            "content": item.body
        })).collect::<Vec<_>>(),
        "tool_base": format!("http://127.0.0.1:{}", state.port),
        "token": state.internal_token,
    });
    let response = state
        .http
        .post(format!("http://127.0.0.1:{}/chat", state.assistant_port))
        .json(&payload)
        .send()
        .await
        .map_err(|_| error(axum::http::StatusCode::SERVICE_UNAVAILABLE, "The assistant is unavailable."))?;
    if !response.status().is_success() {
        return Err(error(
            axum::http::StatusCode::SERVICE_UNAVAILABLE,
            "The assistant is unavailable.",
        ));
    }
    let (sender, receiver) = tokio::sync::mpsc::channel(32);
    let _ = sender
        .send(Ok(Event::default().json_data(json!({"thread_id": thread_id})).unwrap()))
        .await;
    let db = state.db.clone();
    tokio::spawn(async move {
        let mut body = response.bytes_stream();
        let mut buffer = String::new();
        let mut assistant = String::new();
        while let Some(chunk) = body.next().await {
            let Ok(chunk) = chunk else { break };
            buffer.push_str(&String::from_utf8_lossy(&chunk));
            while let Some(index) = buffer.find("\n\n") {
                let raw = buffer[..index].to_string();
                buffer.drain(..index + 2);
                if let Some(data) = raw.strip_prefix("data:") {
                    let data = data.trim();
                    if let Ok(value) = serde_json::from_str::<Value>(data) {
                        if let Some(delta) = value.get("delta").and_then(Value::as_str) {
                            assistant.push_str(delta);
                        }
                        let _ = sender
                            .send(Ok(Event::default().json_data(value).unwrap_or_else(|_| Event::default().data(data))))
                            .await;
                    }
                }
            }
        }
        if !assistant.is_empty() {
            if let Ok(db) = db.lock() {
                let _ = db.save_chat_message(&thread_id, "assistant", &assistant);
            }
        }
    });
    Ok(Sse::new(ReceiverStream::new(receiver)))
}

async fn ensure_sidecar(state: &AppState) -> Result<(), ApiError> {
    if sidecar_ready(state.assistant_port).await {
        return Ok(());
    }
    let _guard = state.assistant_lock.lock().await;
    if sidecar_ready(state.assistant_port).await {
        return Ok(());
    }
    let script = assistant_script();
    if !script.exists() {
        return Err(error(
            axum::http::StatusCode::SERVICE_UNAVAILABLE,
            "The assistant is unavailable.",
        ));
    }
    let python = std::env::var("ASSISTANT_PYTHON").unwrap_or_else(|_| "python".into());
    let mut command = Command::new(python);
    command
        .arg(&script)
        .env("ASSISTANT_PORT", state.assistant_port.to_string())
        .env("ASSISTANT_BIND", "127.0.0.1")
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .kill_on_drop(false);
    let mut child = command.spawn().map_err(|_| {
        error(
            axum::http::StatusCode::SERVICE_UNAVAILABLE,
            "The assistant is unavailable.",
        )
    })?;
    tokio::spawn(async move {
        if let Some(stderr) = child.stderr.take() {
            let mut lines = BufReader::new(stderr).lines();
            while let Ok(Some(line)) = lines.next_line().await {
                eprintln!("assistant: {line}");
            }
        }
        let _ = child.wait().await;
    });
    for _ in 0..30 {
        if sidecar_ready(state.assistant_port).await {
            return Ok(());
        }
        tokio::time::sleep(Duration::from_millis(100)).await;
    }
    Err(error(
        axum::http::StatusCode::SERVICE_UNAVAILABLE,
        "The assistant is unavailable.",
    ))
}

async fn sidecar_ready(port: u16) -> bool {
    TcpStream::connect(("127.0.0.1", port)).await.is_ok()
}

fn assistant_script() -> PathBuf {
    if let Ok(path) = std::env::var("ASSISTANT_SCRIPT") {
        return PathBuf::from(path);
    }
    let from_cwd = PathBuf::from("apps/assistant/assistant.py");
    if from_cwd.exists() {
        return from_cwd;
    }
    std::env::current_exe()
        .ok()
        .and_then(|path| path.parent().map(|dir| dir.join("assistant").join("assistant.py")))
        .unwrap_or(from_cwd)
}
