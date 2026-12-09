use budget_core::{parse_decimal_to_cents, unix_to_date, AccountKind, TxKind};
use db::{Db, ImportReport, ImportRow, NewAccount};
use serde::Deserialize;

#[derive(Deserialize)]
struct SimplefinSecret {
    access_url: String,
}

#[derive(Deserialize)]
struct SimplefinResponse {
    #[serde(default)]
    accounts: Vec<SimplefinAccount>,
}

#[derive(Deserialize)]
struct SimplefinAccount {
    id: String,
    name: String,
    #[serde(default)]
    transactions: Vec<SimplefinTransaction>,
}

#[derive(Deserialize)]
struct SimplefinTransaction {
    id: String,
    posted: i64,
    amount: String,
    #[serde(default)]
    description: String,
}

#[derive(Deserialize)]
struct GocardlessSecret {
    secret_id: String,
    secret_key: String,
    requisition_id: String,
}

#[derive(Deserialize)]
struct TokenResponse {
    access: String,
}

#[derive(Deserialize)]
struct RequisitionResponse {
    #[serde(default)]
    accounts: Vec<String>,
}

#[derive(Deserialize)]
struct AccountDetailsResponse {
    #[serde(default)]
    account: AccountDetails,
}

#[derive(Deserialize, Default)]
struct AccountDetails {
    #[serde(default, rename = "cashAccountType")]
    cash_account_type: Option<String>,
    #[serde(default)]
    name: Option<String>,
    #[serde(default)]
    iban: Option<String>,
}

#[derive(Deserialize)]
struct TransactionsResponse {
    transactions: BookedTransactions,
}

#[derive(Deserialize)]
struct BookedTransactions {
    #[serde(default)]
    booked: Vec<GocardlessTransaction>,
}

#[derive(Deserialize)]
struct GocardlessTransaction {
    #[serde(default, rename = "transactionId")]
    transaction_id: Option<String>,
    #[serde(default, rename = "internalTransactionId")]
    internal_transaction_id: Option<String>,
    #[serde(default, rename = "bookingDate")]
    booking_date: Option<String>,
    #[serde(rename = "transactionAmount")]
    transaction_amount: MoneyAmount,
    #[serde(default, rename = "remittanceInformationUnstructured")]
    remittance: Option<String>,
    #[serde(default, rename = "creditorName")]
    creditor_name: Option<String>,
    #[serde(default, rename = "debtorName")]
    debtor_name: Option<String>,
}

#[derive(Deserialize)]
struct MoneyAmount {
    amount: String,
}

pub(crate) struct RemoteAccount {
    external_id: String,
    name: String,
    kind: AccountKind,
    transactions: Vec<RemoteTransaction>,
}

struct RemoteTransaction {
    external_id: String,
    posted_on: String,
    payee: String,
    amount_cents: i64,
    kind: TxKind,
}

pub async fn fetch_remote(
    client: &reqwest::Client,
    provider: &str,
    secret: &str,
) -> Result<Vec<RemoteAccount>, db::DbError> {
    match provider {
        "simplefin" => simplefin_accounts(client, secret).await,
        "gocardless" => gocardless_accounts(client, secret).await,
        other => Err(db::DbError::Message(format!("unknown provider {other}"))),
    }
}

pub fn import_remote(database: &Db, accounts: Vec<RemoteAccount>) -> Result<ImportReport, db::DbError> {
    let mut rows = Vec::new();
    for account in accounts {
        let local = ensure_account(database, &account.external_id, &account.name, account.kind)?;
        for transaction in account.transactions {
            rows.push(ImportRow {
                account_id: local.id.clone(),
                posted_on: transaction.posted_on,
                payee: transaction.payee,
                amount_cents: transaction.amount_cents,
                kind: transaction.kind,
                category_id: None,
                counterparty_account_id: None,
                external_id: transaction.external_id,
            });
        }
    }
    database.apply_import(&rows)
}

