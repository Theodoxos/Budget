use std::collections::{HashMap, HashSet};

use budget_core::{
    account_balance, allocate_percentages, carry_forward, evaluate_rule, month_shares, months_inclusive,
    nearest_percent, net_worth, parse_currency, parse_iso_date, parse_period, period_bounds,
    validate_transaction, AccountKind, Cadence, CategoryKind, CoreError, PlanRole, TxDraft, TxEffect,
    TxKind, Weekday,
};
use rusqlite::{params, Connection, OptionalExtension};
use serde::Serialize;
use thiserror::Error;
use uuid::Uuid;

#[derive(Debug, Error)]
pub enum DbError {
    #[error("{0}")]
    Message(String),
    #[error(transparent)]
    Sql(#[from] rusqlite::Error),
}

impl From<CoreError> for DbError {
    fn from(value: CoreError) -> Self {
        Self::Message(value.to_string())
    }
}

pub struct Db {
    conn: Connection,
}

#[derive(Clone, Debug)]
pub struct Account {
    pub id: String,
    pub name: String,
    pub kind: String,
    pub opening_balance_cents: i64,
    pub external_id: Option<String>,
}

#[derive(Clone, Debug)]
pub struct Category {
    pub id: String,
    pub name: String,
    pub kind: String,
    pub budget_category_id: Option<String>,
    pub hidden: bool,
    pub carry_over: bool,
}

#[derive(Clone, Debug)]
pub struct Payee {
    pub id: String,
    pub name: String,
}

#[derive(Clone, Debug, Serialize)]
pub struct Split {
    pub category_id: String,
    pub amount_cents: i64,
}

#[derive(Clone, Debug, Serialize)]
pub struct Transaction {
    pub id: String,
    pub account_id: String,
    pub posted_on: String,
    pub payee: String,
    pub amount_cents: i64,
    pub kind: String,
    pub category_id: Option<String>,
    pub counterparty_account_id: Option<String>,
    pub note: String,
    pub external_id: Option<String>,
    pub splits: Vec<Split>,
}

#[derive(Clone, Debug)]
pub struct BudgetLine {
    pub category_id: String,
    pub name: String,
    pub kind: String,
    pub planned_cents: i64,
    pub actual_cents: i64,
}

#[derive(Clone, Debug)]
pub struct Recurring {
    pub id: String,
    pub payee: String,
    pub account_id: String,
    pub category_id: Option<String>,
    pub amount_cents: i64,
    pub kind: String,
    pub cadence: String,
    pub day_of_month: Option<i64>,
    pub next_on: String,
    pub active: bool,
}

#[derive(Clone, Debug)]
pub struct DetectedRecurring {
    pub payee: String,
    pub months: i64,
    pub total_cents: i64,
}

#[derive(Clone, Debug)]
pub struct Settings {
    pub currency: String,
    pub week_starts_on: String,
    pub use_week: bool,
    pub use_day: bool,
    pub financial_goal: Option<String>,
    pub budget_type: Option<String>,
    pub last_backup_on: Option<String>,
}

#[derive(Clone, Debug, Default)]
pub struct SettingsUpdate {
    pub currency: Option<String>,
    pub week_starts_on: Option<String>,
    pub use_week: Option<bool>,
    pub use_day: Option<bool>,
    pub financial_goal: Option<String>,
    pub budget_type: Option<String>,
}

#[derive(Clone, Debug, Serialize)]
pub struct AllocationRule {
    pub id: String,
    pub category_id: String,
    pub name: String,
    pub role: String,
    pub percent_bps: Option<i64>,
    pub amount_cents: Option<i64>,
    pub account_ids: Vec<String>,
}

#[derive(Clone, Debug)]
pub struct NewAllocation {
    pub category_id: String,
    pub role: String,
    pub percent_bps: Option<i64>,
    pub amount_cents: Option<i64>,
    pub account_ids: Vec<String>,
}

#[derive(Clone, Debug)]
pub struct CategoryUpdate {
    pub name: Option<String>,
    pub budget_category_id: Option<Option<String>>,
    pub hidden: Option<bool>,
    pub carry_over: Option<bool>,
}

#[derive(Clone, Debug, Serialize)]
pub struct Summary {
    pub period: String,
    pub currency: String,
    pub budget_type: Option<String>,
    pub income_cents: i64,
    pub outflows_cents: i64,
    pub money_in_cents: i64,
    pub money_out_cents: i64,
    pub difference_cents: i64,
    pub assets_cents: i64,
    pub liabilities_cents: i64,
    pub net_cents: i64,
    pub rules: Vec<SummaryRule>,
    pub envelopes: Vec<EnvelopeLine>,
    pub days: Vec<DayGroup>,
    pub weeks: Vec<WeekGroup>,
    pub uncategorized: Vec<Transaction>,
    pub assignment: Option<AssignmentCheck>,
}

#[derive(Clone, Debug, Serialize)]
pub struct SummaryRule {
    pub category_id: String,
    pub name: String,
    pub role: String,
    pub planned_cents: i64,
    pub actual_cents: i64,
    pub checked: bool,
    pub met: bool,
    pub difference_cents: i64,
}

#[derive(Clone, Debug, Serialize)]
pub struct EnvelopeLine {
    pub category_id: String,
    pub name: String,
    pub last_month_cents: i64,
    pub this_month_cents: i64,
    pub total_cents: i64,
}

#[derive(Clone, Debug, Serialize)]
pub struct DayGroup {
    pub category_id: String,
    pub name: String,
    pub days: Vec<DayPoint>,
}

#[derive(Clone, Debug, Serialize)]
pub struct DayPoint {
    pub date: String,
    pub planned_cents: i64,
}

#[derive(Clone, Debug, Serialize)]
pub struct WeekGroup {
    pub category_id: String,
    pub name: String,
    pub weeks: Vec<WeekPoint>,
}

#[derive(Clone, Debug, Serialize)]
pub struct WeekPoint {
    pub start: String,
    pub end: String,
    pub planned_cents: i64,
}

#[derive(Clone, Debug, Serialize)]
pub struct AssignmentCheck {
    pub assigned_cents: i64,
    pub income_cents: i64,
    pub met: bool,
    pub difference_cents: i64,
}

#[derive(Clone, Debug)]
pub struct ConnectionRow {
    pub id: String,
    pub provider: String,
    pub label: String,
    pub secret: String,
}

#[derive(Clone, Debug, Serialize)]
pub struct ChatMessage {
    pub id: String,
    pub thread_id: String,
    pub role: String,
    pub body: String,
    pub created_at: String,
}

#[derive(Clone, Debug)]
pub struct NewAccount {
    pub name: String,
    pub kind: String,
    pub opening_balance_cents: i64,
    pub external_id: Option<String>,
}

#[derive(Clone, Debug)]
pub struct NewCategory {
    pub name: String,
    pub kind: String,
}

#[derive(Clone, Debug)]
pub struct NewTransaction {
    pub account_id: String,
    pub posted_on: String,
    pub payee: String,
    pub amount_cents: i64,
    pub kind: String,
    pub category_id: Option<String>,
    pub counterparty_account_id: Option<String>,
    pub note: String,
    pub external_id: Option<String>,
    pub require_category: bool,
    pub splits: Vec<NewSplit>,
}

#[derive(Clone, Debug)]
pub struct NewSplit {
    pub category_id: String,
    pub amount_cents: i64,
}

#[derive(Clone, Debug)]
pub struct NewRecurring {
    pub payee: String,
    pub account_id: String,
    pub category_id: Option<String>,
    pub amount_cents: i64,
    pub kind: String,
    pub cadence: String,
    pub day_of_month: Option<i64>,
    pub next_on: String,
}

#[derive(Clone, Debug)]
pub struct ImportRow {
    pub account_id: String,
    pub posted_on: String,
    pub payee: String,
    pub amount_cents: i64,
    pub kind: TxKind,
    pub category_id: Option<String>,
    pub counterparty_account_id: Option<String>,
    pub external_id: String,
}

#[derive(Clone, Debug, Default, Serialize)]
pub struct ImportReport {
    pub added: u32,
    pub skipped: u32,
    pub errors: Vec<String>,
}

fn now_stamp() -> String {
    time::OffsetDateTime::now_utc()
        .unix_timestamp()
        .to_string()
}

fn id() -> String {
    Uuid::new_v4().to_string()
}

impl Db {
    pub fn open(path: &std::path::Path) -> Result<Self, DbError> {
        if let Some(parent) = path.parent() {
            if !parent.as_os_str().is_empty() {
                std::fs::create_dir_all(parent).map_err(|err| DbError::Message(err.to_string()))?;
            }
        }
        let conn = Connection::open(path)?;
        conn.pragma_update(None, "foreign_keys", "ON")?;
        conn.pragma_update(None, "journal_mode", "WAL")?;
        Ok(Self { conn })
    }

