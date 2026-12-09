# Requirements

This file is the product definition for the first budget. Later phases follow it. The file describes one person, one currency, and a monthly category budget. It is not an envelope budget: unspent amounts do not roll into the next month.

## Currency and money

- The file has one ISO currency code. The default is USD.
- Amounts are integer minor units (cents). A displayed amount of 12.34 is stored as 1234.
- Dates are calendar dates, `YYYY-MM-DD`. A budget period is a calendar month, `YYYY-MM`.

## Accounts

An account is cash you hold or debt you owe.

| Kind | Meaning | Balance means |
| --- | --- | --- |
| checking, savings, cash | Asset | Money on hand |
| credit, loan | Debt | Amount still owed |

Each account has a name and an opening balance in cents. For a debt account the opening balance is the amount owed on the day you start.

## Spending and debt payments

These are different:

- An **expense** is spending. On a checking account it reduces cash. On a credit card it increases the amount owed. An expense has an expense category, so it counts against that month’s plan.
- **Income** increases cash, or reduces a card balance when it is a refund. Income has an income category.
- A **transfer** moves money between two asset accounts. It has no category and does not change the budget.
- A **debt payment** moves money from an asset account to a credit card or loan. Cash goes down and the amount owed goes down. It has no category, because the purchase was already recorded as spending when it happened.

## Categories and the month

- A category is either income or expense, and has a name.
- For each month, each category can have a planned amount in cents. A missing plan means zero.
- Actual spending or income for the month is the sum of transactions in that category whose date falls in the month.
- The month view shows planned, actual, and the difference (planned minus actual for expenses). Nothing carries into the next month.

## Transactions

A transaction has a date, a payee, a positive amount, a kind, and the account it belongs to. Transfers and debt payments also name the other account. A note is optional.

Imported rows may omit a category. They still change the account balance. They do not count toward a category until one is set.

## Recurring

Two ideas share the word:

- A **rule** you save: payee, account, amount, kind, weekly or monthly cadence, and the next date. The rule is a reminder. It does not post a transaction by itself.
- A **detected payee**: the same expense payee appears in at least two different months. The assistant can list these. Detection does not create rules.

## Screens

- **Budget.** Pick a month. See each category’s plan and actual. Edit the plan. Check whether the local server is up.
- **Accounts.** List balances. Add an account. Rename it or change the opening balance.
- **Activity.** List transactions for the month. Add income, expenses, transfers, and debt payments. Edit payee, date, note, and category. Delete a mistake. See saved recurring rules.
- **Import.** Paste or choose a CSV file. Show how many rows were added and how many were skipped.
- **Banks.** Save a SimpleFIN access URL or GoCardless credentials and run a sync. Tokens stay on the server. The screen shows the same added and skipped counts.
- **Assistant.** A transcript. The question goes to the server. The reply streams back. A suggested budget is a proposal with an Apply button. Apply writes through the normal budget API.

## CSV

The first row is a header. Required columns are `date`, `payee`, `amount`, and `account`. Optional columns are `kind` and `category`.

- `date` is `YYYY-MM-DD`.
- `amount` is a decimal such as `12.34` or `-12.34`.
- `account` and `category` match existing names.
- If `kind` is empty, a negative amount is an expense and a positive amount is income.
- Importing the same row again skips it.

## Who uses it

One person uses the file. On this machine the server listens only on localhost and does not ask for a password. If the server listens on the network, a single password is required for every route except the health check. There are no accounts for multiple people.

## What this file does not decide

Bank sync, hosting, and the assistant are later phases. They use the records above. They do not add a second way to store a transaction.
