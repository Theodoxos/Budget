# Database outline

This outline is the proposed structure for the records in [data-requirements.md](data-requirements.md). It does not change the SQLite file. The current monthly plan stays in [requirements.md](requirements.md).

Identifiers are `TEXT` values created by the server, except `settings`, which has one integer row. Money is `INTEGER` minor units. Dates are `TEXT` (`YYYY-MM-DD`). Flags are `INTEGER` `0` or `1`. SQLite has no separate boolean or date type.

`chat_messages` is not part of this outline. Connection secrets are in `connections` only so a sync can log in.

```mermaid
flowchart LR
  settings[settings]
  connections[connections]
  accounts[accounts]
  payees[payees]
  categories[categories]
  allocations[allocation_rules]
  allocationAccounts[allocation_accounts]
  budgetLines[budget_lines]
  transactions[transactions]
  splits[transaction_splits]
  rules[recurring_rules]
  matches[import_matches]
  connections --> accounts
  categories --> allocations
  allocations --> allocationAccounts
  accounts --> allocationAccounts
  categories --> budgetLines
  accounts --> transactions
  payees --> transactions
  categories --> transactions
  rules --> transactions
  transactions --> splits
  categories --> splits
  payees --> rules
  accounts --> rules
  categories --> rules
  payees --> matches
  categories --> matches
```

## Tables

**settings.** File settings. One row: currency, the weekday a week starts on, whether a weekly or daily breakdown is on, the optional financial goal, and the selected budget type. This is not a master budget.

**connections.** A bank login. Not a ledger record. An account may point at one.

**accounts.** Cash held or debt owed, plus the opening balance and the optional balance last reported by the bank.

**payees.** One merchant name, shared by transactions, reminders, and import matches.

**categories.** An income or expense name that transactions and budget lines point at. A spending category can point at one budget category, such as Groceries pointing at Needs. An envelope category can carry its leftover into the next period.

**allocation_rules.** The saved rules for the selected budget type. The category on a rule is the budget category, such as Needs, not a spending category that points at it. The no-budget type has none. These are not recurring payment reminders.

**allocation_accounts.** The savings or debt accounts that count toward a savings or debt-paydown rule.

**budget_lines.** The saved monthly amount for one category. Weekly and daily amounts are calculated from it and are not stored. Envelope and zero-based budgets save their monthly assignments here. An envelope's Last month, This month, and Total are calculated. Last month is not its own column.

**transactions.** One movement of money, stored once. A transfer or debt payment names the other account on this same row. Splits are not extra movements.

**transaction_splits.** The category pieces of one income or expense. Absent when the transaction has a single category, or no category yet.

**recurring_rules.** A reminder. It does not insert a transaction.

**import_matches.** Imported payee text, the payee to use, and an optional category. The longest matching text wins.

## Columns

Required means the column cannot be null. Optional means null is allowed. A flag that is required has a default.

**settings**

- `id` `INTEGER` required. Always `1`.
- `currency` `TEXT` required. Default `USD`.
- `week_starts_on` `TEXT` required. Default `mon`. One of `mon`, `tue`, `wed`, `thu`, `fri`, `sat`, `sun`.
- `use_week` `INTEGER` required. Default `0`.
- `use_day` `INTEGER` required. Default `0`.
- `financial_goal` `TEXT` optional. The overall goal, as a short statement. Empty means no goal is set.
- `budget_type` `TEXT` optional. Empty until the user chooses a type. Then one of `fifty_thirty_twenty`, `envelope`, `pay_yourself_first`, `no_budget`, or `zero_based`.
- `last_backup_on` `TEXT` optional. `YYYY-MM-DD`. The local date of the last daily backup.

**allocation_rules**

- `id` `TEXT` required.
- `category_id` `TEXT` required.
- `role` `TEXT` required. `spending`, `savings`, or `debt_paydown`.
- `percent_bps` `INTEGER` optional. Hundredths of a percent. `5000` means 50%.
- `amount_cents` `INTEGER` optional. Used when a pay-yourself-first set-aside is a fixed amount.
- For a 50/30/20 rule, `percent_bps` is required and `amount_cents` is empty. The saved percentages sum to `10000`.
- For a pay-yourself-first rule, exactly one of `percent_bps` or `amount_cents` is set.

**allocation_accounts**

