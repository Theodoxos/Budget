# Data requirements

This file says what the budget file records. [requirements.md](requirements.md) still defines the current monthly plan. [database-outline.md](database-outline.md) turns this list into tables. This file does not change the database.

Two groups:

- **Common.** Every budgeting method needs this to know what money did and what was set aside for a category in a period.
- **Hold.** The field, or the meaning of a field, changes with the method. Review it after the methods are chosen. It is not a requirement yet.

Chat messages are not financial data. Connection secrets stay on the server so a sync can log in; they are not ledger fields. A connection is Plaid or GoCardless. SimpleFIN is not a provider. `created_at` is bookkeeping and is left out.

## Settings

One row for the file. These are file settings, not a master budget. There is no overarching amount per category.

- **`currency`.** Amounts need a unit. One ISO currency code for the whole file. The default is `USD`. Every method uses it.
- **`week_starts_on`.** The weekday a week starts on: `mon`, `tue`, `wed`, `thu`, `fri`, `sat`, or `sun`. The default is `mon`. A week plan uses this boundary.
- **`use_week` and `use_day`.** Each is off until the user turns it on. These break the monthly budget into weeks, days, or both. The monthly plan does not have a switch. It is always available.
- **`financial_goal`, optional.** The user's overall financial goal, as a short statement. Empty means no goal is set. It is not a money amount and not a budget line.
- **`budget_type`.** The one budget type the user selected. One of `fifty_thirty_twenty`, `envelope`, `pay_yourself_first`, `no_budget`, or `zero_based`. Empty until the first session, when the user chooses a type.
- **`last_backup_on`, optional.** The calendar date of the last backup, `YYYY-MM-DD`. The server writes one copy of the budget database on the first login of a day. Another login that day does not write again. A day with no login does not write one.
- **Allocation rules.** The rules the user saved for that type. These are not recurring payment reminders.
  - For `fifty_thirty_twenty`, each rule is a category, a percentage in hundredths of a percent (`percent_bps`, so 50% is `5000`), and a role of `spending` or `savings`. The percentages sum to `10000`.
  - For `pay_yourself_first`, each rule is a category, a role of `savings` or `debt_paydown`, and either a `percent_bps` or a fixed `amount_cents`.
  - For `envelope` and `zero_based`, the saved dollar plan is the monthly line. Envelope categories also store whether leftover carries into the next month. The carried-in amount is calculated from the previous month: leftover above zero when carry-over is on, otherwise zero. The month shows Last month, This month, and Total. Those three amounts are not extra stored rows. Weekly and daily amounts are calculated from the envelope total and are not saved.
  - For `no_budget`, there are no allocation rules.
  - A `savings` rule records the savings accounts the user marked. A transfer into one of those accounts counts toward that rule. A `debt_paydown` rule records the credit or loan accounts the user marked. A debt payment to one of those accounts counts toward that rule. An account is marked on one rule only. With no marked account, the rule is not checked.

Checks: three uppercase letters for the currency. One row. `week_starts_on` is one of the seven weekday codes. The goal, when set, is non-empty after trimming.

## Account

An account is cash held or debt owed. The balance is the opening balance plus every transaction that touches the account.

- **`name`.** The screen and CSV import find the account by it.
- **`kind`.** One of `checking`, `savings`, `cash`, `credit`, or `loan`. Asset kinds mean money on hand. Debt kinds mean amount still owed. Transfer and debt-payment rules use this. Every method needs the difference between cash and debt.
- **`opening_balance_cents`.** The balance on the day tracking starts, before any transaction. For a debt account it is the amount owed. The file does not also store an opening-balance transaction.
- **`external_id`.** Bank sync uses it so the same remote account is not created again. Unique when set.
- **`closed`.** A finished account disappears from normal entry while its transactions stay. Deleting it would destroy history.
- **`connection_id`, optional.** `external_id` prevents a duplicate account. This says which login it came from when two connections exist.
- **`bank_balance_cents` and `last_synced_at`, optional.** Reconciliation needs the balance the bank reported. Other bank display fields wait until a screen needs them.

The file does not record account groups. They only sort the list.

