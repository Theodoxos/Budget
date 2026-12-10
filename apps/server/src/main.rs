mod assistant;
mod csv_import;
mod sync;

use std::net::IpAddr;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};

use axum::extract::{Path, Query, State};
use axum::http::{header, Request, StatusCode};
use axum::middleware::{self, Next};
use axum::response::{IntoResponse, Response};
use axum::routing::{get, patch, post};
use axum::{Json, Router};
use budget_core::current_period;
use db::{
    ChatMessage, CategoryUpdate, Db, ImportReport, NewAccount, NewAllocation, NewCategory,
    NewRecurring, NewSplit, NewTransaction, SettingsUpdate,
};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use tower_http::cors::{Any, CorsLayer};
use tower_http::services::{ServeDir, ServeFile};

#[derive(Clone)]
pub struct AppState {
    pub db: Arc<Mutex<Db>>,
    pub password: Option<String>,
    pub internal_token: String,
    pub port: u16,
    pub assistant_port: u16,
    pub http: reqwest::Client,
    pub assistant_lock: Arc<tokio::sync::Mutex<()>>,
}

impl AppState {
    pub fn lock_db(&self) -> Result<std::sync::MutexGuard<'_, Db>, ApiError> {
        self.db.lock().map_err(|_| {
            error(StatusCode::INTERNAL_SERVER_ERROR, "database lock was lost")
        })
    }
}

pub struct ApiError {
    status: StatusCode,
    message: String,
}

pub fn error(status: StatusCode, message: impl Into<String>) -> ApiError {
    ApiError {
        status,
        message: message.into(),
    }
}

impl From<db::DbError> for ApiError {
    fn from(err: db::DbError) -> Self {
        match err {
            db::DbError::Message(message) if message.contains("not found") => {
                error(StatusCode::NOT_FOUND, message)
            }
            db::DbError::Message(message) => error(StatusCode::BAD_REQUEST, message),
            db::DbError::Sql(err) => error(StatusCode::INTERNAL_SERVER_ERROR, err.to_string()),
        }
    }
}

impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        (self.status, Json(json!({"error": self.message}))).into_response()
    }
}

#[derive(Serialize)]
struct AccountOut {
    id: String,
    name: String,
    kind: String,
    opening_balance_cents: i64,
    balance_cents: i64,
    external_id: Option<String>,
}

#[derive(Serialize)]
struct CategoryOut {
    id: String,
    name: String,
    kind: String,
    budget_category_id: Option<String>,
    hidden: bool,
    carry_over: bool,
}

#[derive(Serialize)]
struct TransactionOut {
    id: String,
    account_id: String,
    posted_on: String,
    payee: String,
    amount_cents: i64,
    kind: String,
    category_id: Option<String>,
    counterparty_account_id: Option<String>,
    note: String,
    splits: Vec<SplitOut>,
}

#[derive(Serialize)]
struct SplitOut {
    category_id: String,
    amount_cents: i64,
}

#[derive(Serialize)]
struct BudgetOut {
    period: String,
    currency: String,
    lines: Vec<BudgetLineOut>,
}

#[derive(Serialize)]
struct BudgetLineOut {
    category_id: String,
    name: String,
    kind: String,
    planned_cents: i64,
    actual_cents: i64,
}

#[derive(Serialize)]
struct RecurringOut {
    id: String,
    payee: String,
    account_id: String,
    category_id: Option<String>,
    amount_cents: i64,
    kind: String,
    cadence: String,
    day_of_month: Option<i64>,
    next_on: String,
    active: bool,
}

#[derive(Serialize)]
struct ConnectionOut {
    id: String,
    provider: String,
    label: String,
}

#[derive(Serialize)]
struct SettingsOut {
    currency: String,
    week_starts_on: String,
    use_week: bool,
    use_day: bool,
    financial_goal: Option<String>,
    budget_type: Option<String>,
    last_backup_on: Option<String>,
}

#[derive(Deserialize)]
struct SettingsIn {
    currency: Option<String>,
    week_starts_on: Option<String>,
    use_week: Option<bool>,
    use_day: Option<bool>,
    financial_goal: Option<String>,
    budget_type: Option<String>,
}