    pub fn migrate(&self) -> Result<(), DbError> {
        let version: i64 = self
            .conn
            .query_row("PRAGMA user_version", [], |row| row.get(0))?;
        if version < 1 {
            self.conn.execute_batch(
                "
                CREATE TABLE settings (
                    id INTEGER PRIMARY KEY CHECK (id = 1),
                    currency TEXT NOT NULL
                );
                INSERT INTO settings (id, currency) VALUES (1, 'USD');

                CREATE TABLE accounts (
                    id TEXT PRIMARY KEY,
                    name TEXT NOT NULL,
                    kind TEXT NOT NULL CHECK (kind IN ('checking','savings','cash','credit','loan')),
                    opening_balance_cents INTEGER NOT NULL,
                    external_id TEXT,
                    created_at TEXT NOT NULL
                );
                CREATE UNIQUE INDEX accounts_external_id
                    ON accounts(external_id) WHERE external_id IS NOT NULL;

                CREATE TABLE categories (
                    id TEXT PRIMARY KEY,
                    name TEXT NOT NULL,
                    kind TEXT NOT NULL CHECK (kind IN ('income','expense')),
                    created_at TEXT NOT NULL
                );

                CREATE TABLE budget_lines (
                    category_id TEXT NOT NULL REFERENCES categories(id),
                    period TEXT NOT NULL,
                    planned_cents INTEGER NOT NULL,
                    PRIMARY KEY (category_id, period)
                );

                CREATE TABLE transactions (
                    id TEXT PRIMARY KEY,
                    account_id TEXT NOT NULL REFERENCES accounts(id),
                    posted_on TEXT NOT NULL,
                    payee TEXT NOT NULL,
                    amount_cents INTEGER NOT NULL CHECK (amount_cents > 0),
                    kind TEXT NOT NULL CHECK (kind IN ('income','expense','transfer','debt_payment')),
                    category_id TEXT REFERENCES categories(id),
                    counterparty_account_id TEXT REFERENCES accounts(id),
                    note TEXT NOT NULL DEFAULT '',
                    external_id TEXT,
                    created_at TEXT NOT NULL
                );
                CREATE INDEX transactions_posted_on ON transactions(posted_on);
                CREATE INDEX transactions_account ON transactions(account_id);
                CREATE UNIQUE INDEX transactions_external_id
                    ON transactions(external_id) WHERE external_id IS NOT NULL;

                CREATE TABLE recurring_rules (
                    id TEXT PRIMARY KEY,
                    payee TEXT NOT NULL,
                    account_id TEXT NOT NULL REFERENCES accounts(id),
                    category_id TEXT REFERENCES categories(id),
                    amount_cents INTEGER NOT NULL CHECK (amount_cents > 0),
                    kind TEXT NOT NULL,
                    cadence TEXT NOT NULL CHECK (cadence IN ('weekly','monthly')),
                    day_of_month INTEGER,
                    next_on TEXT NOT NULL,
                    active INTEGER NOT NULL DEFAULT 1
                );

                CREATE TABLE connections (
                    id TEXT PRIMARY KEY,
                    provider TEXT NOT NULL CHECK (provider IN ('simplefin','gocardless')),
                    label TEXT NOT NULL,
                    secret TEXT NOT NULL,
                    created_at TEXT NOT NULL
                );

                CREATE TABLE chat_messages (
                    id TEXT PRIMARY KEY,
                    thread_id TEXT NOT NULL,
                    role TEXT NOT NULL,
                    body TEXT NOT NULL,
                    created_at TEXT NOT NULL
                );
                CREATE INDEX chat_thread ON chat_messages(thread_id, created_at);

                PRAGMA user_version = 1;
                ",
            )?;
        }
        let version: i64 = self
            .conn
            .query_row("PRAGMA user_version", [], |row| row.get(0))?;
        if version < 2 {
            self.migrate_v2()?;
        }
        Ok(())
    }

    fn migrate_v2(&self) -> Result<(), DbError> {
        self.conn.pragma_update(None, "foreign_keys", "OFF")?;
        self.conn.execute_batch(
            "
            ALTER TABLE settings ADD COLUMN week_starts_on TEXT NOT NULL DEFAULT 'mon';
            ALTER TABLE settings ADD COLUMN use_week INTEGER NOT NULL DEFAULT 0;
            ALTER TABLE settings ADD COLUMN use_day INTEGER NOT NULL DEFAULT 0;
            ALTER TABLE settings ADD COLUMN financial_goal TEXT;
            ALTER TABLE settings ADD COLUMN budget_type TEXT;
            ALTER TABLE settings ADD COLUMN last_backup_on TEXT;

            ALTER TABLE accounts ADD COLUMN closed INTEGER NOT NULL DEFAULT 0;
            ALTER TABLE accounts ADD COLUMN connection_id TEXT;
            ALTER TABLE accounts ADD COLUMN bank_balance_cents INTEGER;
            ALTER TABLE accounts ADD COLUMN last_synced_at TEXT;

            ALTER TABLE categories ADD COLUMN budget_category_id TEXT;
            ALTER TABLE categories ADD COLUMN hidden INTEGER NOT NULL DEFAULT 0;
            ALTER TABLE categories ADD COLUMN carry_over INTEGER NOT NULL DEFAULT 0;

            ALTER TABLE connections ADD COLUMN sync_from TEXT;

            CREATE TABLE payees (
                id TEXT PRIMARY KEY,
                name TEXT NOT NULL
            );
            CREATE UNIQUE INDEX payees_name ON payees(name COLLATE NOCASE);
            CREATE UNIQUE INDEX IF NOT EXISTS accounts_name ON accounts(name COLLATE NOCASE);
            CREATE UNIQUE INDEX IF NOT EXISTS categories_name ON categories(name COLLATE NOCASE);

            CREATE TABLE allocation_rules (
                id TEXT PRIMARY KEY,
                category_id TEXT NOT NULL REFERENCES categories(id),
                role TEXT NOT NULL CHECK (role IN ('spending','savings','debt_paydown')),
                percent_bps INTEGER,
                amount_cents INTEGER
            );
            CREATE TABLE allocation_accounts (
                allocation_rule_id TEXT NOT NULL REFERENCES allocation_rules(id) ON DELETE CASCADE,
                account_id TEXT NOT NULL REFERENCES accounts(id),
                PRIMARY KEY (allocation_rule_id, account_id)
            );
            CREATE UNIQUE INDEX allocation_accounts_account ON allocation_accounts(account_id);

            CREATE TABLE import_matches (
                id TEXT PRIMARY KEY,
                match_text TEXT NOT NULL,
                payee_id TEXT NOT NULL REFERENCES payees(id),
                category_id TEXT REFERENCES categories(id)
            );
            ",
        )?;

        let mut names = Vec::new();
        {
            let mut stmt = self.conn.prepare("SELECT payee FROM transactions")?;
            let rows = stmt.query_map([], |row| row.get::<_, String>(0))?;
            for row in rows {
                names.push(row?);
            }
        }
        {
            let mut stmt = self.conn.prepare("SELECT payee FROM recurring_rules")?;
            let rows = stmt.query_map([], |row| row.get::<_, String>(0))?;
            for row in rows {
                names.push(row?);
            }
        }
        let mut payee_ids: HashMap<String, String> = HashMap::new();
        for name in names {
            let trimmed = name.trim();
            if trimmed.is_empty() {
                continue;
            }
            let key = trimmed.to_lowercase();
            if payee_ids.contains_key(&key) {
                continue;
            }
            let payee_id = id();
            self.conn.execute(
                "INSERT INTO payees (id, name) VALUES (?1, ?2)",
                params![payee_id, trimmed],
            )?;
            payee_ids.insert(key, payee_id);
        }

        self.conn.execute_batch(
            "
            CREATE TABLE transactions_v2 (
                id TEXT PRIMARY KEY,
                account_id TEXT NOT NULL REFERENCES accounts(id),
                posted_on TEXT NOT NULL,
                payee_id TEXT NOT NULL REFERENCES payees(id),
                amount_cents INTEGER NOT NULL CHECK (amount_cents > 0),
                kind TEXT NOT NULL CHECK (kind IN ('income','expense','transfer','debt_payment')),
                category_id TEXT REFERENCES categories(id),
                counterparty_account_id TEXT REFERENCES accounts(id),
                note TEXT NOT NULL DEFAULT '',
                imported_payee TEXT,
                external_id TEXT,
                cleared INTEGER NOT NULL DEFAULT 0,
                reconciled INTEGER NOT NULL DEFAULT 0 CHECK (reconciled = 0 OR cleared = 1),
                schedule_id TEXT,
                created_at TEXT NOT NULL
            );
            ",
        )?;
        let transaction_rows: Vec<(String, String, String, String, i64, String, Option<String>, Option<String>, String, Option<String>, String)> = {
            let mut stmt = self.conn.prepare(
                "SELECT id, account_id, posted_on, payee, amount_cents, kind, category_id,
                        counterparty_account_id, note, external_id, created_at
                 FROM transactions",
            )?;
            let rows = stmt.query_map([], |row| {
                Ok((
                    row.get(0)?,
                    row.get(1)?,
                    row.get(2)?,
                    row.get(3)?,
                    row.get(4)?,
                    row.get(5)?,
                    row.get(6)?,
                    row.get(7)?,
                    row.get(8)?,
                    row.get(9)?,
                    row.get(10)?,
                ))
            })?;
            rows.collect::<Result<Vec<_>, _>>()?
        };
        for row in transaction_rows {
            let key = row.3.trim().to_lowercase();
            let payee_id = payee_ids.get(&key).ok_or_else(|| {
                DbError::Message(format!("payee {} could not be moved", row.3))
            })?;
            self.conn.execute(
                "INSERT INTO transactions_v2 (
                    id, account_id, posted_on, payee_id, amount_cents, kind, category_id,
                    counterparty_account_id, note, external_id, created_at
                 ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11)",
                params![row.0, row.1, row.2, payee_id, row.4, row.5, row.6, row.7, row.8, row.9, row.10],
            )?;
        }

        self.conn.execute_batch(
            "
            CREATE TABLE recurring_v2 (
                id TEXT PRIMARY KEY,
                payee_id TEXT NOT NULL REFERENCES payees(id),
                account_id TEXT NOT NULL REFERENCES accounts(id),
                counterparty_account_id TEXT REFERENCES accounts(id),
                category_id TEXT REFERENCES categories(id),
                amount_cents INTEGER NOT NULL CHECK (amount_cents > 0),
                kind TEXT NOT NULL CHECK (kind IN ('income','expense','transfer','debt_payment')),
                cadence TEXT NOT NULL CHECK (cadence IN ('weekly','monthly')),
                day_of_month INTEGER,
                next_on TEXT NOT NULL,
                active INTEGER NOT NULL DEFAULT 1
            );
            ",
        )?;
        let recurring_rows: Vec<(String, String, String, Option<String>, i64, String, String, Option<i64>, String, i64)> = {
            let mut stmt = self.conn.prepare(
                "SELECT id, payee, account_id, category_id, amount_cents, kind, cadence, day_of_month, next_on, active
                 FROM recurring_rules",
            )?;
            let rows = stmt.query_map([], |row| {
                Ok((
                    row.get(0)?,
                    row.get(1)?,
                    row.get(2)?,
                    row.get(3)?,
                    row.get(4)?,
                    row.get(5)?,
                    row.get(6)?,
                    row.get(7)?,
                    row.get(8)?,
                    row.get(9)?,
                ))
            })?;
            rows.collect::<Result<Vec<_>, _>>()?
        };
        for row in recurring_rows {
            let key = row.1.trim().to_lowercase();
            let payee_id = payee_ids.get(&key).ok_or_else(|| {
                DbError::Message(format!("payee {} could not be moved", row.1))
            })?;
            self.conn.execute(
                "INSERT INTO recurring_v2 (
                    id, payee_id, account_id, category_id, amount_cents, kind, cadence, day_of_month, next_on, active
                 ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10)",
                params![row.0, payee_id, row.2, row.3, row.4, row.5, row.6, row.7, row.8, row.9],
            )?;
        }