Net worth is not a stored field. It is total assets minus total liabilities. Assets are checking, savings, and cash. Liabilities are credit and loan balances, the amounts still owed. A closed account still counts. Monthly income totals are not stored either. A month's income is the sum of income transactions whose date falls in that month. For any selected period, money in, money out, and their difference are calculated the same way and are not stored. Money in is income. Money out is expenses. Whether a budget rule was met is calculated when the period is shown. It is not stored.

**Hold `offbudget`.** Whether an account is outside the plan depends on the method.

Checks: the name is non-empty, and the kind is one of the five values. A debt account's opening balance is zero or positive. An asset account may be negative, which means it started overdrawn. An account with transactions is closed, not deleted.

## Category

- **`name` and `kind` (`income` or `expense`).** A transaction counts toward the month only when its category kind matches. Every method that compares a category with spending needs this.
- **`budget_category_id`, optional.** The budget category this spending category counts toward. Groceries can point at Needs. Empty means this category is itself a budget category, or it is not part of the plan yet.
- **`hidden`.** An old category leaves the entry list without losing its transactions or period lines.

This is one column on the category. It is not a separate group table, and the category does not store a second income flag. Kind on the category already says income or expense. A category cannot point at itself. The category it points at cannot itself point at a budget category, so the link is only one step.

**Hold** category goals, template text, template settings, and cleanup groups. Those are envelope goals and month-end sweeps.

Checks: the name is non-empty and unique ignoring case, because CSV import matches the name. A category with transactions or period lines is hidden, not deleted.

## Budget month line

One integer for one category in one month. The columns are `category_id`, `period` (`YYYY-MM`), and `planned_cents`. A missing row means no stored figure.

`planned_cents` is the saved monthly amount. Envelope and zero-based budgets store their dollar assignments here. A 50/30/20 plan and a pay-yourself-first percentage are stored on the allocation rule. Their monthly dollar amount is the percentage times that month's income. Adding, editing, or removing income recalculates that monthly amount. The same monthly figure is then split into weeks and days.

A weekly amount and a daily amount are not rows. Each day receives an equal whole-cent share of its month's `planned_cents`. The last day of the month receives the cents left over so the days add up to the month. A week's amount is the sum of the daily shares for the dates in that week that fall inside the month. A week with three of the month's days is three daily shares. A date in another month is not given this month's plan. Changing the monthly amount recalculates those shares. Envelope carry-over is `carry_over` on the category and applies to the next month only. For an envelope category, Last month is the previous month's leftover when that leftover is above zero and carry-over is on. This month is `planned_cents`. Total is Last month plus This month. The daily shares for an envelope use the total. A leftover of zero or less carries nothing.

The comparison for each type is defined in [requirements.md](requirements.md). A missed rule that has a planned amount shows the planned amount, the actual amount, and the difference.

Checks: `period` is `YYYY-MM`. The amount is an integer in minor units. There is one row per category per month.

## Transaction

One movement, stored once. The amount is always positive. `kind` says what happened. The signed effect on each balance is computed, not stored.

- **`account_id`, `posted_on`, `amount_cents`, and `kind`.** Balance and the month's actuals come from these. Kinds are `income`, `expense`, `transfer`, and `debt_payment`.
- **One row for a transfer or debt payment, with `counterparty_account_id`.** A second linked row would record the same movement twice.
- **`category_id`, optional.** A named category's actual is the sum of rows in that category whose date falls in the month. An income or expense from import or manual entry may omit the category. That row is marked uncategorized. The amount still counts in the account balance and in money in or money out. There is no separate uncategorized column. A transfer, a debt payment, and a split parent are not this mark.
- **`note`, optional free text.** Tags are not stored as hashtags in the note, and notes are not a separate table.
- **`external_id`.** Re-import and bank sync skip a row that already has this id. A hand-entered purchase has no `external_id`, so a later Plaid download of that same purchase is a second row. The user decides whether to delete one. Plaid sync also skips any transaction dated before the connection's start month.
- **`payee_id`.** The payee is a record, not a fresh string on every row. The same merchant can be renamed and detected as recurring.
- **`imported_payee`, optional.** The original bank or file text, kept after the payee is renamed or merged.
- **Splits.** One bank charge can belong to more than one category. The transaction holds the account, date, payee, and total. Each split holds a category and a positive amount. The transaction has no category of its own when it has splits. Splits are not separate account movements.
- **`cleared` and `reconciled`.** `cleared` means the row was seen on the statement. `reconciled` means it was locked because the cleared total matched the bank.
- **`schedule_id`, optional.** Set when the row came from or was matched to a recurring rule, so the reminder is not still open.

