use budget_core::{
    account_balance, parse_currency, parse_iso_date, parse_period, period_bounds, validate_transaction,
    AccountKind, Cadence, CategoryKind, CoreError, TxDraft, TxEffect, TxKind,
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
}

#[derive(Clone, Debug)]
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
        Ok(())
    }

    pub fn settings(&self) -> Result<Settings, DbError> {
        let currency = self
            .conn
            .query_row("SELECT currency FROM settings WHERE id = 1", [], |row| {
                row.get(0)
            })?;
        Ok(Settings { currency })
    }

    pub fn update_settings(&self, currency: &str) -> Result<Settings, DbError> {
        let currency = parse_currency(currency)?;
        self.conn
            .execute("UPDATE settings SET currency = ?1 WHERE id = 1", [&currency])?;
        Ok(Settings { currency })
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
            "SELECT id, name, kind FROM categories ORDER BY kind, name COLLATE NOCASE",
        )?;
        let rows = stmt.query_map([], map_category)?;
        rows.collect::<Result<Vec<_>, _>>().map_err(DbError::from)
    }

    pub fn create_category(&self, new: NewCategory) -> Result<Category, DbError> {
        let name = require_name(&new.name)?;
        let kind = CategoryKind::parse(&new.kind)?;
        let category = Category {
            id: id(),
            name,
            kind: kind.as_str().to_string(),
        };
        self.conn.execute(
            "INSERT INTO categories (id, name, kind, created_at) VALUES (?1, ?2, ?3, ?4)",
            params![category.id, category.name, category.kind, now_stamp()],
        )?;
        Ok(category)
    }

    pub fn update_category(&self, category_id: &str, name: &str) -> Result<Category, DbError> {
        let name = require_name(name)?;
        let changed = self.conn.execute(
            "UPDATE categories SET name = ?1 WHERE id = ?2",
            params![name, category_id],
        )?;
        if changed == 0 {
            return Err(DbError::Message("category not found".into()));
        }
        self.category(category_id)
    }

    pub fn category(&self, category_id: &str) -> Result<Category, DbError> {
        self.conn
            .query_row(
                "SELECT id, name, kind FROM categories WHERE id = ?1",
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
                "SELECT id, name, kind FROM categories WHERE name = ?1 COLLATE NOCASE",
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
            let actual: i64 = self
                .conn
                .query_row(
                    "SELECT COALESCE(SUM(amount_cents), 0) FROM transactions
                     WHERE category_id = ?1 AND kind = ?2 AND posted_on >= ?3 AND posted_on < ?4",
                    params![category.id, category.kind, start, end],
                    |row| row.get(0),
                )?;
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
            "SELECT id, account_id, posted_on, payee, amount_cents, kind, category_id,
                    counterparty_account_id, note, external_id
             FROM transactions
             WHERE (?1 IS NULL OR account_id = ?1 OR counterparty_account_id = ?1)
               AND (?2 IS NULL OR (posted_on >= ?2 AND posted_on < ?3))
             ORDER BY posted_on DESC, created_at DESC",
        )?;
        let rows = stmt.query_map(params![account_id, start, end], map_transaction)?;
        rows.collect::<Result<Vec<_>, _>>().map_err(DbError::from)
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
        let transaction = Transaction {
            id: existing_id.unwrap_or_else(id),
            account_id: source.id,
            posted_on: new.posted_on.clone(),
            payee,
            amount_cents: new.amount_cents,
            kind: kind.as_str().to_string(),
            category_id: category.map(|item| item.id),
            counterparty_account_id: dest.map(|item| item.id),
            note: new.note.clone(),
            external_id: new.external_id.clone(),
        };
        self.conn.execute(
            "INSERT INTO transactions (
                id, account_id, posted_on, payee, amount_cents, kind, category_id,
                counterparty_account_id, note, external_id, created_at
             ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11)",
            params![
                transaction.id,
                transaction.account_id,
                transaction.posted_on,
                transaction.payee,
                transaction.amount_cents,
                transaction.kind,
                transaction.category_id,
                transaction.counterparty_account_id,
                transaction.note,
                transaction.external_id,
                now_stamp()
            ],
        )?;
        Ok(transaction)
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
        let require_category = !matches!(kind, TxKind::Transfer | TxKind::DebtPayment);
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
        let stored_category = if require_category { category_id } else { None };
        self.conn.execute(
            "UPDATE transactions
             SET payee = ?1, posted_on = ?2, note = ?3, category_id = ?4
             WHERE id = ?5",
            params![payee, posted_on, note, stored_category, transaction_id],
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
        self.conn
            .query_row(
                "SELECT id, account_id, posted_on, payee, amount_cents, kind, category_id,
                        counterparty_account_id, note, external_id
                 FROM transactions WHERE id = ?1",
                [transaction_id],
                map_transaction,
            )
            .optional()?
            .ok_or_else(|| DbError::Message("transaction not found".into()))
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
            "SELECT id, payee, account_id, category_id, amount_cents, kind, cadence, day_of_month, next_on, active
             FROM recurring_rules ORDER BY payee COLLATE NOCASE",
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
        let recurring = Recurring {
            id: id(),
            payee,
            account_id: new.account_id,
            category_id: new.category_id,
            amount_cents: new.amount_cents,
            kind: kind.as_str().to_string(),
            cadence: cadence.as_str().to_string(),
            day_of_month: new.day_of_month,
            next_on: new.next_on,
            active: true,
        };
        self.conn.execute(
            "INSERT INTO recurring_rules (
                id, payee, account_id, category_id, amount_cents, kind, cadence, day_of_month, next_on, active
             ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, 1)",
            params![
                recurring.id,
                recurring.payee,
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
            "SELECT lower(payee) AS payee,
                    COUNT(DISTINCT substr(posted_on, 1, 7)) AS months,
                    SUM(amount_cents) AS total_cents
             FROM transactions
             WHERE kind = 'expense'
             GROUP BY lower(payee)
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
}