#[derive(Deserialize)]
struct AccountIn {
    name: String,
    kind: String,
    #[serde(default)]
    opening_balance_cents: i64,
}

#[derive(Deserialize)]
struct AccountPatch {
    name: Option<String>,
    opening_balance_cents: Option<i64>,
}

#[derive(Deserialize)]
struct CategoryIn {
    name: String,
    kind: String,
    #[serde(default)]
    budget_category_id: Option<String>,
}

#[derive(Deserialize)]
struct CategoryPatch {
    name: Option<String>,
    budget_category_id: Option<Option<String>>,
    hidden: Option<bool>,
    carry_over: Option<bool>,
}

#[derive(Deserialize)]
struct PayeeIn {
    name: String,
}

#[derive(Serialize)]
struct PayeeOut {
    id: String,
    name: String,
}

#[derive(Deserialize)]
struct AllocationIn {
    rules: Vec<AllocationRuleIn>,
}

#[derive(Deserialize)]
struct AllocationRuleIn {
    category_id: String,
    role: String,
    percent_bps: Option<i64>,
    amount_cents: Option<i64>,
    #[serde(default)]
    account_ids: Vec<String>,
}

#[derive(Deserialize)]
struct SplitIn {
    category_id: String,
    amount_cents: i64,
}

#[derive(Deserialize)]
struct TransactionIn {
    account_id: String,
    posted_on: String,
    payee: String,
    amount_cents: i64,
    kind: String,
    category_id: Option<String>,
    counterparty_account_id: Option<String>,
    #[serde(default)]
    note: String,
    #[serde(default)]
    splits: Vec<SplitIn>,
}

#[derive(Deserialize)]
struct TransactionPatch {
    payee: Option<String>,
    posted_on: Option<String>,
    note: Option<String>,
    category_id: Option<Option<String>>,
}

#[derive(Deserialize)]
struct BudgetIn {
    period: String,
    lines: Vec<BudgetLineIn>,
}

#[derive(Deserialize)]
struct BudgetLineIn {
    category_id: String,
    planned_cents: i64,
}

#[derive(Deserialize)]
struct RecurringIn {
    payee: String,
    account_id: String,
    category_id: Option<String>,
    amount_cents: i64,
    kind: String,
    cadence: String,
    day_of_month: Option<i64>,
    next_on: String,
}

#[derive(Deserialize)]
struct RecurringPatch {
    active: bool,
}

#[derive(Deserialize)]
struct CsvIn {
    csv: String,
}

#[derive(Deserialize)]
struct SimplefinIn {
    label: String,
    access_url: String,
}

#[derive(Deserialize)]
struct GocardlessIn {
    label: String,
    secret_id: String,
    secret_key: String,
    requisition_id: String,
}

#[derive(Deserialize)]
struct ListQuery {
    period: Option<String>,
    account_id: Option<String>,
}

#[derive(Deserialize)]
struct PeriodQuery {
    period: Option<String>,
}

fn router(state: AppState, web_dir: Option<PathBuf>) -> Router {
    let api = Router::new()
        .route("/settings", get(get_settings).put(put_settings))
        .route("/accounts", get(list_accounts).post(create_account))
        .route("/accounts/{id}", get(get_account).patch(patch_account))
        .route("/categories", get(list_categories).post(create_category))
        .route("/categories/{id}", patch(patch_category))
        .route("/payees", get(list_payees).post(create_payee))
        .route("/payees/{id}", patch(patch_payee))
        .route("/allocations", get(list_allocations).put(put_allocations))
        .route("/budget", get(get_budget).put(put_budget))
        .route("/summary", get(get_summary))
        .route("/transactions", get(list_transactions).post(create_transaction))
        .route(
            "/transactions/{id}",
            patch(patch_transaction).delete(delete_transaction),
        )
        .route("/recurring", get(list_recurring).post(create_recurring))
        .route("/recurring/{id}", patch(patch_recurring))
        .route("/import/csv", post(import_csv))
        .route("/connections", get(list_connections))
        .route("/connections/simplefin", post(create_simplefin))
        .route("/connections/gocardless", post(create_gocardless))
        .route("/connections/{id}/sync", post(sync_one))
        .route("/chat", post(post_chat))
        .route("/chat/{thread_id}", get(get_chat))
        .layer(middleware::from_fn_with_state(
            state.clone(),
            require_password,
        ))
        .with_state(state.clone());

    let internal = Router::new()
        .route("/internal/tools/recurring", get(tool_recurring))
        .route("/internal/tools/debt", get(tool_debt))
        .route("/internal/tools/budget", get(tool_budget))
        .layer(middleware::from_fn_with_state(
            state.clone(),
            require_token,
        ))
        .with_state(state.clone());

    let mut app = Router::new()
        .route("/health", get(health))
        .merge(api)
        .merge(internal)
        .layer(
            CorsLayer::new()
                .allow_origin(Any)
                .allow_methods(Any)
                .allow_headers(Any),
        );
    if let Some(dir) = web_dir {
        let index = dir.join("index.html");
        if index.exists() {
            app = app.fallback_service(ServeDir::new(&dir).not_found_service(ServeFile::new(index)));
        }
    }
    app
}