async fn simplefin_accounts(
    client: &reqwest::Client,
    secret: &str,
) -> Result<Vec<RemoteAccount>, db::DbError> {
    let parsed: SimplefinSecret = serde_json::from_str(secret)
        .map_err(|_| db::DbError::Message("SimpleFIN connection is missing an access URL".into()))?;
    let url = reqwest::Url::parse(parsed.access_url.trim())
        .map_err(|_| db::DbError::Message("SimpleFIN access URL is invalid".into()))?;
    let username = url.username().to_string();
    let password = url.password().unwrap_or("").to_string();
    let mut clean = url.clone();
    let _ = clean.set_username("");
    let _ = clean.set_password(None);
    let base = clean.as_str().trim_end_matches('/').to_string();
    let accounts_url = if base.ends_with("/accounts") {
        base
    } else {
        format!("{base}/accounts")
    };
    let start = time::OffsetDateTime::now_utc().unix_timestamp() - 365 * 24 * 60 * 60;
    let response = client
        .get(format!("{accounts_url}?start-date={start}"))
        .basic_auth(username, Some(password))
        .send()
        .await
        .map_err(|err| db::DbError::Message(format!("SimpleFIN request failed: {err}")))?;
    if !response.status().is_success() {
        return Err(db::DbError::Message(format!(
            "SimpleFIN returned {}",
            response.status()
        )));
    }
    let body: SimplefinResponse = response
        .json()
        .await
        .map_err(|err| db::DbError::Message(format!("SimpleFIN response was not readable: {err}")))?;
    let mut accounts = Vec::new();
    for account in body.accounts {
        let mut transactions = Vec::new();
        for transaction in account.transactions {
            let cents = parse_decimal_to_cents(&transaction.amount).map_err(db::DbError::from)?;
            if cents == 0 {
                continue;
            }
            let posted_on = unix_to_date(transaction.posted).map_err(db::DbError::from)?;
            transactions.push(RemoteTransaction {
                external_id: format!("simplefin:{}", transaction.id),
                posted_on,
                payee: if transaction.description.trim().is_empty() {
                    "SimpleFIN".into()
                } else {
                    transaction.description
                },
                amount_cents: cents.abs(),
                kind: if cents < 0 { TxKind::Expense } else { TxKind::Income },
            });
        }
        let kind = kind_from_name(&account.name);
        accounts.push(RemoteAccount {
            external_id: format!("simplefin:{}", account.id),
            name: account.name,
            kind,
            transactions,
        });
    }
    Ok(accounts)
}