        self.conn.execute_batch(
            "
            DROP TABLE transactions;
            ALTER TABLE transactions_v2 RENAME TO transactions;
            CREATE INDEX transactions_posted_on ON transactions(posted_on);
            CREATE INDEX transactions_account ON transactions(account_id);
            CREATE UNIQUE INDEX transactions_external_id
                ON transactions(external_id) WHERE external_id IS NOT NULL;

            DROP TABLE recurring_rules;
            ALTER TABLE recurring_v2 RENAME TO recurring_rules;

            CREATE TABLE transaction_splits (
                id TEXT PRIMARY KEY,
                transaction_id TEXT NOT NULL REFERENCES transactions(id) ON DELETE CASCADE,
                position INTEGER NOT NULL,
                category_id TEXT NOT NULL REFERENCES categories(id),
                amount_cents INTEGER NOT NULL CHECK (amount_cents > 0),
                UNIQUE (transaction_id, position)
            );

            PRAGMA user_version = 2;
            ",
        )?;
        self.conn.pragma_update(None, "foreign_keys", "ON")?;
        Ok(())
    }

    pub fn settings(&self) -> Result<Settings, DbError> {
        self.conn
            .query_row(
                "SELECT currency, week_starts_on, use_week, use_day, financial_goal, budget_type, last_backup_on
                 FROM settings WHERE id = 1",
                [],
                |row| {
                    let goal: Option<String> = row.get(4)?;
                    Ok(Settings {
                        currency: row.get(0)?,
                        week_starts_on: row.get(1)?,
                        use_week: row.get::<_, i64>(2)? == 1,
                        use_day: row.get::<_, i64>(3)? == 1,
                        financial_goal: goal.filter(|value| !value.trim().is_empty()),
                        budget_type: row.get(5)?,
                        last_backup_on: row.get(6)?,
                    })
                },
            )
            .map_err(DbError::from)
    }

    pub fn update_settings(&self, update: &SettingsUpdate) -> Result<Settings, DbError> {
        let current = self.settings()?;
        let currency = match &update.currency {
            Some(value) => parse_currency(value)?,
            None => current.currency,
        };
        let week_starts_on = match &update.week_starts_on {
            Some(value) => Weekday::parse(value)?.as_str().to_string(),
            None => current.week_starts_on,
        };
        let use_week = update.use_week.unwrap_or(current.use_week);
        let use_day = update.use_day.unwrap_or(current.use_day);
        let financial_goal = match &update.financial_goal {
            Some(value) if value.trim().is_empty() => None,
            Some(value) => Some(value.trim().to_string()),
            None => current.financial_goal,
        };
        let budget_type = match &update.budget_type {
            Some(value) => Some(parse_budget_type(value)?),
            None => current.budget_type,
        };
        self.conn.execute(
            "UPDATE settings
             SET currency = ?1, week_starts_on = ?2, use_week = ?3, use_day = ?4,
                 financial_goal = ?5, budget_type = ?6
             WHERE id = 1",
            params![
                currency,
                week_starts_on,
                if use_week { 1 } else { 0 },
                if use_day { 1 } else { 0 },
                financial_goal,
                budget_type
            ],
        )?;
        if update.budget_type.is_some() {
            self.apply_budget_type_defaults()?;
        }
        self.settings()
    }

    pub fn list_accounts(&self) -> Result<Vec<Account>, DbError> {
        let mut stmt = self.conn.prepare(
            "SELECT id, name, kind, opening_balance_cents, external_id
             FROM accounts ORDER BY name COLLATE NOCASE",
        )?;
        let rows = stmt.query_map([], map_account)?;
        rows.collect::<Result<Vec<_>, _>>().map_err(DbError::from)
    }

    pub fn create_account(&self, new: NewAccount) -> Result<Account, DbError> {
        let name = require_name(&new.name)?;
        let kind = AccountKind::parse(&new.kind)?;
        if kind.is_debt() && new.opening_balance_cents < 0 {
            return Err(DbError::Message(
                "a debt account's opening balance is the amount owed and cannot be negative".into(),
            ));
        }
        let account = Account {
            id: id(),
            name,
            kind: kind.as_str().to_string(),
            opening_balance_cents: new.opening_balance_cents,
            external_id: new.external_id,
        };
        self.conn.execute(
            "INSERT INTO accounts (id, name, kind, opening_balance_cents, external_id, created_at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
            params![
                account.id,
                account.name,
                account.kind,
                account.opening_balance_cents,
                account.external_id,
                now_stamp()
            ],
        )?;
        Ok(account)
    }

    pub fn update_account(
        &self,
        account_id: &str,
        name: Option<String>,
        opening_balance_cents: Option<i64>,
    ) -> Result<Account, DbError> {
        let current = self.account(account_id)?;
        let name = match name {
            Some(value) => require_name(&value)?,
            None => current.name,
        };
        let opening = opening_balance_cents.unwrap_or(current.opening_balance_cents);
        if AccountKind::parse(&current.kind)?.is_debt() && opening < 0 {
            return Err(DbError::Message(
                "a debt account's opening balance is the amount owed and cannot be negative".into(),
            ));
        }
        self.conn.execute(
            "UPDATE accounts SET name = ?1, opening_balance_cents = ?2 WHERE id = ?3",
            params![name, opening, account_id],
        )?;
        self.account(account_id)
    }

    pub fn account(&self, account_id: &str) -> Result<Account, DbError> {
        self.conn
            .query_row(
                "SELECT id, name, kind, opening_balance_cents, external_id FROM accounts WHERE id = ?1",
                [account_id],
                map_account,
            )
            .optional()?
            .ok_or_else(|| DbError::Message("account not found".into()))
    }

    pub fn account_by_external(&self, external_id: &str) -> Result<Option<Account>, DbError> {
        Ok(self
            .conn
            .query_row(
                "SELECT id, name, kind, opening_balance_cents, external_id FROM accounts WHERE external_id = ?1",
                [external_id],
                map_account,
            )
            .optional()?)
    }

    pub fn account_by_name(&self, name: &str) -> Result<Option<Account>, DbError> {
        let mut stmt = self.conn.prepare(
            "SELECT id, name, kind, opening_balance_cents, external_id
             FROM accounts WHERE name = ?1 COLLATE NOCASE",
        )?;
        let rows = stmt
            .query_map([name], map_account)?
            .collect::<Result<Vec<_>, _>>()?;
        if rows.len() > 1 {
            return Err(DbError::Message(format!(
                "more than one account is named {name}"
            )));
        }
        Ok(rows.into_iter().next())
    }

    pub fn list_categories(&self) -> Result<Vec<Category>, DbError> {
        let mut stmt = self.conn.prepare(
            "SELECT id, name, kind, budget_category_id, hidden, carry_over
             FROM categories ORDER BY kind, name COLLATE NOCASE",
        )?;
        let rows = stmt.query_map([], map_category)?;
        rows.collect::<Result<Vec<_>, _>>().map_err(DbError::from)
    }

    pub fn create_category(&self, new: NewCategory) -> Result<Category, DbError> {
        let name = require_name(&new.name)?;
        let kind = CategoryKind::parse(&new.kind)?;
        let carry_over = kind == CategoryKind::Expense
            && self.settings()?.budget_type.as_deref() == Some("envelope");
        let category = Category {
            id: id(),
            name,
            kind: kind.as_str().to_string(),
            budget_category_id: None,
            hidden: false,
            carry_over,
        };
        self.conn.execute(
            "INSERT INTO categories (id, name, kind, hidden, carry_over, created_at)
             VALUES (?1, ?2, ?3, 0, ?4, ?5)",
            params![
                category.id,
                category.name,
                category.kind,
                if carry_over { 1 } else { 0 },
                now_stamp()
            ],
        )?;
        Ok(category)
    }

    pub fn update_category(&self, category_id: &str, update: &CategoryUpdate) -> Result<Category, DbError> {
        let current = self.category(category_id)?;
        let name = match &update.name {
            Some(value) => require_name(value)?,
            None => current.name,
        };
        let budget_category_id = match &update.budget_category_id {
            Some(value) => value.clone(),
            None => current.budget_category_id,
        };
        self.validate_budget_category(category_id, budget_category_id.as_deref())?;
        let hidden = update.hidden.unwrap_or(current.hidden);
        let carry_over = update.carry_over.unwrap_or(current.carry_over);
        self.conn.execute(
            "UPDATE categories
             SET name = ?1, budget_category_id = ?2, hidden = ?3, carry_over = ?4
             WHERE id = ?5",
            params![
                name,
                budget_category_id,
                if hidden { 1 } else { 0 },
                if carry_over { 1 } else { 0 },
                category_id
            ],
        )?;
        self.category(category_id)
    }

    fn validate_budget_category(&self, category_id: &str, parent_id: Option<&str>) -> Result<(), DbError> {
        let Some(parent_id) = parent_id else {
            return Ok(());
        };
        if parent_id == category_id {
            return Err(DbError::Message(
                "a category cannot point at itself".into(),
            ));
        }
        let parent = self.category(parent_id)?;
        if parent.budget_category_id.is_some() {
            return Err(DbError::Message(
                "a budget category cannot point at another budget category".into(),
            ));
        }
        let children: i64 = self.conn.query_row(
            "SELECT COUNT(*) FROM categories WHERE budget_category_id = ?1",
            [category_id],
            |row| row.get(0),
        )?;
        if children > 0 {
            return Err(DbError::Message(
                "a category that other categories point at cannot point at a budget category".into(),
            ));
        }
        Ok(())
    }

    pub fn category(&self, category_id: &str) -> Result<Category, DbError> {
        self.conn
            .query_row(
                "SELECT id, name, kind, budget_category_id, hidden, carry_over
                 FROM categories WHERE id = ?1",
                [category_id],
                map_category,
            )
            .optional()?
            .ok_or_else(|| DbError::Message("category not found".into()))
    }

    pub fn category_by_name(&self, name: &str) -> Result<Option<Category>, DbError> {
        Ok(self
            .conn
            .query_row(
                "SELECT id, name, kind, budget_category_id, hidden, carry_over
                 FROM categories WHERE name = ?1 COLLATE NOCASE",
                [name],
                map_category,
            )
            .optional()?)
    }

    pub fn budget(&self, period: &str) -> Result<Vec<BudgetLine>, DbError> {
        let (start, end) = period_bounds(period)?;
        let categories = self.list_categories()?;
        let mut lines = Vec::with_capacity(categories.len());
        for category in categories {
            let planned: i64 = self
                .conn
                .query_row(
                    "SELECT planned_cents FROM budget_lines WHERE category_id = ?1 AND period = ?2",
                    params![category.id, period],
                    |row| row.get(0),
                )
                .optional()?
                .unwrap_or(0);
            let actual = self.category_actual(&category.id, &category.kind, &start, &end)?;
            lines.push(BudgetLine {
                category_id: category.id,
                name: category.name,
                kind: category.kind,
                planned_cents: planned,
                actual_cents: actual,
            });
        }
        Ok(lines)
    }

    pub fn set_budget(&self, period: &str, lines: &[(String, i64)]) -> Result<(), DbError> {
        parse_period(period)?;
        self.enforce_assignment_cap(period, lines)?;
        let tx = self.conn.unchecked_transaction()?;
        for (category_id, planned) in lines {
            if *planned < 0 {
                return Err(DbError::Message("a planned amount cannot be negative".into()));
            }
            let exists: Option<String> = tx
                .query_row(
                    "SELECT id FROM categories WHERE id = ?1",
                    [category_id],
                    |row| row.get(0),
                )
                .optional()?;
            if exists.is_none() {
                return Err(DbError::Message("category not found".into()));
            }
            tx.execute(
                "INSERT INTO budget_lines (category_id, period, planned_cents) VALUES (?1, ?2, ?3)
                 ON CONFLICT(category_id, period) DO UPDATE SET planned_cents = excluded.planned_cents",
                params![category_id, period, planned],
            )?;
        }
        tx.commit()?;
        Ok(())
    }

    pub fn list_transactions(
        &self,
        period: Option<&str>,
        account_id: Option<&str>,
    ) -> Result<Vec<Transaction>, DbError> {
        let (start, end) = match period {
            Some(period) => {
                let bounds = period_bounds(period)?;
                (Some(bounds.0), Some(bounds.1))
            }
            None => (None, None),
        };
        let mut stmt = self.conn.prepare(
            "SELECT t.id, t.account_id, t.posted_on, p.name, t.amount_cents, t.kind, t.category_id,
                    t.counterparty_account_id, t.note, t.external_id
             FROM transactions t
             JOIN payees p ON p.id = t.payee_id
             WHERE (?1 IS NULL OR t.account_id = ?1 OR t.counterparty_account_id = ?1)
               AND (?2 IS NULL OR (t.posted_on >= ?2 AND t.posted_on < ?3))
             ORDER BY t.posted_on DESC, t.created_at DESC",
        )?;
        let mut rows = stmt
            .query_map(params![account_id, start, end], map_transaction)?
            .collect::<Result<Vec<_>, _>>()?;
        self.attach_splits(&mut rows)?;
        Ok(rows)
    }

    pub fn effects(&self) -> Result<Vec<TxEffect>, DbError> {
        let mut stmt = self.conn.prepare(
            "SELECT account_id, counterparty_account_id, kind, amount_cents FROM transactions",
        )?;
        let rows = stmt.query_map([], |row| {
            Ok(TxEffect {
                account_id: row.get(0)?,
                counterparty_account_id: row.get(1)?,
                kind: TxKind::parse(&row.get::<_, String>(2)?).unwrap_or(TxKind::Expense),
                amount_cents: row.get(3)?,
            })
        })?;
        rows.collect::<Result<Vec<_>, _>>().map_err(DbError::from)
    }

    pub fn balances(&self) -> Result<Vec<(Account, i64)>, DbError> {
        let accounts = self.list_accounts()?;
        let effects = self.effects()?;
        let mut out = Vec::with_capacity(accounts.len());
        for account in accounts {
            let kind = AccountKind::parse(&account.kind)?;
            let balance = account_balance(
                account.opening_balance_cents,
                &account.id,
                kind,
                &effects,
            );
            out.push((account, balance));
        }
        Ok(out)
    }

    pub fn create_transaction(&self, new: NewTransaction) -> Result<Transaction, DbError> {
        self.insert_transaction(&new, None)
    }

    fn insert_transaction(
        &self,
        new: &NewTransaction,
        existing_id: Option<String>,
    ) -> Result<Transaction, DbError> {
        let payee = require_name(&new.payee)?;
        parse_iso_date(&new.posted_on)?;
        let kind = TxKind::parse(&new.kind)?;
        let source = self.account(&new.account_id)?;
        let dest = match &new.counterparty_account_id {
            Some(account_id) => Some(self.account(account_id)?),
            None => None,
        };
        if dest.as_ref().map(|item| &item.id) == Some(&source.id) {
            return Err(DbError::Message(
                "the source and destination must be different accounts".into(),
            ));
        }
        let category = match &new.category_id {
            Some(category_id) => Some(self.category(category_id)?),
            None => None,
        };
        validate_transaction(&TxDraft {
            kind,
            amount_cents: new.amount_cents,
            source_kind: AccountKind::parse(&source.kind)?,
            dest_kind: dest
                .as_ref()
                .map(|item| AccountKind::parse(&item.kind))
                .transpose()?,
            category_kind: category
                .as_ref()
                .map(|item| CategoryKind::parse(&item.kind))
                .transpose()?,
            require_category: new.require_category,
        })?;
        let mut category_id = category.map(|item| item.id);
        let splits = self.validated_splits(kind, new.amount_cents, &new.splits)?;
        if !splits.is_empty() {
            if category_id.is_some() {
                return Err(DbError::Message(
                    "a split transaction has no category of its own".into(),
                ));
            }
            category_id = None;
        }
        let payee_id = self.ensure_payee(&payee)?;
        let transaction_id = existing_id.unwrap_or_else(id);
        self.conn.execute(
            "INSERT INTO transactions (
                id, account_id, posted_on, payee_id, amount_cents, kind, category_id,
                counterparty_account_id, note, external_id, created_at
             ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11)",
            params![
                transaction_id,
                source.id,
                new.posted_on,
                payee_id,
                new.amount_cents,
                kind.as_str(),
                category_id,
                dest.map(|item| item.id),
                new.note,
                new.external_id,
                now_stamp()
            ],
        )?;
        self.write_splits(&transaction_id, &splits)?;
        self.transaction(&transaction_id)
    }

    pub fn update_transaction(
        &self,
        transaction_id: &str,
        payee: Option<String>,
        posted_on: Option<String>,
        note: Option<String>,
        category_id: Option<Option<String>>,
    ) -> Result<Transaction, DbError> {
        let current = self.transaction(transaction_id)?;
        let payee = match payee {
            Some(value) => require_name(&value)?,
            None => current.payee,
        };
        let posted_on = posted_on.unwrap_or(current.posted_on);
        parse_iso_date(&posted_on)?;
        let note = note.unwrap_or(current.note);
        let category_id = match category_id {
            Some(value) => value,
            None => current.category_id,
        };
        let kind = TxKind::parse(&current.kind)?;
        let source = self.account(&current.account_id)?;
        let dest = match &current.counterparty_account_id {
            Some(account_id) => Some(self.account(account_id)?),
            None => None,
        };
        let category = match &category_id {
            Some(value) => Some(self.category(value)?),
            None => None,
        };
        let require_category = false;
        validate_transaction(&TxDraft {
            kind,
            amount_cents: current.amount_cents,
            source_kind: AccountKind::parse(&source.kind)?,
            dest_kind: dest
                .as_ref()
                .map(|item| AccountKind::parse(&item.kind))
                .transpose()?,
            category_kind: category
                .as_ref()
                .map(|item| CategoryKind::parse(&item.kind))
                .transpose()?,
            require_category,
        })?;
        let stored_category = if matches!(kind, TxKind::Transfer | TxKind::DebtPayment) || !current.splits.is_empty()
        {
            None
        } else {
            category_id
        };
        let payee_id = self.ensure_payee(&payee)?;
        self.conn.execute(
            "UPDATE transactions
             SET payee_id = ?1, posted_on = ?2, note = ?3, category_id = ?4
             WHERE id = ?5",
            params![payee_id, posted_on, note, stored_category, transaction_id],
        )?;
        self.transaction(transaction_id)
    }

    pub fn delete_transaction(&self, transaction_id: &str) -> Result<(), DbError> {
        let changed = self
            .conn
            .execute("DELETE FROM transactions WHERE id = ?1", [transaction_id])?;
        if changed == 0 {
            return Err(DbError::Message("transaction not found".into()));
        }
        Ok(())
    }

    pub fn transaction(&self, transaction_id: &str) -> Result<Transaction, DbError> {
        let mut transaction = self
            .conn
            .query_row(
                "SELECT t.id, t.account_id, t.posted_on, p.name, t.amount_cents, t.kind, t.category_id,
                        t.counterparty_account_id, t.note, t.external_id
                 FROM transactions t
                 JOIN payees p ON p.id = t.payee_id
                 WHERE t.id = ?1",
                [transaction_id],
                map_transaction,
            )
            .optional()?
            .ok_or_else(|| DbError::Message("transaction not found".into()))?;
        self.attach_splits(std::slice::from_mut(&mut transaction))?;
        Ok(transaction)
    }

    pub fn apply_import(&self, rows: &[ImportRow]) -> Result<ImportReport, DbError> {
        let mut report = ImportReport::default();
        for row in rows {
            if row.external_id.is_empty() {
                report.skipped += 1;
                push_error(&mut report, "a row is missing an external id");
                continue;
            }
            let exists: Option<i64> = self
                .conn
                .query_row(
                    "SELECT 1 FROM transactions WHERE external_id = ?1",
                    [&row.external_id],
                    |row| row.get(0),
                )
                .optional()?;
            if exists.is_some() {
                report.skipped += 1;
                continue;
            }
            let new = NewTransaction {
                account_id: row.account_id.clone(),
                posted_on: row.posted_on.clone(),
                payee: row.payee.clone(),
                amount_cents: row.amount_cents,
                kind: row.kind.as_str().to_string(),
                category_id: row.category_id.clone(),
                counterparty_account_id: row.counterparty_account_id.clone(),
                note: String::new(),
                external_id: Some(row.external_id.clone()),
                require_category: false,
                splits: Vec::new(),
            };
            match self.insert_transaction(&new, None) {
                Ok(_) => report.added += 1,
                Err(err) => {
                    report.skipped += 1;
                    push_error(&mut report, &err.to_string());
                }
            }
        }
        Ok(report)
    }

    pub fn list_recurring(&self) -> Result<Vec<Recurring>, DbError> {
        let mut stmt = self.conn.prepare(
            "SELECT r.id, p.name, r.account_id, r.category_id, r.amount_cents, r.kind, r.cadence,
                    r.day_of_month, r.next_on, r.active
             FROM recurring_rules r
             JOIN payees p ON p.id = r.payee_id
             ORDER BY p.name COLLATE NOCASE",
        )?;
        let rows = stmt.query_map([], |row| {
            Ok(Recurring {
                id: row.get(0)?,
                payee: row.get(1)?,
                account_id: row.get(2)?,
                category_id: row.get(3)?,
                amount_cents: row.get(4)?,
                kind: row.get(5)?,
                cadence: row.get(6)?,
                day_of_month: row.get(7)?,
                next_on: row.get(8)?,
                active: row.get::<_, i64>(9)? == 1,
            })
        })?;
        rows.collect::<Result<Vec<_>, _>>().map_err(DbError::from)
    }

    pub fn create_recurring(&self, new: NewRecurring) -> Result<Recurring, DbError> {
        let payee = require_name(&new.payee)?;
        parse_iso_date(&new.next_on)?;
        let kind = TxKind::parse(&new.kind)?;
        let cadence = Cadence::parse(&new.cadence)?;
        if new.amount_cents <= 0 {
            return Err(DbError::Message("amount must be greater than zero".into()));
        }
        self.account(&new.account_id)?;
        if let Some(category_id) = &new.category_id {
            self.category(category_id)?;
        }
        let payee_id = self.ensure_payee(&payee)?;
        let recurring = Recurring {
            id: id(),
            payee,
            account_id: new.account_id.clone(),
            category_id: new.category_id.clone(),
            amount_cents: new.amount_cents,
            kind: kind.as_str().to_string(),
            cadence: cadence.as_str().to_string(),
            day_of_month: new.day_of_month,
            next_on: new.next_on.clone(),
            active: true,
        };
        self.conn.execute(
            "INSERT INTO recurring_rules (
                id, payee_id, account_id, category_id, amount_cents, kind, cadence, day_of_month, next_on, active
             ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, 1)",
            params![
                recurring.id,
                payee_id,
                recurring.account_id,
                recurring.category_id,
                recurring.amount_cents,
                recurring.kind,
                recurring.cadence,
                recurring.day_of_month,
                recurring.next_on
            ],
        )?;
        Ok(recurring)
    }

    pub fn set_recurring_active(&self, recurring_id: &str, active: bool) -> Result<Recurring, DbError> {
        let changed = self.conn.execute(
            "UPDATE recurring_rules SET active = ?1 WHERE id = ?2",
            params![if active { 1 } else { 0 }, recurring_id],
        )?;
        if changed == 0 {
            return Err(DbError::Message("recurring rule not found".into()));
        }
        self.list_recurring()?
            .into_iter()
            .find(|item| item.id == recurring_id)
            .ok_or_else(|| DbError::Message("recurring rule not found".into()))
    }

    pub fn detected_recurring(&self) -> Result<Vec<DetectedRecurring>, DbError> {
        let mut stmt = self.conn.prepare(
            "SELECT lower(p.name) AS payee,
                    COUNT(DISTINCT substr(t.posted_on, 1, 7)) AS months,
                    SUM(t.amount_cents) AS total_cents
             FROM transactions t
             JOIN payees p ON p.id = t.payee_id
             WHERE t.kind = 'expense'
             GROUP BY lower(p.name)
             HAVING months >= 2
             ORDER BY months DESC, total_cents DESC",
        )?;
        let rows = stmt.query_map([], |row| {
            Ok(DetectedRecurring {
                payee: row.get(0)?,
                months: row.get(1)?,
                total_cents: row.get(2)?,
            })
        })?;
        rows.collect::<Result<Vec<_>, _>>().map_err(DbError::from)
    }

    pub fn list_connections(&self) -> Result<Vec<ConnectionRow>, DbError> {
        let mut stmt = self.conn.prepare(
            "SELECT id, provider, label, secret FROM connections ORDER BY created_at",
        )?;
        let rows = stmt.query_map([], |row| {
            Ok(ConnectionRow {
                id: row.get(0)?,
                provider: row.get(1)?,
                label: row.get(2)?,
                secret: row.get(3)?,
            })
        })?;
        rows.collect::<Result<Vec<_>, _>>().map_err(DbError::from)
    }

    pub fn create_connection(
        &self,
        provider: &str,
        label: &str,
        secret: &str,
    ) -> Result<ConnectionRow, DbError> {
        if provider != "simplefin" && provider != "gocardless" {
            return Err(DbError::Message("unknown provider".into()));
        }
        let label = require_name(label)?;
        if secret.trim().is_empty() {
            return Err(DbError::Message("connection details are empty".into()));
        }
        let row = ConnectionRow {
            id: id(),
            provider: provider.to_string(),
            label,
            secret: secret.to_string(),
        };
        self.conn.execute(
            "INSERT INTO connections (id, provider, label, secret, created_at) VALUES (?1, ?2, ?3, ?4, ?5)",
            params![row.id, row.provider, row.label, row.secret, now_stamp()],
        )?;
        Ok(row)
    }

    pub fn connection(&self, connection_id: &str) -> Result<ConnectionRow, DbError> {
        self.conn
            .query_row(
                "SELECT id, provider, label, secret FROM connections WHERE id = ?1",
                [connection_id],
                |row| {
                    Ok(ConnectionRow {
                        id: row.get(0)?,
                        provider: row.get(1)?,
                        label: row.get(2)?,
                        secret: row.get(3)?,
                    })
                },
            )
            .optional()?
            .ok_or_else(|| DbError::Message("connection not found".into()))
    }

    pub fn save_chat_message(
        &self,
        thread_id: &str,
        role: &str,
        body: &str,
    ) -> Result<ChatMessage, DbError> {
        let message = ChatMessage {
            id: id(),
            thread_id: thread_id.to_string(),
            role: role.to_string(),
            body: body.to_string(),
            created_at: now_stamp(),
        };
        self.conn.execute(
            "INSERT INTO chat_messages (id, thread_id, role, body, created_at) VALUES (?1, ?2, ?3, ?4, ?5)",
            params![
                message.id,
                message.thread_id,
                message.role,
                message.body,
                message.created_at
            ],
        )?;
        Ok(message)
    }

    pub fn list_chat(&self, thread_id: &str) -> Result<Vec<ChatMessage>, DbError> {
        let mut stmt = self.conn.prepare(
            "SELECT id, thread_id, role, body, created_at
             FROM chat_messages WHERE thread_id = ?1 ORDER BY created_at, id",
        )?;
        let rows = stmt.query_map([thread_id], |row| {
            Ok(ChatMessage {
                id: row.get(0)?,
                thread_id: row.get(1)?,
                role: row.get(2)?,
                body: row.get(3)?,
                created_at: row.get(4)?,
            })
        })?;
        rows.collect::<Result<Vec<_>, _>>().map_err(DbError::from)
    }

    pub fn list_payees(&self) -> Result<Vec<Payee>, DbError> {
        let mut stmt = self
            .conn
            .prepare("SELECT id, name FROM payees ORDER BY name COLLATE NOCASE")?;
        let rows = stmt.query_map([], |row| {
            Ok(Payee {
                id: row.get(0)?,
                name: row.get(1)?,
            })
        })?;
        rows.collect::<Result<Vec<_>, _>>().map_err(DbError::from)
    }

    pub fn create_payee(&self, name: &str) -> Result<Payee, DbError> {
        let id = self.ensure_payee(name)?;
        self.payee(&id)
    }

    pub fn update_payee(&self, payee_id: &str, name: &str) -> Result<Payee, DbError> {
        let name = require_name(name)?;
        let changed = self.conn.execute(
            "UPDATE payees SET name = ?1 WHERE id = ?2",
            params![name, payee_id],
        )?;
        if changed == 0 {
            return Err(DbError::Message("payee not found".into()));
        }
        self.payee(payee_id)
    }

    pub fn list_allocations(&self) -> Result<Vec<AllocationRule>, DbError> {
        let mut stmt = self.conn.prepare(
            "SELECT r.id, r.category_id, c.name, r.role, r.percent_bps, r.amount_cents
             FROM allocation_rules r
             JOIN categories c ON c.id = r.category_id
             ORDER BY r.rowid",
        )?;
        let mut rules = stmt
            .query_map([], |row| {
                Ok(AllocationRule {
                    id: row.get(0)?,
                    category_id: row.get(1)?,
                    name: row.get(2)?,
                    role: row.get(3)?,
                    percent_bps: row.get(4)?,
                    amount_cents: row.get(5)?,
                    account_ids: Vec::new(),
                })
            })?
            .collect::<Result<Vec<_>, _>>()?;
        for rule in &mut rules {
            let mut accounts = self.conn.prepare(
                "SELECT account_id FROM allocation_accounts WHERE allocation_rule_id = ?1 ORDER BY account_id",
            )?;
            rule.account_ids = accounts
                .query_map([&rule.id], |row| row.get(0))?
                .collect::<Result<Vec<_>, _>>()?;
        }
        Ok(rules)
    }

    pub fn replace_allocations(&self, rules: &[NewAllocation]) -> Result<Vec<AllocationRule>, DbError> {
        let settings = self.settings()?;
        let budget_type = settings.budget_type.ok_or_else(|| {
            DbError::Message("choose a budget type before saving its rules".into())
        })?;
        self.validate_allocations(&budget_type, rules)?;
        let tx = self.conn.unchecked_transaction()?;
        tx.execute("DELETE FROM allocation_rules", [])?;
        for rule in rules {
            let rule_id = id();
            tx.execute(
                "INSERT INTO allocation_rules (id, category_id, role, percent_bps, amount_cents)
                 VALUES (?1, ?2, ?3, ?4, ?5)",
                params![
                    rule_id,
                    rule.category_id,
                    rule.role,
                    rule.percent_bps,
                    rule.amount_cents
                ],
            )?;
            for account_id in &rule.account_ids {
                tx.execute(
                    "INSERT INTO allocation_accounts (allocation_rule_id, account_id) VALUES (?1, ?2)",
                    params![rule_id, account_id],
                )?;
            }
        }
        tx.commit()?;
        self.list_allocations()
    }

    pub fn summary(&self, period: &str) -> Result<Summary, DbError> {
        let (start, end) = period_bounds(period)?;
        let settings = self.settings()?;
        let income_cents = self.sum_kind("income", &start, &end)?;
        let outflows_cents = self.sum_kind("expense", &start, &end)?;
        let balances = self.balances()?;
        let worth = net_worth(
            &balances
                .iter()
                .map(|(account, balance)| {
                    (
                        AccountKind::parse(&account.kind).unwrap_or(AccountKind::Checking),
                        *balance,
                    )
                })
                .collect::<Vec<_>>(),
        );
        let rules = self.summary_rules(period, &start, &end, income_cents, &settings)?;
        let envelopes = if settings.budget_type.as_deref() == Some("envelope") {
            self.envelope_lines(period)?
        } else {
            Vec::new()
        };
        let shares = self.summary_shares(period, &settings, &rules, &envelopes)?;
        let uncategorized = self.uncategorized()?;
        let assignment = self.assignment_check(&settings, income_cents, period)?;
        Ok(Summary {
            period: period.to_string(),
            currency: settings.currency,
            budget_type: settings.budget_type,
            income_cents,
            outflows_cents,
            money_in_cents: income_cents,
            money_out_cents: outflows_cents,
            difference_cents: income_cents - outflows_cents,
            assets_cents: worth.assets_cents,
            liabilities_cents: worth.liabilities_cents,
            net_cents: worth.net_cents,
            rules,
            envelopes,
            days: if settings.use_day { shares.0 } else { Vec::new() },
            weeks: if settings.use_week { shares.1 } else { Vec::new() },
            uncategorized,
            assignment,
        })
    }

    fn ensure_payee(&self, name: &str) -> Result<String, DbError> {
        let name = require_name(name)?;
        if let Some(existing) = self.payee_by_name(&name)? {
            return Ok(existing.id);
        }
        let payee_id = id();
        self.conn.execute(
            "INSERT INTO payees (id, name) VALUES (?1, ?2)",
            params![payee_id, name],
        )?;
        Ok(payee_id)
    }

    fn payee(&self, payee_id: &str) -> Result<Payee, DbError> {
        self.conn
            .query_row(
                "SELECT id, name FROM payees WHERE id = ?1",
                [payee_id],
                |row| {
                    Ok(Payee {
                        id: row.get(0)?,
                        name: row.get(1)?,
                    })
                },
            )
            .optional()?
            .ok_or_else(|| DbError::Message("payee not found".into()))
    }

    fn payee_by_name(&self, name: &str) -> Result<Option<Payee>, DbError> {
        Ok(self
            .conn
            .query_row(
                "SELECT id, name FROM payees WHERE name = ?1 COLLATE NOCASE",
                [name],
                |row| {
                    Ok(Payee {
                        id: row.get(0)?,
                        name: row.get(1)?,
                    })
                },
            )
            .optional()?)
    }

    fn attach_splits(&self, transactions: &mut [Transaction]) -> Result<(), DbError> {
        if transactions.is_empty() {
            return Ok(());
        }
        let mut stmt = self.conn.prepare(
            "SELECT transaction_id, category_id, amount_cents
             FROM transaction_splits ORDER BY transaction_id, position",
        )?;
        let rows = stmt.query_map([], |row| {
            Ok((row.get::<_, String>(0)?, row.get::<_, String>(1)?, row.get::<_, i64>(2)?))
        })?;
        let mut grouped: HashMap<String, Vec<Split>> = HashMap::new();
        for row in rows {
            let (transaction_id, category_id, amount_cents) = row?;
            grouped.entry(transaction_id).or_default().push(Split {
                category_id,
                amount_cents,
            });
        }
        for transaction in transactions {
            if let Some(splits) = grouped.remove(&transaction.id) {
                transaction.splits = splits;
            }
        }
        Ok(())
    }

    fn write_splits(&self, transaction_id: &str, splits: &[NewSplit]) -> Result<(), DbError> {
        for (index, split) in splits.iter().enumerate() {
            self.conn.execute(
                "INSERT INTO transaction_splits (id, transaction_id, position, category_id, amount_cents)
                 VALUES (?1, ?2, ?3, ?4, ?5)",
                params![id(), transaction_id, (index + 1) as i64, split.category_id, split.amount_cents],
            )?;
        }
        Ok(())
    }

    fn validated_splits(
        &self,
        kind: TxKind,
        amount_cents: i64,
        splits: &[NewSplit],
    ) -> Result<Vec<NewSplit>, DbError> {
        if splits.is_empty() {
            return Ok(Vec::new());
        }
        if !matches!(kind, TxKind::Income | TxKind::Expense) {
            return Err(DbError::Message(
                "only income and expenses can be split".into(),
            ));
        }
        let mut total = 0i64;
        let mut checked = Vec::new();
        for split in splits {
            if split.amount_cents <= 0 {
                return Err(DbError::Message("a split amount must be greater than zero".into()));
            }
            let category = self.category(&split.category_id)?;
            let category_kind = CategoryKind::parse(&category.kind)?;
            let expected = if kind == TxKind::Income {
                CategoryKind::Income
            } else {
                CategoryKind::Expense
            };
            if category_kind != expected {
                return Err(DbError::Message(
                    "a split category has to match the transaction".into(),
                ));
            }
            total += split.amount_cents;
            checked.push(NewSplit {
                category_id: category.id,
                amount_cents: split.amount_cents,
            });
        }
        if total != amount_cents {
            return Err(DbError::Message(
                "split amounts have to add up to the transaction".into(),
            ));
        }
        Ok(checked)
    }

    fn category_actual(&self, category_id: &str, kind: &str, start: &str, end: &str) -> Result<i64, DbError> {
        self.conn
            .query_row(
                "SELECT COALESCE(SUM(amount_cents), 0) FROM (
                    SELECT amount_cents FROM transactions
                    WHERE category_id = ?1 AND kind = ?2 AND posted_on >= ?3 AND posted_on < ?4
                    UNION ALL
                    SELECT s.amount_cents FROM transaction_splits s
                    JOIN transactions t ON t.id = s.transaction_id
                    WHERE s.category_id = ?1 AND t.kind = ?2 AND t.posted_on >= ?3 AND t.posted_on < ?4
                 )",
                params![category_id, kind, start, end],
                |row| row.get(0),
            )
            .map_err(DbError::from)
    }

    fn rolled_actual(&self, category_id: &str, kind: &str, start: &str, end: &str) -> Result<i64, DbError> {
        let mut total = self.category_actual(category_id, kind, start, end)?;
        let mut stmt = self.conn.prepare(
            "SELECT id, kind FROM categories WHERE budget_category_id = ?1",
        )?;
        let children = stmt
            .query_map([category_id], |row| Ok((row.get::<_, String>(0)?, row.get::<_, String>(1)?)))?
            .collect::<Result<Vec<_>, _>>()?;
        for (child_id, child_kind) in children {
            if child_kind == kind {
                total += self.category_actual(&child_id, kind, start, end)?;
            }
        }
        Ok(total)
    }

    fn sum_kind(&self, kind: &str, start: &str, end: &str) -> Result<i64, DbError> {
        self.conn
            .query_row(
                "SELECT COALESCE(SUM(amount_cents), 0) FROM transactions
                 WHERE kind = ?1 AND posted_on >= ?2 AND posted_on < ?3",
                params![kind, start, end],
                |row| row.get(0),
            )
            .map_err(DbError::from)
    }

    fn uncategorized(&self) -> Result<Vec<Transaction>, DbError> {
        let mut stmt = self.conn.prepare(
            "SELECT t.id, t.account_id, t.posted_on, p.name, t.amount_cents, t.kind, t.category_id,
                    t.counterparty_account_id, t.note, t.external_id
             FROM transactions t
             JOIN payees p ON p.id = t.payee_id
             WHERE t.kind IN ('income', 'expense')
               AND t.category_id IS NULL
               AND NOT EXISTS (SELECT 1 FROM transaction_splits s WHERE s.transaction_id = t.id)
             ORDER BY t.posted_on, t.created_at",
        )?;
        let rows = stmt.query_map([], map_transaction)?;
        rows.collect::<Result<Vec<_>, _>>().map_err(DbError::from)
    }

    fn apply_budget_type_defaults(&self) -> Result<(), DbError> {
        let budget_type = self.settings()?.budget_type.unwrap_or_default();
        self.conn.execute("DELETE FROM allocation_rules", [])?;
        match budget_type.as_str() {
            "fifty_thirty_twenty" => {
                let needs = self.ensure_expense_category("Needs")?;
                let wants = self.ensure_expense_category("Wants")?;
                let savings = self.ensure_expense_category("Savings")?;
                self.insert_rule(&needs, "spending", Some(5000), None)?;
                self.insert_rule(&wants, "spending", Some(3000), None)?;
                self.insert_rule(&savings, "savings", Some(2000), None)?;
                self.conn.execute("UPDATE categories SET carry_over = 0", [])?;
            }
            "pay_yourself_first" => {
                let savings = self.ensure_expense_category("Savings")?;
                self.insert_rule(&savings, "savings", Some(2000), None)?;
                self.conn.execute("UPDATE categories SET carry_over = 0", [])?;
            }
            "envelope" => {
                self.conn
                    .execute("UPDATE categories SET carry_over = 1 WHERE kind = 'expense'", [])?;
            }
            _ => {
                self.conn.execute("UPDATE categories SET carry_over = 0", [])?;
            }
        }
        Ok(())
    }

    fn ensure_expense_category(&self, name: &str) -> Result<String, DbError> {
        if let Some(existing) = self.category_by_name(name)? {
            return Ok(existing.id);
        }
        Ok(self
            .create_category(NewCategory {
                name: name.to_string(),
                kind: "expense".to_string(),
            })?
            .id)
    }

    fn insert_rule(
        &self,
        category_id: &str,
        role: &str,
        percent_bps: Option<i64>,
        amount_cents: Option<i64>,
    ) -> Result<(), DbError> {
        self.conn.execute(
            "INSERT INTO allocation_rules (id, category_id, role, percent_bps, amount_cents)
             VALUES (?1, ?2, ?3, ?4, ?5)",
            params![id(), category_id, role, percent_bps, amount_cents],
        )?;
        Ok(())
    }

    fn validate_allocations(&self, budget_type: &str, rules: &[NewAllocation]) -> Result<(), DbError> {
        if budget_type == "no_budget" || budget_type == "envelope" || budget_type == "zero_based" {
            if rules.is_empty() {
                return Ok(());
            }
            return Err(DbError::Message(
                "this budget type does not use percentage or set-aside rules".into(),
            ));
        }
        let mut seen_accounts = HashSet::new();
        let mut percent_total = 0i64;
        for rule in rules {
            let category = self.category(&rule.category_id)?;
            if category.budget_category_id.is_some() {
                return Err(DbError::Message(
                    "a rule belongs on the budget category, not a category that points at one".into(),
                ));
            }
            let role = PlanRole::parse(&rule.role)?;
            match budget_type {
                "fifty_thirty_twenty" => {
                    if rule.percent_bps.is_none() || rule.amount_cents.is_some() {
                        return Err(DbError::Message(
                            "a 50/30/20 rule needs a percentage and no fixed amount".into(),
                        ));
                    }
                    if !matches!(role, PlanRole::Spending | PlanRole::Savings) {
                        return Err(DbError::Message(
                            "a 50/30/20 rule is spending or savings".into(),
                        ));
                    }
                    percent_total += rule.percent_bps.unwrap_or(0);
                }
                "pay_yourself_first" => {
                    let has_percent = rule.percent_bps.is_some();
                    let has_amount = rule.amount_cents.is_some();
                    if has_percent == has_amount {
                        return Err(DbError::Message(
                            "a set-aside is either a percentage or a fixed amount".into(),
                        ));
                    }
                    if !matches!(role, PlanRole::Savings | PlanRole::DebtPaydown) {
                        return Err(DbError::Message(
                            "a set-aside is savings or debt paydown".into(),
                        ));
                    }
                }
                _ => return Err(DbError::Message("unknown budget type".into())),
            }
            for account_id in &rule.account_ids {
                if !seen_accounts.insert(account_id.clone()) {
                    return Err(DbError::Message(
                        "an account can be marked for only one rule".into(),
                    ));
                }
                let account = self.account(account_id)?;
                let kind = AccountKind::parse(&account.kind)?;
                match role {
                    PlanRole::Savings => {
                        if kind != AccountKind::Savings {
                            return Err(DbError::Message(
                                "a savings rule can mark only savings accounts".into(),
                            ));
                        }
                    }
                    PlanRole::DebtPaydown => {
                        if !kind.is_debt() {
                            return Err(DbError::Message(
                                "a debt-paydown rule can mark only cards and loans".into(),
                            ));
                        }
                    }
                    PlanRole::Spending => {
                        return Err(DbError::Message(
                            "a spending rule has no linked accounts".into(),
                        ));
                    }
                }
            }
        }
        if budget_type == "fifty_thirty_twenty" && percent_total != 10_000 {
            return Err(DbError::Message(
                "the percentages have to add up to 100%".into(),
            ));
        }
        Ok(())
    }

    fn summary_rules(
        &self,
        period: &str,
        start: &str,
        end: &str,
        income_cents: i64,
        settings: &Settings,
    ) -> Result<Vec<SummaryRule>, DbError> {
        let allocations = self.list_allocations()?;
        if !allocations.is_empty() {
            let percentages: Vec<i64> = if settings.budget_type.as_deref() == Some("fifty_thirty_twenty") {
                allocate_percentages(
                    income_cents,
                    &allocations
                        .iter()
                        .map(|rule| rule.percent_bps.unwrap_or(0))
                        .collect::<Vec<_>>(),
                )
            } else {
                Vec::new()
            };
            let mut rules = Vec::new();
            for (index, rule) in allocations.iter().enumerate() {
                let percentage = rule.percent_bps.is_some();
                let planned = if settings.budget_type.as_deref() == Some("fifty_thirty_twenty") {
                    percentages.get(index).copied().unwrap_or(0)
                } else if let Some(bps) = rule.percent_bps {
                    nearest_percent(income_cents, bps)
                } else {
                    rule.amount_cents.unwrap_or(0)
                };
                let role = PlanRole::parse(&rule.role)?;
                let actual = match role {
                    PlanRole::Spending => self.rolled_actual(&rule.category_id, "expense", start, end)?,
                    PlanRole::Savings => self.marked_actual(&rule.id, "transfer", start, end)?,
                    PlanRole::DebtPaydown => self.marked_actual(&rule.id, "debt_payment", start, end)?,
                };
                let evaluation = evaluate_rule(
                    role,
                    planned,
                    actual,
                    !rule.account_ids.is_empty(),
                    income_cents,
                    percentage,
                );
                rules.push(SummaryRule {
                    category_id: rule.category_id.clone(),
                    name: rule.name.clone(),
                    role: rule.role.clone(),
                    planned_cents: planned,
                    actual_cents: actual,
                    checked: evaluation.checked,
                    met: evaluation.met,
                    difference_cents: evaluation.difference_cents,
                });
            }
            return Ok(rules);
        }
        if matches!(settings.budget_type.as_deref(), Some("envelope") | Some("zero_based")) {
            let mut rules = Vec::new();
            for category in self.list_categories()? {
                if category.kind != "expense" || category.budget_category_id.is_some() {
                    continue;
                }
                let assigned = self.planned_cents(&category.id, period)?;
                let spent = self.rolled_actual(&category.id, "expense", start, end)?;
                let planned = if settings.budget_type.as_deref() == Some("envelope") && category.carry_over {
                    let carried = self.carried_in(&category, period)?;
                    carried + assigned
                } else {
                    assigned
                };
                let evaluation = evaluate_rule(PlanRole::Spending, planned, spent, false, income_cents, false);
                rules.push(SummaryRule {
                    category_id: category.id,
                    name: category.name,
                    role: "spending".into(),
                    planned_cents: planned,
                    actual_cents: spent,
                    checked: evaluation.checked,
                    met: evaluation.met,
                    difference_cents: evaluation.difference_cents,
                });
            }
            return Ok(rules);
        }
        Ok(Vec::new())
    }

    fn marked_actual(&self, rule_id: &str, kind: &str, start: &str, end: &str) -> Result<i64, DbError> {
        self.conn
            .query_row(
                "SELECT COALESCE(SUM(t.amount_cents), 0)
                 FROM transactions t
                 JOIN allocation_accounts a ON a.account_id = t.counterparty_account_id
                 WHERE a.allocation_rule_id = ?1 AND t.kind = ?2
                   AND t.posted_on >= ?3 AND t.posted_on < ?4",
                params![rule_id, kind, start, end],
                |row| row.get(0),
            )
            .map_err(DbError::from)
    }

    fn planned_cents(&self, category_id: &str, period: &str) -> Result<i64, DbError> {
        Ok(self
            .conn
            .query_row(
                "SELECT planned_cents FROM budget_lines WHERE category_id = ?1 AND period = ?2",
                params![category_id, period],
                |row| row.get(0),
            )
            .optional()?
            .unwrap_or(0))
    }

    fn carried_in(&self, category: &Category, period: &str) -> Result<i64, DbError> {
        if !category.carry_over {
            return Ok(0);
        }
        let earliest = self.earliest_month()?;
        let Some(earliest) = earliest else {
            return Ok(0);
        };
        if earliest.as_str() >= period {
            return Ok(0);
        }
        let mut carry = 0i64;
        for month in months_inclusive(&earliest, period)? {
            if month == period {
                break;
            }
            let (start, end) = period_bounds(&month)?;
            let assigned = self.planned_cents(&category.id, &month)?;
            let spent = self.rolled_actual(&category.id, "expense", &start, &end)?;
            carry = carry_forward(carry, assigned, spent, true);
        }
        Ok(carry)
    }

    fn earliest_month(&self) -> Result<Option<String>, DbError> {
        let line: Option<String> = self.conn.query_row(
            "SELECT MIN(period) FROM budget_lines",
            [],
            |row| row.get(0),
        )?;
        let posted: Option<String> = self.conn.query_row(
            "SELECT MIN(substr(posted_on, 1, 7)) FROM transactions",
            [],
            |row| row.get(0),
        )?;
        Ok(match (line, posted) {
            (Some(left), Some(right)) => Some(left.min(right)),
            (Some(left), None) => Some(left),
            (None, Some(right)) => Some(right),
            (None, None) => None,
        })
    }

    fn envelope_lines(&self, period: &str) -> Result<Vec<EnvelopeLine>, DbError> {
        let mut lines = Vec::new();
        for category in self.list_categories()? {
            if category.kind != "expense" {
                continue;
            }
            let this_month_cents = self.planned_cents(&category.id, period)?;
            let last_month_cents = self.carried_in(&category, period)?;
            lines.push(EnvelopeLine {
                category_id: category.id,
                name: category.name,
                last_month_cents,
                this_month_cents,
                total_cents: last_month_cents + this_month_cents,
            });
        }
        Ok(lines)
    }

    fn summary_shares(
        &self,
        period: &str,
        settings: &Settings,
        rules: &[SummaryRule],
        envelopes: &[EnvelopeLine],
    ) -> Result<(Vec<DayGroup>, Vec<WeekGroup>), DbError> {
        if !settings.use_week && !settings.use_day {
            return Ok((Vec::new(), Vec::new()));
        }
        let weekday = Weekday::parse(&settings.week_starts_on)?;
        let mut days = Vec::new();
        let mut weeks = Vec::new();
        for rule in rules {
            let planned = if settings.budget_type.as_deref() == Some("envelope") {
                envelopes
                    .iter()
                    .find(|line| line.category_id == rule.category_id)
                    .map(|line| line.total_cents)
                    .unwrap_or(rule.planned_cents)
            } else {
                rule.planned_cents
            };
            let shares = month_shares(period, weekday, planned)?;
            if settings.use_day {
                days.push(DayGroup {
                    category_id: rule.category_id.clone(),
                    name: rule.name.clone(),
                    days: shares
                        .days
                        .into_iter()
                        .map(|day| DayPoint {
                            date: day.date,
                            planned_cents: day.planned_cents,
                        })
                        .collect(),
                });
            }
            if settings.use_week {
                weeks.push(WeekGroup {
                    category_id: rule.category_id.clone(),
                    name: rule.name.clone(),
                    weeks: shares
                        .weeks
                        .into_iter()
                        .map(|week| WeekPoint {
                            start: week.start,
                            end: week.end,
                            planned_cents: week.planned_cents,
                        })
                        .collect(),
                });
            }
        }
        Ok((days, weeks))
    }

    fn assignment_check(
        &self,
        settings: &Settings,
        income_cents: i64,
        period: &str,
    ) -> Result<Option<AssignmentCheck>, DbError> {
        let kind = settings.budget_type.as_deref();
        if kind != Some("zero_based") && kind != Some("envelope") {
            return Ok(None);
        }
        let assigned = self.conn.query_row(
            "SELECT COALESCE(SUM(planned_cents), 0) FROM budget_lines WHERE period = ?1",
            [period],
            |row| row.get(0),
        )?;
        let difference = assigned - income_cents;
        let met = if kind == Some("zero_based") {
            difference == 0
        } else {
            difference <= 0
        };
        Ok(Some(AssignmentCheck {
            assigned_cents: assigned,
            income_cents,
            met,
            difference_cents: difference.abs(),
        }))
    }

    fn enforce_assignment_cap(&self, period: &str, lines: &[(String, i64)]) -> Result<(), DbError> {
        let settings = self.settings()?;
        let Some(budget_type) = settings.budget_type.as_deref() else {
            return Ok(());
        };
        if budget_type != "envelope" && budget_type != "zero_based" {
            return Ok(());
        }
        let (start, end) = period_bounds(period)?;
        let income = self.sum_kind("income", &start, &end)?;
        let mut totals: HashMap<String, i64> = HashMap::new();
        {
            let mut stmt = self.conn.prepare(
                "SELECT category_id, planned_cents FROM budget_lines WHERE period = ?1",
            )?;
            let rows = stmt.query_map([period], |row| Ok((row.get::<_, String>(0)?, row.get::<_, i64>(1)?)))?;
            for row in rows {
                let (category_id, amount) = row?;
                totals.insert(category_id, amount);
            }
        }
        for (category_id, amount) in lines {
            totals.insert(category_id.clone(), *amount);
        }
        let assigned: i64 = totals.values().sum();
        if budget_type == "envelope" && assigned > income {
            return Err(DbError::Message(
                "this month's assignments cannot exceed income already recorded".into(),
            ));
        }
        if budget_type == "zero_based" && assigned != income {
            return Err(DbError::Message(
                "the assigned amounts have to equal this month's income".into(),
            ));
        }
        Ok(())
    }
}