async fn health() -> Json<Value> {
    Json(json!({"status": "ok"}))
}

async fn require_password(
    State(state): State<AppState>,
    request: Request<axum::body::Body>,
    next: Next,
) -> Response {
    if state.password.is_none() {
        return next.run(request).await;
    }
    let expected = state.password.as_deref().unwrap_or("");
    let presented = request
        .headers()
        .get(header::AUTHORIZATION)
        .and_then(|value| value.to_str().ok())
        .and_then(|value| value.strip_prefix("Bearer "));
    if presented == Some(expected) {
        next.run(request).await
    } else {
        error(StatusCode::UNAUTHORIZED, "a password is required").into_response()
    }
}

async fn require_token(
    State(state): State<AppState>,
    request: Request<axum::body::Body>,
    next: Next,
) -> Response {
    let presented = request
        .headers()
        .get("x-internal-token")
        .and_then(|value| value.to_str().ok());
    if presented == Some(state.internal_token.as_str()) {
        next.run(request).await
    } else {
        error(StatusCode::UNAUTHORIZED, "internal token rejected").into_response()
    }
}

fn settings_out(settings: db::Settings) -> SettingsOut {
    SettingsOut {
        currency: settings.currency,
        week_starts_on: settings.week_starts_on,
        use_week: settings.use_week,
        use_day: settings.use_day,
        financial_goal: settings.financial_goal,
        budget_type: settings.budget_type,
        last_backup_on: settings.last_backup_on,
    }
}

async fn get_settings(State(state): State<AppState>) -> Result<Json<SettingsOut>, ApiError> {
    let db = state.lock_db()?;
    Ok(Json(settings_out(db.settings()?)))
}

async fn put_settings(
    State(state): State<AppState>,
    Json(body): Json<SettingsIn>,
) -> Result<Json<SettingsOut>, ApiError> {
    let db = state.lock_db()?;
    let settings = db.update_settings(&SettingsUpdate {
        currency: body.currency,
        week_starts_on: body.week_starts_on,
        use_week: body.use_week,
        use_day: body.use_day,
        financial_goal: body.financial_goal,
        budget_type: body.budget_type,
    })?;
    Ok(Json(settings_out(settings)))
}

async fn list_accounts(State(state): State<AppState>) -> Result<Json<Vec<AccountOut>>, ApiError> {
    let db = state.lock_db()?;
    let accounts = db.balances()?;
    Ok(Json(
        accounts
            .into_iter()
            .map(|(account, balance_cents)| AccountOut {
                id: account.id,
                name: account.name,
                kind: account.kind,
                opening_balance_cents: account.opening_balance_cents,
                balance_cents,
                external_id: account.external_id,
            })
            .collect(),
    ))
}

async fn create_account(
    State(state): State<AppState>,
    Json(body): Json<AccountIn>,
) -> Result<Json<AccountOut>, ApiError> {
    let db = state.lock_db()?;
    let account = db.create_account(NewAccount {
        name: body.name,
        kind: body.kind,
        opening_balance_cents: body.opening_balance_cents,
        external_id: None,
    })?;
    Ok(Json(AccountOut {
        id: account.id,
        name: account.name,
        kind: account.kind,
        opening_balance_cents: account.opening_balance_cents,
        balance_cents: account.opening_balance_cents,
        external_id: None,
    }))
}

