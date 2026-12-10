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

Money, once the schema exists, is `i64` minor units. Dates are `YYYY-MM-DD`. The user builds a monthly budget. Weekly and daily amounts are calculated from that month, and they are recalculated when the month changes or when that month's income changes. There is no master budget. The user selects one of five budget types, and that type's rules build the monthly plan. Week and day amounts are calculated from it. The types are 50/30/20, envelope, pay yourself first, no-budget, and zero-based. Overview is the first screen and follows the budget workflow in [documents/requirements.md](documents/requirements.md).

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

## Phase 2: Backend development — Complete

Turn the requirements into a database and an API. The Flutter UI in this phase only proves the API. Polished screens are Phase 3.

**Database definition**

- Migrations in `crates/db`, applied by the server on startup, using rusqlite with bundled SQLite.
- Tables follow `documents/requirements.md`. WAL mode. The file stays at `data/budget.db` in dev.
- Budget math lives in `crates/core` with Rust tests. That includes monthly income totals and the net worth calculator: total assets minus total liabilities, computed from account balances. There is no net worth table and no master-budget table.

**Rust server**

- Axum routes for the entities in the requirements (create, list, update).
- JSON in and out. The server is the only process that opens the file.
- Still bound to `127.0.0.1`.

**Basic UI connectivity**

- A small Dart client calls those routes.
- Temporary screens can add one record and show the list returned by the server, enough to see a round trip. Visual design waits for Phase 3.

## Phase 3: Front end development

The real app, still against the local Rust server.

### Phase 3.1 — Dashboard and settings

- The first screen is a dashboard for the current month. It shows total income, total spending, and net worth. It has no month slider and no budget-type controls.
- Settings has a Budget settings section. A dropdown lists the five budget types, with the saved type selected. Changing the dropdown changes the form and does not save. Save writes that type's settings: 50/30/20 percentages and marked savings accounts, pay-yourself-first set-asides, or envelope carry-over. Zero-based and no-budget have no file-level rules on this form.
- Weekly and daily breakdown switches stay on the Budget screen.

The rest of this phase is not started:

- The full Overview is still later. On an empty file it leads the first session: add an account and its opening balance, choose a budget type, accept or edit the default categories, then bring in transactions by a manual entry, a CSV import, or a Plaid sync. After that it shows the month’s budget plan, the financial goal, total income for each month, the planned amount assigned to each category, known recurring payments, and the net worth calculator. For an envelope category it shows Last month, This month, and Total. The server computes income, the plan totals, carry-over, net worth, and the count of uncategorized income and expense rows. Flutter only displays them. An uncategorized row is marked, and its amount still counts in the balance and in money in or money out.
- The first login of a local calendar day writes one copy of the budget database. Later logins that day do not write another. A day with no login writes nothing. The user can restore one of those copies.
- The other screens from the requirements: the budget for a period, accounts, and transactions.
- Navigation, empty states, and error text when the server is down.
- A custom theme and layout, with Material 3 as the widget toolkit.
- Every save goes through the API. Flutter does not open SQLite.

## Phase 4: Import

Bring in history without a bank connection.

- Manual entry stays on the Phase 3 screens.
- CSV import on the server behind one importer interface, so a later bank source is another implementation of the same path.
- Imported rows land in the Phase 2 tables. The UI shows a result: rows added and rows skipped. An imported income or expense with no category is marked uncategorized. Its amount still counts.

## Phase 5: Hosting

The same server, on a desktop or on a machine you host.

- Desktop: a start path runs the Rust binary on localhost and launches the Flutter app. The database file lives in an app data directory.
- Server: Docker Compose builds the Rust binary and the Flutter web assets. Axum serves the API and the web UI. A volume holds the SQLite file.
- Localhost stays open. Binding to the network requires a single password. No accounts and no telemetry.

## Phase 6: Financial institutions

- Server-side connections for Plaid (US) and GoCardless Bank Account Data (EU and UK), using the Phase 4 importer interface.
- Plaid Link runs in the client. The server creates the link token, exchanges the public token, and stores the access token. The user sets the first month to import, and transactions before that month are not downloaded. Flutter starts the link and a sync, then shows the result. A hand-entered purchase and a later download of that same purchase can both remain. The user decides which row to keep.
- Tokens stay in the server process. SimpleFIN is not a provider.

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
