#!/bin/sh
set -eu
ROOT=$(CDPATH= cd -- "$(dirname "$0")/.." && pwd)
DATA="${XDG_DATA_HOME:-$HOME/.local/share}/budget"
mkdir -p "$DATA"

VENV="$ROOT/.venv"
if [ ! -x "$VENV/bin/python" ]; then
  python3 -m venv "$VENV"
  "$VENV/bin/python" -m pip install -r "$ROOT/apps/assistant/requirements.txt"
fi

export BUDGET_BIND=127.0.0.1
export BUDGET_PORT=8787
export BUDGET_DATA_DIR="$DATA"
export ASSISTANT_PYTHON="$VENV/bin/python"
export ASSISTANT_SCRIPT="$ROOT/apps/assistant/assistant.py"

cd "$ROOT"
cargo run -p server &
SERVER_PID=$!
trap 'kill "$SERVER_PID"' EXIT INT TERM

cd "$ROOT/apps/app"
if flutter devices | grep -q linux; then
  flutter run -d linux
elif flutter devices | grep -q macos; then
  flutter run -d macos
else
  echo "No Linux or macOS Flutter device is available."
  exit 1
fi