async fn gocardless_accounts(
    client: &reqwest::Client,
    secret: &str,
) -> Result<Vec<RemoteAccount>, db::DbError> {
    let parsed: GocardlessSecret = serde_json::from_str(secret).map_err(|_| {
        db::DbError::Message("GoCardless connection needs secret_id, secret_key, and requisition_id".into())
    })?;
    let token_response = client
        .post("https://bankaccountdata.gocardless.com/api/v2/token/new/")
        .json(&serde_json::json!({
            "secret_id": parsed.secret_id,
            "secret_key": parsed.secret_key
        }))
        .send()
        .await
        .map_err(|err| db::DbError::Message(format!("GoCardless token request failed: {err}")))?;
    if !token_response.status().is_success() {
        return Err(db::DbError::Message(format!(
            "GoCardless token request returned {}",
            token_response.status()
        )));
    }
    let token: TokenResponse = token_response
        .json()
        .await
        .map_err(|err| db::DbError::Message(format!("GoCardless token was not readable: {err}")))?;
    let requisition: RequisitionResponse = client
        .get(format!(
            "https://bankaccountdata.gocardless.com/api/v2/requisitions/{}/",
            parsed.requisition_id
        ))
        .bearer_auth(&token.access)
        .send()
        .await
        .map_err(|err| db::DbError::Message(format!("GoCardless requisition failed: {err}")))?
        .error_for_status()
        .map_err(|err| db::DbError::Message(format!("GoCardless requisition returned {err}")))?
        .json()
        .await
        .map_err(|err| db::DbError::Message(format!("GoCardless requisition was not readable: {err}")))?;

    let mut accounts = Vec::new();
    for account_id in requisition.accounts {
        let details = client
            .get(format!(
                "https://bankaccountdata.gocardless.com/api/v2/accounts/{account_id}/details/"
            ))
            .bearer_auth(&token.access)
            .send()
            .await
            .ok()
            .and_then(|response| if response.status().is_success() { Some(response) } else { None });
        let details: AccountDetailsResponse = match details {
            Some(response) => response.json().await.unwrap_or_default(),
            None => AccountDetailsResponse::default(),
        };
        let name = details
            .account
            .name
            .or(details.account.iban)
            .unwrap_or_else(|| format!("GoCardless {account_id}"));
        let kind = match details.account.cash_account_type.as_deref() {
            Some(value) if value.eq_ignore_ascii_case("CARD") || value.eq_ignore_ascii_case("CREDIT") => {
                AccountKind::Credit
            }
            Some(value) if value.eq_ignore_ascii_case("LOAN") => AccountKind::Loan,
            _ => kind_from_name(&name),
        };
        let tx_response = client
            .get(format!(
                "https://bankaccountdata.gocardless.com/api/v2/accounts/{account_id}/transactions/"
            ))
            .bearer_auth(&token.access)
            .send()
            .await
            .map_err(|err| db::DbError::Message(format!("GoCardless transactions failed: {err}")))?;
        if !tx_response.status().is_success() {
            return Err(db::DbError::Message(format!(
                "GoCardless transactions returned {}",
                tx_response.status()
            )));
        }
        let body: TransactionsResponse = tx_response.json().await.map_err(|err| {
            db::DbError::Message(format!("GoCardless transactions were not readable: {err}"))
        })?;
        let mut transactions = Vec::new();
        for (index, transaction) in body.transactions.booked.into_iter().enumerate() {
            let Some(posted_on) = transaction.booking_date else {
                continue;
            };
            let cents = parse_decimal_to_cents(&transaction.transaction_amount.amount)
                .map_err(db::DbError::from)?;
            if cents == 0 {
                continue;
            }
            let payee = transaction
                .remittance
                .or(transaction.creditor_name)
                .or(transaction.debtor_name)
                .unwrap_or_else(|| "GoCardless".into());
            let external = transaction
                .transaction_id
                .or(transaction.internal_transaction_id)
                .unwrap_or_else(|| format!("{posted_on}:{cents}:{index}"));
            transactions.push(RemoteTransaction {
                external_id: format!("gocardless:{external}"),
                posted_on,
                payee,
                amount_cents: cents.abs(),
                kind: if cents < 0 { TxKind::Expense } else { TxKind::Income },
            });
        }
        accounts.push(RemoteAccount {
            external_id: format!("gocardless:{account_id}"),
            name,
            kind,
            transactions,
        });
    }
    Ok(accounts)
}

fn ensure_account(
    database: &Db,
    external_id: &str,
    name: &str,
    kind: AccountKind,
) -> Result<db::Account, db::DbError> {
    if let Some(account) = database.account_by_external(external_id)? {
        return Ok(account);
    }
    database.create_account(NewAccount {
        name: name.to_string(),
        kind: kind.as_str().to_string(),
        opening_balance_cents: 0,
        external_id: Some(external_id.to_string()),
    })
}

fn kind_from_name(name: &str) -> AccountKind {
    let lower = name.to_ascii_lowercase();
    if lower.contains("loan") || lower.contains("mortgage") {
        AccountKind::Loan
    } else if lower.contains("credit") || lower.contains("card") {
        AccountKind::Credit
    } else if lower.contains("saving") {
        AccountKind::Savings
    } else if lower.contains("cash") {
        AccountKind::Cash
    } else {
        AccountKind::Checking
    }
}

impl Default for AccountDetailsResponse {
    fn default() -> Self {
        Self {
            account: AccountDetails::default(),
        }
    }
}
