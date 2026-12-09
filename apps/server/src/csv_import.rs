use db::{Db, ImportReport, ImportRow};
use budget_core::{parse_decimal_to_cents, parse_iso_date, TxKind};

pub fn import_csv(database: &Db, text: &str) -> Result<ImportReport, db::DbError> {
    let mut reader = csv::ReaderBuilder::new()
        .trim(csv::Trim::All)
        .flexible(true)
        .from_reader(text.as_bytes());
    let headers = reader
        .headers()
        .map_err(|err| db::DbError::Message(err.to_string()))?
        .iter()
        .map(|value| value.to_ascii_lowercase())
        .collect::<Vec<_>>();
    let index = |name: &str| headers.iter().position(|header| header == name);

    let date_at = index("date").ok_or_else(|| db::DbError::Message("csv needs a date column".into()))?;
    let payee_at = index("payee").ok_or_else(|| db::DbError::Message("csv needs a payee column".into()))?;
    let amount_at = index("amount").ok_or_else(|| db::DbError::Message("csv needs an amount column".into()))?;
    let account_at = index("account").ok_or_else(|| db::DbError::Message("csv needs an account column".into()))?;
    let kind_at = index("kind");
    let category_at = index("category");

    let mut rows = Vec::new();
    let mut report = ImportReport::default();
    for (line, record) in reader.records().enumerate() {
        let record = match record {
            Ok(record) => record,
            Err(err) => {
                report.skipped += 1;
                push(&mut report, &err.to_string());
                continue;
            }
        };
        let line_no = line + 2;
        let Some(date) = record.get(date_at) else {
            report.skipped += 1;
            push(&mut report, &format!("line {line_no} is missing a date"));
            continue;
        };
        let Some(payee) = record.get(payee_at) else {
            report.skipped += 1;
            continue;
        };
        let Some(amount_text) = record.get(amount_at) else {
            report.skipped += 1;
            continue;
        };
        let Some(account_name) = record.get(account_at) else {
            report.skipped += 1;
            continue;
        };
        if let Err(err) = parse_iso_date(date) {
            report.skipped += 1;
            push(&mut report, &format!("line {line_no}: {err}"));
            continue;
        }
        let cents = match parse_decimal_to_cents(amount_text) {
            Ok(cents) => cents,
            Err(err) => {
                report.skipped += 1;
                push(&mut report, &format!("line {line_no}: {err}"));
                continue;
            }
        };
        if cents == 0 {
            report.skipped += 1;
            push(&mut report, &format!("line {line_no} has a zero amount"));
            continue;
        }
        let kind_text = kind_at.and_then(|index| record.get(index)).unwrap_or("").trim();
        let kind = if kind_text.is_empty() {
            if cents < 0 {
                TxKind::Expense
            } else {
                TxKind::Income
            }
        } else {
            match TxKind::parse(kind_text) {
                Ok(kind) => kind,
                Err(err) => {
                    report.skipped += 1;
                    push(&mut report, &format!("line {line_no}: {err}"));
                    continue;
                }
            }
        };
        let account = match database.account_by_name(account_name) {
            Ok(Some(account)) => account,
            Ok(None) => {
                report.skipped += 1;
                push(&mut report, &format!("line {line_no}: unknown account {account_name}"));
                continue;
            }
            Err(err) => {
                report.skipped += 1;
                push(&mut report, &err.to_string());
                continue;
            }
        };
        let category_name = category_at.and_then(|index| record.get(index)).unwrap_or("").trim();
        let category_id = if category_name.is_empty() {
            None
        } else {
            match database.category_by_name(category_name) {
                Ok(Some(category)) => Some(category.id),
                Ok(None) => {
                    report.skipped += 1;
                    push(&mut report, &format!("line {line_no}: unknown category {category_name}"));
                    continue;
                }
                Err(err) => {
                    report.skipped += 1;
                    push(&mut report, &err.to_string());
                    continue;
                }
            }
        };
        rows.push(ImportRow {
            account_id: account.id,
            posted_on: date.to_string(),
            payee: payee.to_string(),
            amount_cents: cents.abs(),
            kind,
            category_id,
            counterparty_account_id: None,
            external_id: format!("csv:{date}|{payee}|{amount_text}|{account_name}"),
        });
    }
    let applied = database.apply_import(&rows)?;
    report.added += applied.added;
    report.skipped += applied.skipped;
    for error in applied.errors {
        push(&mut report, &error);
    }
    Ok(report)
}

fn push(report: &mut ImportReport, message: &str) {
    if report.errors.len() < 20 {
        report.errors.push(message.to_string());
    }
}