- `allocation_rule_id` `TEXT` required.
- `account_id` `TEXT` required.
- The accounts the user marked on the Budget screen. For a `savings` rule these are savings accounts, and a transfer into one counts toward the rule. For a `debt_paydown` rule these are credit or loan accounts, and a debt payment to one counts toward the rule. An account appears on one rule only.

**connections**

- `id` `TEXT` required.
- `provider` `TEXT` required. `plaid` or `gocardless`.
- `label` `TEXT` required.
- `secret` `TEXT` required. The Plaid access token or the GoCardless secret. Not returned to the client.
- `sync_from` `TEXT` optional. `YYYY-MM`. For Plaid, required before a sync. Transactions posted before that month are not imported. Changing it does not delete rows already saved.

**accounts**

- `id` `TEXT` required.
- `name` `TEXT` required.
- `kind` `TEXT` required. `checking`, `savings`, `cash`, `credit`, or `loan`.
- `opening_balance_cents` `INTEGER` required.
- `closed` `INTEGER` required. Default `0`.
- `external_id` `TEXT` optional. The remote account id.
- `connection_id` `TEXT` optional.
- `bank_balance_cents` `INTEGER` optional. The balance the bank reported.
- `last_synced_at` `TEXT` optional. When that balance was read.

**payees**

- `id` `TEXT` required.
- `name` `TEXT` required.

**categories**

- `id` `TEXT` required.
- `name` `TEXT` required.
- `kind` `TEXT` required. `income` or `expense`.
- `budget_category_id` `TEXT` optional. The budget category this category counts toward. Empty when this row is the budget category.
- `hidden` `INTEGER` required. Default `0`.
- `carry_over` `INTEGER` required. Default `0`. Envelope categories use `1` unless the user turns carry-over off for that category.

**budget_lines**

- `category_id` `TEXT` required.
- `period` `TEXT` required. `YYYY-MM`.
- `planned_cents` `INTEGER` required. The saved monthly amount. Weekly and daily amounts are calculated from this figure.

**transactions**

- `id` `TEXT` required.
- `account_id` `TEXT` required.
- `posted_on` `TEXT` required.
- `payee_id` `TEXT` required.
- `amount_cents` `INTEGER` required. Greater than zero.
- `kind` `TEXT` required. `income`, `expense`, `transfer`, or `debt_payment`.
- `category_id` `TEXT` optional. Empty on a transfer, a debt payment, a split parent, and an import that has not been categorized.
- `counterparty_account_id` `TEXT` optional. Required by a check when the kind is `transfer` or `debt_payment`.
- `note` `TEXT` required. Default empty. Empty means no note.
- `imported_payee` `TEXT` optional. Original bank or file text.
- `external_id` `TEXT` optional.
- `cleared` `INTEGER` required. Default `0`.
- `reconciled` `INTEGER` required. Default `0`.
- `schedule_id` `TEXT` optional. The reminder this row came from or was matched to.

**transaction_splits**

- `id` `TEXT` required.
- `transaction_id` `TEXT` required.
- `position` `INTEGER` required. Order within the transaction, starting at 1.
- `category_id` `TEXT` required.
- `amount_cents` `INTEGER` required. Greater than zero.

**recurring_rules**

- `id` `TEXT` required.
- `payee_id` `TEXT` required.
- `account_id` `TEXT` required.
- `counterparty_account_id` `TEXT` optional. Set for a transfer or debt-payment reminder.
- `category_id` `TEXT` optional.
- `amount_cents` `INTEGER` required. Greater than zero.
- `kind` `TEXT` required. Same four values as a transaction.
- `cadence` `TEXT` required. `weekly` or `monthly`.
- `day_of_month` `INTEGER` optional. Set only for monthly.
- `next_on` `TEXT` required.
- `active` `INTEGER` required. Default `1`.

**import_matches**

- `id` `TEXT` required.
- `match_text` `TEXT` required. Compared with `imported_payee`, case-insensitive contains.
- `payee_id` `TEXT` required.
- `category_id` `TEXT` optional.

## Keys and connections

Primary keys: `settings.id`; `id` on `allocation_rules` and on every other table except `budget_lines`, whose primary key is (`category_id`, `period`), and `allocation_accounts`, whose primary key is (`allocation_rule_id`, `account_id`).

Foreign keys:

- `accounts.connection_id` references `connections.id`. Deleting a connection clears the link. The account stays.
- `allocation_rules.category_id` references `categories.id`.
- `allocation_accounts.allocation_rule_id` references `allocation_rules.id`. Deleting the rule deletes its account links.
- `allocation_accounts.account_id` references `accounts.id`.
- `budget_lines.category_id` references `categories.id`.
- `categories.budget_category_id` references `categories.id`. It must be a different category, and that category's own `budget_category_id` is empty.
- `transactions.account_id` and `transactions.counterparty_account_id` reference `accounts.id`.
- `transactions.payee_id` references `payees.id`.
- `transactions.category_id` references `categories.id`.
- `transactions.schedule_id` references `recurring_rules.id`. Deleting the reminder clears the link. The transaction stays.
- `transaction_splits.transaction_id` references `transactions.id`. Deleting the transaction deletes its splits.
- `transaction_splits.category_id` references `categories.id`.
- `recurring_rules.payee_id` references `payees.id`. `account_id` and `counterparty_account_id` reference `accounts.id`. `category_id` references `categories.id`.
- `import_matches.payee_id` references `payees.id`. `category_id` references `categories.id`.

Unique: `accounts.name`, `payees.name`, and `categories.name`, ignoring case. `accounts.external_id` and `transactions.external_id`, when set. (`transaction_id`, `position`) on splits.

A balance is `opening_balance_cents` plus the computed effect of `transactions` on that account. Split rows are not added again. There is no balance column and no net worth column. Net worth is total assets minus total liabilities. Assets are checking, savings, and cash balances. Liabilities are credit and loan balances. Closed accounts are included. A month's total income is the sum of income transactions in that month. It is not a column.

## Rules the database must enforce

Column checks and foreign keys:

- `settings` has one row, and `currency` is three uppercase letters.
- Account kind, category kind, transaction kind, recurring kind, cadence, and provider are one of the listed values.
- Amounts on transactions, splits, and reminders are greater than zero.
- A debt account's opening balance is zero or greater. An asset account may be negative.
- `counterparty_account_id` is a different account from `account_id`.
- `transfer` and `debt_payment` have a counterparty and no category, on both transactions and reminders.
- `income` and `expense` have no counterparty.
- `reconciled` is allowed only when `cleared` is `1`.
- Monthly reminders have `day_of_month` from 1 to 31. Weekly reminders leave it empty.
- Names and `match_text` are non-empty after trimming.
- `week_starts_on` is one of the seven weekday codes. `use_week` and `use_day` are `0` or `1`.
- `period` matches `YYYY-MM`. `posted_on` and `next_on` match `YYYY-MM-DD`.

The server rejects these in the same write, because a column check cannot read another table:

- `posted_on` and `next_on` are real calendar dates, and `period` is a real calendar month. A check cannot know the length of February.
- A month line's `period` is a real calendar month. Weekly and daily plans are not written. Turning a breakdown off hides the calculated view and leaves the monthly rows in place.
- When a category is set, its kind matches the transaction or reminder kind. Import may leave the category empty.
- A transfer's two accounts are assets. A debt payment's source is an asset and its destination is `credit` or `loan`. The same rule applies to a reminder of that kind.
- A `savings` rule links only `savings` accounts. A `debt_paydown` rule links only `credit` or `loan` accounts. The same account is linked to one rule. A spending rule has no linked accounts.
- If a transaction has splits, its kind is `income` or `expense`, its own `category_id` is empty, and the split amounts sum to `amount_cents`. Each split category matches the transaction kind.
- A reconciled transaction does not change account, amount, date, or kind until `reconciled` is cleared.
- An account that has transactions is closed, not deleted. A category that has transactions, splits, or period lines is hidden, not deleted. Merging payees repoints every reference and keeps one row.
- When several import matches contain the same imported text, the longest `match_text` wins.

Balance effects are not stored. On an asset, income raises the balance and an expense lowers it. On a debt account, an expense raises the amount owed and income lowers it. A debt payment lowers both. A transfer moves the amount between the two asset accounts.

## Common structure and held parts

Every budget type can use the tables above. `settings.budget_type` selects one of the five types. `allocation_rules` stores the percentages and set-asides. `budget_lines` stores the monthly amount only. Weekly and daily amounts are calculated from that month and are not rows. There is no master-budget table.

These five types do not add an off-budget flag, category goal templates, or a second budget table. Envelope carry-over is `categories.carry_over`.
