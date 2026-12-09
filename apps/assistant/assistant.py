"""Chat sidecar. The Rust server starts this process and reads server-sent events."""

from __future__ import annotations

import json
import os
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer

import httpx

BIND = os.environ.get("ASSISTANT_BIND", "127.0.0.1")
PORT = int(os.environ.get("ASSISTANT_PORT", "8790"))
LLM_BASE = os.environ.get("LLM_BASE_URL", "http://127.0.0.1:11434/v1").rstrip("/")
LLM_MODEL = os.environ.get("LLM_MODEL", "llama3.2")
LLM_API_KEY = os.environ.get("LLM_API_KEY", "")

TOOLS = [
    {
        "type": "function",
        "function": {
            "name": "recurring_purchases",
            "description": "List saved recurring rules and payees that show up in more than one month.",
            "parameters": {"type": "object", "properties": {}},
        },
    },
    {
        "type": "function",
        "function": {
            "name": "debt_summary",
            "description": "List credit cards and loans and the amount still owed, in cents.",
            "parameters": {"type": "object", "properties": {}},
        },
    },
    {
        "type": "function",
        "function": {
            "name": "budget_versus_actual",
            "description": "Planned and actual amounts for one month. Amounts are integer cents.",
            "parameters": {
                "type": "object",
                "properties": {
                    "period": {"type": "string", "description": "YYYY-MM. Omit for the current month."}
                },
            },
        },
    },
    {
        "type": "function",
        "function": {
            "name": "propose_budget",
            "description": "Suggest a monthly plan. This does not save it. The person can apply it in the app.",
            "parameters": {
                "type": "object",
                "properties": {
                    "period": {"type": "string"},
                    "lines": {
                        "type": "array",
                        "items": {
                            "type": "object",
                            "properties": {
                                "category_id": {"type": "string"},
                                "planned_cents": {"type": "integer"},
                            },
                            "required": ["category_id", "planned_cents"],
                        },
                    },
                },
                "required": ["period", "lines"],
            },
        },
    },
]


def tool_request(name: str, arguments: dict, tool_base: str, token: str) -> tuple[str, dict | None]:
    headers = {"X-Internal-Token": token}
    proposal = None
    with httpx.Client(timeout=30) as client:
        if name == "recurring_purchases":
            response = client.get(f"{tool_base}/internal/tools/recurring", headers=headers)
        elif name == "debt_summary":
            response = client.get(f"{tool_base}/internal/tools/debt", headers=headers)
        elif name == "budget_versus_actual":
            period = arguments.get("period")
            params = {"period": period} if period else None
            response = client.get(f"{tool_base}/internal/tools/budget", headers=headers, params=params)
        elif name == "propose_budget":
            proposal = {
                "period": arguments.get("period"),
                "lines": arguments.get("lines") or [],
            }
            return json.dumps({"shown_to_user": True, "proposal": proposal}), proposal
        else:
            return json.dumps({"error": f"unknown tool {name}"}), None
        response.raise_for_status()
        return response.text, proposal


def complete(messages: list, currency: str) -> dict:
    headers = {"Content-Type": "application/json"}
    if LLM_API_KEY:
        headers["Authorization"] = f"Bearer {LLM_API_KEY}"
    system = (
        "You are a budget assistant for one person's local ledger. "
        f"The currency is {currency}. Amounts from tools are integer cents. "
        "Call a tool before you state a balance, a recurring payee, or a budget number. "
        "Do not invent figures. A debt payment is not new spending. "
        "To suggest a plan, call propose_budget and also explain it in a sentence."
    )
    payload = {
        "model": LLM_MODEL,
        "temperature": 0.2,
        "messages": [{"role": "system", "content": system}, *messages],
        "tools": TOOLS,
    }
    with httpx.Client(timeout=120) as client:
        response = client.post(f"{LLM_BASE}/chat/completions", headers=headers, json=payload)
        response.raise_for_status()
        return response.json()


def run_turn(body: dict, write) -> None:
    messages = list(body.get("messages") or [])
    tool_base = str(body.get("tool_base") or "").rstrip("/")
    token = str(body.get("token") or "")
    currency = str(body.get("currency") or "USD")
    try:
        for _ in range(4):
            result = complete(messages, currency)
            message = result["choices"][0]["message"]
            tool_calls = message.get("tool_calls") or []
            if not tool_calls:
                text = message.get("content") or ""
                for start in range(0, max(len(text), 1), 48):
                    piece = text[start : start + 48]
                    if piece:
                        write({"delta": piece})
                if not text:
                    write({"delta": "I could not produce an answer from the ledger."})
                return
            messages.append(message)
            for call in tool_calls:
                function = call.get("function") or {}
                name = function.get("name") or ""
                raw_args = function.get("arguments") or "{}"
                try:
                    arguments = json.loads(raw_args) if isinstance(raw_args, str) else raw_args
                except json.JSONDecodeError:
                    arguments = {}
                content, proposal = tool_request(name, arguments, tool_base, token)
                if proposal is not None:
                    write({"proposal": proposal})
                messages.append(
                    {
                        "role": "tool",
                        "tool_call_id": call.get("id"),
                        "content": content,
                    }
                )
        write({"delta": "I stopped after several lookups without a final answer."})
    except Exception as exc:  # noqa: BLE001 - the sidecar must return a readable failure
        write({"delta": f"The assistant could not finish: {exc}"})


class Handler(BaseHTTPRequestHandler):
    def do_POST(self) -> None:  # noqa: N802
        if self.path != "/chat":
            self.send_error(404)
            return
        length = int(self.headers.get("Content-Length") or "0")
        body = json.loads(self.rfile.read(length) or b"{}")
        self.send_response(200)
        self.send_header("Content-Type", "text/event-stream")
        self.send_header("Cache-Control", "no-cache")
        self.end_headers()

        def write(payload: dict) -> None:
            encoded = f"data: {json.dumps(payload)}\n\n".encode()
            self.wfile.write(encoded)
            self.wfile.flush()

        run_turn(body, write)
        write({"done": True})

    def log_message(self, fmt: str, *args) -> None:
        print(f"assistant: {self.address_string()} {fmt % args}")


def main() -> None:
    server = ThreadingHTTPServer((BIND, PORT), Handler)
    print(f"assistant listening on http://{BIND}:{PORT}")
    server.serve_forever()


if __name__ == "__main__":
    main()