async fn get_account(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Result<Json<AccountOut>, ApiError> {
    let db = state.lock_db()?;
    let account = db.account(&id)?;
    let balances = db.balances()?;
    let balance_cents = balances
        .into_iter()
        .find(|(item, _)| item.id == id)
        .map(|(_, balance)| balance)
        .unwrap_or(account.opening_balance_cents);
    Ok(Json(AccountOut {
        id: account.id,
        name: account.name,
        kind: account.kind,
        opening_balance_cents: account.opening_balance_cents,
        balance_cents,
        external_id: account.external_id,
    }))
}

async fn patch_account(
    State(state): State<AppState>,
    Path(id): Path<String>,
    Json(body): Json<AccountPatch>,
) -> Result<Json<AccountOut>, ApiError> {
    let db = state.lock_db()?;
    db.update_account(&id, body.name, body.opening_balance_cents)?;
    let account = db.account(&id)?;
    let balance_cents = db
        .balances()?
        .into_iter()
        .find(|(item, _)| item.id == id)
        .map(|(_, balance)| balance)
        .unwrap_or(account.opening_balance_cents);
    Ok(Json(AccountOut {
        id: account.id,
        name: account.name,
        kind: account.kind,
        opening_balance_cents: account.opening_balance_cents,
        balance_cents,
        external_id: account.external_id,
    }))
}

async fn list_categories(State(state): State<AppState>) -> Result<Json<Vec<CategoryOut>>, ApiError> {
    let db = state.lock_db()?;
    Ok(Json(
        db.list_categories()?
            .into_iter()
            .map(category_out)
            .collect(),
    ))
}

async fn create_category(
    State(state): State<AppState>,
    Json(body): Json<CategoryIn>,
) -> Result<Json<CategoryOut>, ApiError> {
    let db = state.lock_db()?;
    let mut category = db.create_category(NewCategory {
        name: body.name,
        kind: body.kind,
    })?;
    if body.budget_category_id.is_some() {
        category = db.update_category(
            &category.id,
            &CategoryUpdate {
                name: None,
                budget_category_id: Some(body.budget_category_id),
                hidden: None,
                carry_over: None,
            },
        )?;
    }
    Ok(Json(category_out(category)))
}

async fn patch_category(
    State(state): State<AppState>,
    Path(id): Path<String>,
    Json(body): Json<CategoryPatch>,
) -> Result<Json<CategoryOut>, ApiError> {
    let db = state.lock_db()?;
    let category = db.update_category(
        &id,
        &CategoryUpdate {
            name: body.name,
            budget_category_id: body.budget_category_id,
            hidden: body.hidden,
            carry_over: body.carry_over,
        },
    )?;
    Ok(Json(category_out(category)))
}

async fn list_payees(State(state): State<AppState>) -> Result<Json<Vec<PayeeOut>>, ApiError> {
    let db = state.lock_db()?;
    Ok(Json(
        db.list_payees()?
            .into_iter()
            .map(|payee| PayeeOut {
                id: payee.id,
                name: payee.name,
            })
            .collect(),
    ))
}

async fn create_payee(
    State(state): State<AppState>,
    Json(body): Json<PayeeIn>,
) -> Result<Json<PayeeOut>, ApiError> {
    let db = state.lock_db()?;
    let payee = db.create_payee(&body.name)?;
    Ok(Json(PayeeOut {
        id: payee.id,
        name: payee.name,
    }))
}

async fn patch_payee(
    State(state): State<AppState>,
    Path(id): Path<String>,
    Json(body): Json<PayeeIn>,
) -> Result<Json<PayeeOut>, ApiError> {
    let db = state.lock_db()?;
    let payee = db.update_payee(&id, &body.name)?;
    Ok(Json(PayeeOut {
        id: payee.id,
        name: payee.name,
    }))
}

async fn list_allocations(State(state): State<AppState>) -> Result<Json<Vec<db::AllocationRule>>, ApiError> {
    let db = state.lock_db()?;
    Ok(Json(db.list_allocations()?))
}

async fn put_allocations(
    State(state): State<AppState>,
    Json(body): Json<AllocationIn>,
) -> Result<Json<Vec<db::AllocationRule>>, ApiError> {
    let rules = body
        .rules
        .into_iter()
        .map(|rule| NewAllocation {
            category_id: rule.category_id,
            role: rule.role,
            percent_bps: rule.percent_bps,
            amount_cents: rule.amount_cents,
            account_ids: rule.account_ids,
        })
        .collect::<Vec<_>>();
    let db = state.lock_db()?;
    Ok(Json(db.replace_allocations(&rules)?))
}

async fn get_summary(
    State(state): State<AppState>,
    Query(query): Query<PeriodQuery>,
) -> Result<Json<db::Summary>, ApiError> {
    let db = state.lock_db()?;
    let period = query.period.unwrap_or_else(current_period);
    Ok(Json(db.summary(&period)?))
}

async fn get_budget(
    State(state): State<AppState>,
    Query(query): Query<PeriodQuery>,
) -> Result<Json<BudgetOut>, ApiError> {
    budget_for(&state, query.period)
}

fn budget_for(state: &AppState, period: Option<String>) -> Result<Json<BudgetOut>, ApiError> {
    let db = state.lock_db()?;
    let period = period.unwrap_or_else(current_period);
    let currency = db.settings()?.currency;
    let lines = db.budget(&period)?;
    Ok(Json(BudgetOut {
        period,
        currency,
        lines: lines
            .into_iter()
            .map(|line| BudgetLineOut {
                category_id: line.category_id,
                name: line.name,
                kind: line.kind,
                planned_cents: line.planned_cents,
                actual_cents: line.actual_cents,
            })
            .collect(),
    }))
}

async fn put_budget(
    State(state): State<AppState>,
    Json(body): Json<BudgetIn>,
) -> Result<Json<BudgetOut>, ApiError> {
    let lines = body
        .lines
        .iter()
        .map(|line| (line.category_id.clone(), line.planned_cents))
        .collect::<Vec<_>>();
    {
        let db = state.lock_db()?;
        db.set_budget(&body.period, &lines)?;
    }
    budget_for(&state, Some(body.period))
}

async fn list_transactions(
    State(state): State<AppState>,
    Query(query): Query<ListQuery>,
) -> Result<Json<Vec<TransactionOut>>, ApiError> {
    let db = state.lock_db()?;
    Ok(Json(
        db.list_transactions(query.period.as_deref(), query.account_id.as_deref())?
            .into_iter()
            .map(transaction_out)
            .collect(),
    ))
}

async fn create_transaction(
    State(state): State<AppState>,
    Json(body): Json<TransactionIn>,
) -> Result<Json<TransactionOut>, ApiError> {
    let db = state.lock_db()?;
    let transaction = db.create_transaction(NewTransaction {
        account_id: body.account_id,
        posted_on: body.posted_on,
        payee: body.payee,
        amount_cents: body.amount_cents,
        kind: body.kind,
        category_id: body.category_id,
        counterparty_account_id: body.counterparty_account_id,
        note: body.note,
        external_id: None,
        require_category: false,
        splits: body
            .splits
            .into_iter()
            .map(|split| NewSplit {
                category_id: split.category_id,
                amount_cents: split.amount_cents,
            })
            .collect(),
    })?;
    Ok(Json(transaction_out(transaction)))
}

async fn patch_transaction(
    State(state): State<AppState>,
    Path(id): Path<String>,
    Json(body): Json<TransactionPatch>,
) -> Result<Json<TransactionOut>, ApiError> {
    let db = state.lock_db()?;
    let transaction = db.update_transaction(id.as_str(), body.payee, body.posted_on, body.note, body.category_id)?;
    Ok(Json(transaction_out(transaction)))
}

async fn delete_transaction(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Result<StatusCode, ApiError> {
    let db = state.lock_db()?;
    db.delete_transaction(&id)?;
    Ok(StatusCode::NO_CONTENT)
}

async fn list_recurring(State(state): State<AppState>) -> Result<Json<Vec<RecurringOut>>, ApiError> {
    let db = state.lock_db()?;
    Ok(Json(db.list_recurring()?.into_iter().map(recurring_out).collect()))
}

async fn create_recurring(
    State(state): State<AppState>,
    Json(body): Json<RecurringIn>,
) -> Result<Json<RecurringOut>, ApiError> {
    let db = state.lock_db()?;
    let recurring = db.create_recurring(NewRecurring {
        payee: body.payee,
        account_id: body.account_id,
        category_id: body.category_id,
        amount_cents: body.amount_cents,
        kind: body.kind,
        cadence: body.cadence,
        day_of_month: body.day_of_month,
        next_on: body.next_on,
    })?;
    Ok(Json(recurring_out(recurring)))
}

async fn patch_recurring(
    State(state): State<AppState>,
    Path(id): Path<String>,
    Json(body): Json<RecurringPatch>,
) -> Result<Json<RecurringOut>, ApiError> {
    let db = state.lock_db()?;
    Ok(Json(recurring_out(db.set_recurring_active(&id, body.active)?)))
}

async fn import_csv(
    State(state): State<AppState>,
    Json(body): Json<CsvIn>,
) -> Result<Json<ImportReport>, ApiError> {
    let db = state.lock_db()?;
    Ok(Json(csv_import::import_csv(&db, &body.csv)?))
}

async fn list_connections(State(state): State<AppState>) -> Result<Json<Vec<ConnectionOut>>, ApiError> {
    let db = state.lock_db()?;
    Ok(Json(
        db.list_connections()?
            .into_iter()
            .map(|row| ConnectionOut {
                id: row.id,
                provider: row.provider,
                label: row.label,
            })
            .collect(),
    ))
}

async fn create_simplefin(
    State(state): State<AppState>,
    Json(body): Json<SimplefinIn>,
) -> Result<Json<ConnectionOut>, ApiError> {
    let secret = serde_json::json!({"access_url": body.access_url}).to_string();
    let db = state.lock_db()?;
    let row = db.create_connection("simplefin", &body.label, &secret)?;
    Ok(Json(ConnectionOut {
        id: row.id,
        provider: row.provider,
        label: row.label,
    }))
}

async fn create_gocardless(
    State(state): State<AppState>,
    Json(body): Json<GocardlessIn>,
) -> Result<Json<ConnectionOut>, ApiError> {
    let secret = serde_json::json!({
        "secret_id": body.secret_id,
        "secret_key": body.secret_key,
        "requisition_id": body.requisition_id
    })
    .to_string();
    let db = state.lock_db()?;
    let row = db.create_connection("gocardless", &body.label, &secret)?;
    Ok(Json(ConnectionOut {
        id: row.id,
        provider: row.provider,
        label: row.label,
    }))
}

async fn sync_one(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Result<Json<ImportReport>, ApiError> {
    let (provider, secret) = {
        let db = state.lock_db()?;
        let row = db.connection(&id)?;
        (row.provider, row.secret)
    };
    let remote = sync::fetch_remote(&state.http, &provider, &secret).await?;
    let db = state.lock_db()?;
    Ok(Json(sync::import_remote(&db, remote)?))
}

async fn tool_recurring(State(state): State<AppState>) -> Result<Json<Value>, ApiError> {
    let db = state.lock_db()?;
    let rules = db.list_recurring()?;
    let detected = db.detected_recurring()?;
    Ok(Json(json!({
        "rules": rules.iter().map(|rule| json!({
            "payee": rule.payee,
            "amount_cents": rule.amount_cents,
            "cadence": rule.cadence,
            "next_on": rule.next_on,
            "active": rule.active
        })).collect::<Vec<_>>(),
        "detected": detected.iter().map(|item| json!({
            "payee": item.payee,
            "months": item.months,
            "total_cents": item.total_cents
        })).collect::<Vec<_>>()
    })))
}

async fn tool_debt(State(state): State<AppState>) -> Result<Json<Value>, ApiError> {
    let db = state.lock_db()?;
    let accounts = db.balances()?;
    Ok(Json(json!({
        "accounts": accounts.into_iter().filter(|(account, _)| {
            account.kind == "credit" || account.kind == "loan"
        }).map(|(account, owed_cents)| json!({
            "name": account.name,
            "kind": account.kind,
            "owed_cents": owed_cents
        })).collect::<Vec<_>>()
    })))
}

async fn tool_budget(
    State(state): State<AppState>,
    Query(query): Query<PeriodQuery>,
) -> Result<Json<BudgetOut>, ApiError> {
    budget_for(&state, query.period)
}

async fn post_chat(
    State(state): State<AppState>,
    Json(body): Json<assistant::ChatRequest>,
) -> Response {
    match assistant::chat(state, body).await {
        Ok(sse) => sse.into_response(),
        Err(err) => err.into_response(),
    }
}

async fn get_chat(
    State(state): State<AppState>,
    Path(thread_id): Path<String>,
) -> Result<Json<Vec<ChatMessage>>, ApiError> {
    let db = state.lock_db()?;
    Ok(Json(db.list_chat(&thread_id)?))
}

fn category_out(category: db::Category) -> CategoryOut {
    CategoryOut {
        id: category.id,
        name: category.name,
        kind: category.kind,
        budget_category_id: category.budget_category_id,
        hidden: category.hidden,
        carry_over: category.carry_over,
    }
}

fn transaction_out(transaction: db::Transaction) -> TransactionOut {
    TransactionOut {
        id: transaction.id,
        account_id: transaction.account_id,
        posted_on: transaction.posted_on,
        payee: transaction.payee,
        amount_cents: transaction.amount_cents,
        kind: transaction.kind,
        category_id: transaction.category_id,
        counterparty_account_id: transaction.counterparty_account_id,
        note: transaction.note,
        splits: transaction
            .splits
            .into_iter()
            .map(|split| SplitOut {
                category_id: split.category_id,
                amount_cents: split.amount_cents,
            })
            .collect(),
    }
}

fn recurring_out(rule: db::Recurring) -> RecurringOut {
    RecurringOut {
        id: rule.id,
        payee: rule.payee,
        account_id: rule.account_id,
        category_id: rule.category_id,
        amount_cents: rule.amount_cents,
        kind: rule.kind,
        cadence: rule.cadence,
        day_of_month: rule.day_of_month,
        next_on: rule.next_on,
        active: rule.active,
    }
}

fn data_file() -> PathBuf {
    let dir = std::env::var("BUDGET_DATA_DIR").unwrap_or_else(|_| "data".into());
    PathBuf::from(dir).join("budget.db")
}

fn build_state(db: Db, port: u16, password: Option<String>) -> AppState {
    let assistant_port = std::env::var("ASSISTANT_PORT")
        .ok()
        .and_then(|value| value.parse().ok())
        .unwrap_or(8790);
    AppState {
        db: Arc::new(Mutex::new(db)),
        password: password.filter(|value| !value.is_empty()),
        internal_token: uuid::Uuid::new_v4().to_string(),
        port,
        assistant_port,
        http: reqwest::Client::new(),
        assistant_lock: Arc::new(tokio::sync::Mutex::new(())),
    }
}

#[tokio::main]
async fn main() {
    let bind = std::env::var("BUDGET_BIND").unwrap_or_else(|_| "127.0.0.1".into());
    let port: u16 = std::env::var("BUDGET_PORT")
        .ok()
        .and_then(|value| value.parse().ok())
        .unwrap_or(8787);
    let password = std::env::var("BUDGET_PASSWORD")
        .ok()
        .filter(|value| !value.is_empty());
    if !is_loopback(&bind) && password.is_none() {
        eprintln!("BUDGET_PASSWORD is required when BUDGET_BIND is not localhost");
        std::process::exit(1);
    }
    let path = data_file();
    let db = match Db::open(&path).and_then(|db| {
        db.migrate()?;
        Ok(db)
    }) {
        Ok(db) => db,
        Err(err) => {
            eprintln!("database error: {err}");
            std::process::exit(1);
        }
    };
    let state = build_state(db, port, password);
    let web_dir = std::env::var("BUDGET_WEB_DIR").ok().map(PathBuf::from);
    let app = router(state, web_dir);
    let address = format!("{bind}:{port}");
    let listener = match tokio::net::TcpListener::bind(&address).await {
        Ok(listener) => listener,
        Err(err) => {
            eprintln!("could not listen on {address}: {err}");
            std::process::exit(1);
        }
    };
    println!("Budget server listening on http://{address}");
    if let Err(err) = axum::serve(listener, app).await {
        eprintln!("server error: {err}");
        std::process::exit(1);
    }
}

fn is_loopback(bind: &str) -> bool {
    if bind == "localhost" {
        return true;
    }
    match bind.parse::<IpAddr>() {
        Ok(ip) => ip.is_loopback(),
        Err(_) => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::body::Body;
    use http_body_util::BodyExt;
    use tower::ServiceExt;

    async fn test_app() -> Router {
        let nanos = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let path = std::env::temp_dir().join(format!("budget-server-{nanos}.db"));
        let db = Db::open(&path).unwrap();
        db.migrate().unwrap();
        router(build_state(db, 8787, None), None)
    }

    async fn body_json(response: Response) -> Value {
        let bytes = response.into_body().collect().await.unwrap().to_bytes();
        serde_json::from_slice(&bytes).unwrap()
    }

    #[tokio::test]
    async fn health_and_account_round_trip() {
        let app = test_app().await;
        let health = app
            .clone()
            .oneshot(
                Request::builder()
                    .uri("/health")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(health.status(), StatusCode::OK);
        let health_json = body_json(health).await;
        assert_eq!(health_json["status"], "ok");

        let created = app
            .clone()
            .oneshot(
                Request::builder()
                    .method("POST")
                    .uri("/accounts")
                    .header("content-type", "application/json")
                    .body(Body::from(
                        r#"{"name":"Checking","kind":"checking","opening_balance_cents":2500}"#,
                    ))
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(created.status(), StatusCode::OK);
        let account = body_json(created).await;
        assert_eq!(account["name"], "Checking");
        assert_eq!(account["balance_cents"], 2500);

        let listed = app
            .oneshot(
                Request::builder()
                    .uri("/accounts")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        let accounts = body_json(listed).await;
        assert_eq!(accounts.as_array().unwrap().len(), 1);
    }

    #[tokio::test]
    async fn summary_keeps_the_payee_string_and_the_monthly_plan() {
        let app = test_app().await;
        let account = app
            .clone()
            .oneshot(
                Request::builder()
                    .method("POST")
                    .uri("/accounts")
                    .header("content-type", "application/json")
                    .body(Body::from(r#"{"name":"Checking","kind":"checking"}"#))
                    .unwrap(),
            )
            .await
            .unwrap();
        let account = body_json(account).await;
        let account_id = account["id"].as_str().unwrap();

        let settings = app
            .clone()
            .oneshot(
                Request::builder()
                    .method("PUT")
                    .uri("/settings")
                    .header("content-type", "application/json")
                    .body(Body::from(r#"{"budget_type":"fifty_thirty_twenty","use_week":true}"#))
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(settings.status(), StatusCode::OK);
        let settings = body_json(settings).await;
        assert_eq!(settings["budget_type"], "fifty_thirty_twenty");
        assert_eq!(settings["currency"], "USD");

        let created = app
            .clone()
            .oneshot(
                Request::builder()
                    .method("POST")
                    .uri("/transactions")
                    .header("content-type", "application/json")
                    .body(Body::from(format!(
                        r#"{{"account_id":"{account_id}","posted_on":"2026-04-03","payee":"Payroll","amount_cents":100000,"kind":"income"}}"#
                    )))
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(created.status(), StatusCode::OK);
        let transaction = body_json(created).await;
        assert_eq!(transaction["payee"], "Payroll");

        let summary = app
            .clone()
            .oneshot(
                Request::builder()
                    .uri("/summary?period=2026-04")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(summary.status(), StatusCode::OK);
        let summary = body_json(summary).await;
        assert_eq!(summary["income_cents"], 100_000);
        assert_eq!(summary["money_in_cents"], 100_000);
        assert_eq!(summary["net_cents"], 100_000);
        let needs = summary["rules"]
            .as_array()
            .unwrap()
            .iter()
            .find(|rule| rule["name"] == "Needs")
            .unwrap();
        assert_eq!(needs["planned_cents"], 50_000);
        assert!(!summary["weeks"].as_array().unwrap().is_empty());
        assert_eq!(summary["uncategorized"].as_array().unwrap().len(), 1);

        let payees = app
            .oneshot(
                Request::builder()
                    .uri("/payees")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        let payees = body_json(payees).await;
        assert_eq!(payees.as_array().unwrap()[0]["name"], "Payroll");
    }
}