The file does not store a signed amount beside `kind`. Kind plus a positive amount already determines the balance effect. It does not store the raw provider payload or a split error. A split that does not add up is rejected. It does not store tags yet. A label list is not needed to compute a balance or a category actual.

Checks:

- The amount is greater than zero.
- The date is `YYYY-MM-DD`.
- An expense uses an expense category when a category is required, and never an income category. It is one account.
- Income uses an income category when a category is required, and never an expense category.
- A transfer needs a destination, both accounts are assets, and it has no category.
- A debt payment moves from an asset account to a credit or loan account and has no category.
- Import or manual entry may omit the category on income or an expense. A category that is present still has to match the kind. The row is marked uncategorized until a category is set, and the amount still counts in the balance and in money in or money out.
- `external_id` is unique when set.
- On an asset account, income raises the balance and an expense lowers it. On a debt account, an expense raises the amount owed and income (a refund) lowers it. A debt payment lowers both cash and the amount owed.
- The counterparty is a different account.
- Split amounts are positive and sum to the transaction amount.
- `reconciled` is allowed only when `cleared` is set. A reconciled row's account, amount, date, and kind do not change until it is unlocked.
- `imported_payee` is the bank text and is not required to match the payee name.

## Payee

One record per merchant so rename, merge, and recurring detection have a single id.

- **`name`.** Unique ignoring case.

The file does not record a transfer payee. A transfer is already the counterparty on the transaction. It does not record a favorite flag.

**Hold** automatic learning of a category from a payee. That behavior waits with the rest of the rule design.

Checks: the name is non-empty. Merging two payees repoints their transactions and keeps one name.

## Import match

Imported rows need a way to pick a payee and a category. The file stores a small match, not a general rule engine.

- **`match_text`.** The imported payee contains this text.
- **`payee_id`.** The payee to use.
- **`category_id`, optional.**

The file does not copy rule stages, split formulas, or an action that deletes a transaction.

Checks: the text is non-empty. The category, when set, exists. More than one match can apply. The longest text wins, so a specific merchant beats a short one.

## Recurring rule

A reminder. It does not post a transaction.

- **`account_id`, `amount_cents`, `kind`, `cadence` (`weekly` or `monthly`), `next_on`, and `active`.** These say what is expected next and whether the reminder is still on.
- **`payee_id`.** The same payee record as a transaction.
- **`category_id`, optional.** The same kind rules as a transaction.
- **`day_of_month`, only for monthly.** It says which day the next due date lands on. `next_on` is the next due date itself. Advancing a monthly reminder uses the day, and the date is what the screen shows. Weekly leaves `day_of_month` empty.
- **`counterparty_account_id`, when the kind needs another account.** A transfer or debt-payment reminder follows the same account rules as a transaction of that kind.

The link from a posted transaction back to the reminder is `schedule_id` on the transaction. The reminder does not store a posted flag. It does not auto-post, shift for weekends, or keep a second rule row that repeats the payee, account, and amount.

A richer repeat (every two weeks, yearly, an end date) is not required yet. That wait is not method-specific.

Checks: the amount is greater than zero, the cadence is weekly or monthly, and `next_on` is a date. Monthly `day_of_month` is 1 through 31. Weekly has no day. The category kind matches `kind` when a category is set.

## Held outside these five types

These five types do not need the following. Leave them out unless a later type requires them:

- Category goal templates and cleanup groups.
- An off-budget flag on an account.
- A second budget table. Envelope carry-over uses a flag on the category. It does not need another copy of the period lines.
