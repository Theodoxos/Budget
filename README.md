# Budget

A local budgeting app. The Flutter client talks to a Rust server. The server owns one SQLite file.

The product rules are in [documents/requirements.md](documents/requirements.md). The phase plan is in [documents/implementation-plan.md](documents/implementation-plan.md).

## Run on this machine

Two terminals, from the repository root:

```
cargo run -p server
```

```
flutter run -d windows
```

Run the second command from `apps/app`. The app calls `http://127.0.0.1:8787`. On Windows, plugin builds need Developer Mode so Flutter can create symlinks (`start ms-settings:developers`). The same UI is also served by the server after `flutter build web` when `BUDGET_WEB_DIR` points at `apps/app/build/web`.

The server listens on localhost. The database file is `data/budget.db`. The first start creates the tables in that file. If the file is missing, the server creates it.

`scripts/run-desktop.ps1` starts the server with the database under `%APPDATA%\Budget` and launches the Windows app. `scripts/run-desktop.sh` does the same for Linux or macOS, using `~/.local/share/budget`.

## Server settings

| Variable | Default | Purpose |
| --- | --- | --- |
| `BUDGET_BIND` | `127.0.0.1` | Address the server listens on |
| `BUDGET_PORT` | `8787` | Port |
| `BUDGET_DATA_DIR` | `data` | Directory that contains `budget.db` |
| `BUDGET_PASSWORD` | empty | Required when the bind address is not localhost |
| `BUDGET_WEB_DIR` | empty | Folder of the Flutter web build to serve |
| `ASSISTANT_PYTHON` | `python` | Interpreter for the chat sidecar |
| `ASSISTANT_SCRIPT` | `apps/assistant/assistant.py` | Sidecar script |
| `LLM_BASE_URL` | `http://127.0.0.1:11434/v1` | OpenAI-compatible chat API, including Ollama |
| `LLM_MODEL` | `llama3.2` | Model name |
| `LLM_API_KEY` | empty | Key for a hosted model |

`GET /health` returns `{"status":"ok"}` and does not require the password. Every other route does, when a password is set. Send it as `Authorization: Bearer <password>`.

## Chat sidecar

From the repository root:

```
python -m venv .venv
.venv\Scripts\python -m pip install -r apps\assistant\requirements.txt
```

The server starts the sidecar on `127.0.0.1:8790` when a chat message arrives. The sidecar calls read-only tool routes. It does not open the database. If Python or the model is unavailable, budgeting still works and chat reports that the assistant is unavailable.

## Docker

Set a password, then:

```
docker compose up --build
```

The compose file publishes port 8787 and stores the database in the `budget-data` volume. Open `http://127.0.0.1:8787` and enter that password in the app.

## CSV import

Required columns: `date`, `payee`, `amount`, `account`. Optional: `kind`, `category`. See the requirements for the rules.
