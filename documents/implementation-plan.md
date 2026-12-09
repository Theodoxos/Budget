# Implementation plan

A local budgeting app. Flutter is the client. A Rust server (Axum) owns one SQLite file. Chat, added last, is a Python sidecar that calls read-only Rust routes. [Actual](https://github.com/actualbudget/actual) is a product reference, not the codebase to fork. The budget rules come from Phase 1 requirements, so this plan does not assume envelope budgeting.

```mermaid
flowchart LR
  flutterApp[Flutter app]
  server[Rust server]
  db[(SQLite file)]
  assistant[Python sidecar]
  banks[Banks]
  llm[LLM]
  flutterApp --> server
  server --> db
  server --> assistant
  assistant -->|"read-only tools"| server
  assistant --> llm
  server --> banks
```

Money, once the schema exists, is `i64` minor units. Dates are `YYYY-MM-DD`. Budget periods are `YYYY-MM`.

## Phase 1: Planning

Scaffold a runnable shell, then write down the product before any tables exist.

**Project scaffold** in the repository root:

```
Cargo.toml
crates/core         empty library, reserved for budget rules
crates/db           empty library, reserved for schema and SQLite access
apps/server         Axum, GET /health only, bound to 127.0.0.1
apps/app            Flutter on Windows
data/budget.db      valid empty SQLite file, no application tables
documents/          this plan and later requirements
README.md           how to run the server and the app
```

- Home screen: app name and a button that calls `/health` and shows the status or a connection error.
- Second screen: static placeholder, opened from home.
- No database driver. No code opens, reads, or writes `data/budget.db`. The server still starts if the file is missing.
- Run with `cargo run -p server` and `flutter run -d windows` from `apps/app`.

**Requirements gathering** produces [documents/requirements.md](requirements.md). Phase 2 does not start until this file describes:

- Accounts, including debt, and how a payment differs from spending
- Categories and the budget period
- Transactions, transfers, and what “recurring” means
- The screens and the form those screens should follow
- Currency, and that one person uses the file

## Phase 2: Backend development

Turn the requirements into a database and an API. The Flutter UI in this phase only proves the API. Polished screens are Phase 3.

**Database definition**

- Migrations in `crates/db`, applied by the server on startup, using rusqlite with bundled SQLite.
- Tables follow `documents/requirements.md`. WAL mode. The file stays at `data/budget.db` in dev.
- Budget math lives in `crates/core` with Rust tests.

**Rust server**

- Axum routes for the entities in the requirements (create, list, update).
- JSON in and out. The server is the only process that opens the file.
- Still bound to `127.0.0.1`.

**Basic UI connectivity**

- A small Dart client calls those routes.
- Temporary screens can add one record and show the list returned by the server, enough to see a round trip. Visual design waits for Phase 3.

## Phase 3: Front end development

The real app, still against the local Rust server.

- Screens from the requirements: accounts, transactions, and the budget for a period.
- Navigation, empty states, and error text when the server is down.
- A custom theme and layout, with Material 3 as the widget toolkit.
- Every save goes through the API. Flutter does not open SQLite.

## Phase 4: Import

Bring in history without a bank connection.

- Manual entry stays on the Phase 3 screens.
- CSV import on the server behind one importer interface, so a later bank source is another implementation of the same path.
- Imported rows land in the Phase 2 tables. The UI shows a result: rows added and rows skipped.

## Phase 5: Hosting

The same server, on a desktop or on a machine you host.

- Desktop: a start path runs the Rust binary on localhost and launches the Flutter app. The database file lives in an app data directory.
- Server: Docker Compose builds the Rust binary and the Flutter web assets. Axum serves the API and the web UI. A volume holds the SQLite file.
- Localhost stays open. Binding to the network requires a single password. No accounts and no telemetry.

## Phase 6: Financial institutions

- Server-side connections for SimpleFIN (US) and GoCardless Bank Account Data (EU and UK), using the Phase 4 importer interface.
- Tokens stay in the server process. Flutter only starts a sync and shows the result.
- Plaid stays out because of cost and approval for a personal app.

## Phase 7: AI assistant

The budget app runs if this phase is absent.

- `apps/assistant` is a Python process on `127.0.0.1` with a process-local token. Rust starts it and streams replies to Flutter as server-sent events.
- Python calls a hosted model or local Ollama and runs the agent loop. The API key stays in the server environment.
- Tools are read-only Rust routes: recurring merchants, debt balances, budget versus actual. Python does not open SQLite. A suggested change comes back as a proposal the UI applies through the normal API.
- Docker and the desktop bundle ship a virtualenv. Model weights stay in Ollama or at the hosted API. If the sidecar fails, chat reports unavailable and budgeting still works.

## Explicitly out of scope

- `flutter_rust_bridge` and in-process Rust inside Flutter
- Offline sync between devices
- A separate iOS or Android release (the same Flutter UI can target them later)
- Multi-user permissions and double-entry accounting