fn parse_budget_type(value: &str) -> Result<String, DbError> {
    match value {
        "fifty_thirty_twenty" | "envelope" | "pay_yourself_first" | "no_budget" | "zero_based" => {
            Ok(value.to_string())
        }
        _ => Err(DbError::Message("unknown budget type".into())),
    }
}

fn map_account(row: &rusqlite::Row<'_>) -> rusqlite::Result<Account> {
    Ok(Account {
        id: row.get(0)?,
        name: row.get(1)?,
        kind: row.get(2)?,
        opening_balance_cents: row.get(3)?,
        external_id: row.get(4)?,
    })
}

fn map_category(row: &rusqlite::Row<'_>) -> rusqlite::Result<Category> {
    Ok(Category {
        id: row.get(0)?,
        name: row.get(1)?,
        kind: row.get(2)?,
        budget_category_id: row.get(3)?,
        hidden: row.get::<_, i64>(4)? == 1,
        carry_over: row.get::<_, i64>(5)? == 1,
    })
}

fn map_transaction(row: &rusqlite::Row<'_>) -> rusqlite::Result<Transaction> {
    Ok(Transaction {
        id: row.get(0)?,
        account_id: row.get(1)?,
        posted_on: row.get(2)?,
        payee: row.get(3)?,
        amount_cents: row.get(4)?,
        kind: row.get(5)?,
        category_id: row.get(6)?,
        counterparty_account_id: row.get(7)?,
        note: row.get(8)?,
        external_id: row.get(9)?,
        splits: Vec::new(),
    })
}

fn require_name(value: &str) -> Result<String, DbError> {
    let trimmed = value.trim();
    if trimmed.is_empty() {
        Err(DbError::Message("a name is required".into()))
    } else {
        Ok(trimmed.to_string())
    }
}

fn push_error(report: &mut ImportReport, message: &str) {
    if report.errors.len() < 20 {
        report.errors.push(message.to_string());
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::{SystemTime, UNIX_EPOCH};

    fn temp_db() -> Db {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let path = std::env::temp_dir().join(format!("budget-test-{nanos}.db"));
        let db = Db::open(&path).unwrap();
        db.migrate().unwrap();
        db
    }

    #[test]
    fn expense_counts_against_the_monthly_plan() {
        let db = temp_db();
        let account = db
            .create_account(NewAccount {
                name: "Checking".into(),
                kind: "checking".into(),
                opening_balance_cents: 0,
                external_id: None,
            })
            .unwrap();
        let groceries = db
            .create_category(NewCategory {
                name: "Groceries".into(),
                kind: "expense".into(),
            })
            .unwrap();
        db.set_budget("2026-12", &[(groceries.id.clone(), 20000)])
            .unwrap();
        db.create_transaction(NewTransaction {
            account_id: account.id,
            posted_on: "2026-12-08".into(),
            payee: "Market".into(),
            amount_cents: 4500,
            kind: "expense".into(),
            category_id: Some(groceries.id.clone()),
            counterparty_account_id: None,
            note: String::new(),
            external_id: None,
            require_category: true,
            splits: Vec::new(),
        })
        .unwrap();
        let lines = db.budget("2026-12").unwrap();
        let line = lines.iter().find(|line| line.category_id == groceries.id).unwrap();
        assert_eq!(line.planned_cents, 20000);
        assert_eq!(line.actual_cents, 4500);
        let balance = db.balances().unwrap()[0].1;
        assert_eq!(balance, -4500);
    }

    #[test]
    fn import_skips_a_duplicate_external_id() {
        let db = temp_db();
        let account = db
            .create_account(NewAccount {
                name: "Checking".into(),
                kind: "checking".into(),
                opening_balance_cents: 0,
                external_id: None,
            })
            .unwrap();
        let row = ImportRow {
            account_id: account.id,
            posted_on: "2026-12-01".into(),
            payee: "Cafe".into(),
            amount_cents: 300,
            kind: TxKind::Expense,
            category_id: None,
            counterparty_account_id: None,
            external_id: "csv:cafe".into(),
        };
        let first = db.apply_import(std::slice::from_ref(&row)).unwrap();
        let second = db.apply_import(&[row]).unwrap();
        assert_eq!(first.added, 1);
        assert_eq!(second.skipped, 1);
        assert_eq!(db.list_transactions(None, None).unwrap().len(), 1);
    }

    #[test]
    fn payee_text_is_stored_as_a_payee_and_the_summary_uses_month_income() {
        let db = temp_db();
        let account = db
            .create_account(NewAccount {
                name: "Checking".into(),
                kind: "checking".into(),
                opening_balance_cents: 10_000,
                external_id: None,
            })
            .unwrap();
        db.update_settings(&SettingsUpdate {
            budget_type: Some("fifty_thirty_twenty".into()),
            use_day: Some(true),
            ..SettingsUpdate::default()
        })
        .unwrap();
        db.create_transaction(NewTransaction {
            account_id: account.id,
            posted_on: "2026-04-02".into(),
            payee: "Paycheck".into(),
            amount_cents: 100_000,
            kind: "income".into(),
            category_id: None,
            counterparty_account_id: None,
            note: String::new(),
            external_id: None,
            require_category: false,
            splits: Vec::new(),
        })
        .unwrap();
        let payees = db.list_payees().unwrap();
        assert_eq!(payees.len(), 1);
        assert_eq!(payees[0].name, "Paycheck");
        let summary = db.summary("2026-04").unwrap();
        assert_eq!(summary.income_cents, 100_000);
        assert_eq!(summary.uncategorized.len(), 1);
        let needs = summary.rules.iter().find(|rule| rule.name == "Needs").unwrap();
        assert_eq!(needs.planned_cents, 50_000);
        assert!(!summary.days.is_empty());
        assert_eq!(
            summary.days[0].days.iter().map(|day| day.planned_cents).sum::<i64>(),
            summary.days[0].days.first().map(|_| needs.planned_cents).unwrap_or(0)
        );
        let savings = summary.rules.iter().find(|rule| rule.name == "Savings").unwrap();
        assert!(!savings.checked);
    }
}
