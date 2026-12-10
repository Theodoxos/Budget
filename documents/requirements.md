# Requirements

The records every budgeting method needs are listed in [data-requirements.md](data-requirements.md). This file is the product definition for the first budget. Later phases follow it. The file describes one person, one currency, and a category budget. The user builds a monthly budget and can also break that month into weeks, days, or both. There is no master budget. The user selects one budget type. That type's rules build the plan for each period.

## Currency and money

- The file has one ISO currency code. The default is USD.
- Amounts are integer minor units (cents). A displayed amount of 12.34 is stored as 1234.
- Dates are calendar dates, `YYYY-MM-DD`. The budget is built for a month. The user can also break that month into weeks, days, or both. A month starts on the first. A week starts on the weekday chosen in the file settings. The default is Monday. A day is one calendar date. A week belongs to the month that contains its start date.

## Accounts

An account is cash you hold or debt you owe.

| Kind | Meaning | Balance means |
| --- | --- | --- |
| checking, savings, cash | Asset | Money on hand |
| credit, loan | Debt | Amount still owed |

Each account has a name and an opening balance in cents. For a debt account the opening balance is the amount owed on the day you start.

## Net worth calculator

Net worth is calculated from the current account balances. It is not stored.

- **Assets** is the sum of checking, savings, and cash balances. A negative asset balance, such as an overdrawn checking account, reduces the total.
- **Liabilities** are the sum of credit card and loan balances. Each of those balances is the amount still owed.
- **Net worth** is total assets minus total liabilities.
- Every account is included, including a closed one. Closing an account hides it from new entries. It does not remove its balance from the calculator.

## Spending and debt payments

These are different:

- An **expense** is spending. On a checking account it reduces cash. On a credit card it increases the amount owed. An expense has an expense category, so it counts against that month’s plan.
- **Income** increases cash, or reduces a card balance when it is a refund. Income has an income category.
- A **transfer** moves money between two asset accounts. It has no category and does not change the budget.
- A **debt payment** moves money from an asset account to a credit card or loan. Cash goes down and the amount owed goes down. It has no category, because the purchase was already recorded as spending when it happened.

## Budget workflow

The same six steps apply to every budget type. The user selects one of the five types below. A budget rule belongs to the selected type. It is separate from a recurring payment reminder.

1. **Choose a type and set its rules.** The user selects one budget type for the file. The app fills in that type's default rules. The user can change only the rules that type allows. The file keeps that choice and those rules. Choosing a different type later keeps the transactions and categories and replaces the plan rules with the new type's defaults.
2. **Choose a period.** The user builds the budget for a month. The user can also break that month into weeks, days, or both. A month starts on the first. A week starts on the weekday in the file settings. Only the days of that week that fall inside the month belong to that month's plan. A day is one calendar date inside the month. The monthly plan is always on. The weekly and daily breakdowns are on when the user turns them on.
3. **Build the plan.** The app applies the selected type's rules to the month. That monthly plan is the only saved plan. A weekly or daily amount is calculated from it. The user changes a planned amount by editing the month. Adding, editing, or removing income also changes a percentage plan's monthly amount. The week and day views then recalculate from the new monthly amount. The comparison uses those calculated amounts.
4. **Record transactions.** The user adds transactions by hand, imports them from a file, or connects financial accounts through Plaid. All three paths write the same transaction records. A transfer or a debt payment is recorded here and does not count as income or spending. A purchase typed by hand and the same purchase later downloaded from Plaid can both remain. The user decides whether to delete one. The app does not merge them.
5. **Compare the period with the plan.** For the month, and for each week or day the user has turned on, the screen shows total income and total outflows. Income is the sum of income transactions in the period. Outflows are the sum of expenses in the period. When the selected type has rules the app can check, the screen shows each rule the user meets and each rule the user does not meet. For a missed rule that has a planned amount, it shows the planned amount, the actual amount, and the difference. An income or expense with no category is marked uncategorized, whether it was imported or entered by hand. Its amount still counts in the account balance and in income or outflows. It counts toward a named category only after the user sets one. The no-budget type has no plan to check. It still shows income, outflows, and the difference between them.
6. **Show money in and money out.** For the same period, the screen shows total money in, total money out, and the difference between those two totals. Money in is the sum of income. Money out is the sum of expenses. An uncategorized income or expense is included in those sums. The difference is money in minus money out. Transfers and debt payments are in neither total.

## Budget types

The file uses one type at a time. Percentages are exact to two decimal places. A category's monthly dollar plan is the percentage times that month's income, rounded to the nearest cent. When rounding would leave the planned cents short of or over the income, the last category absorbs the leftover cent.

The monthly dollar amount is divided across the days in that month. Each day receives an equal whole-cent share. The last day of the month receives any cents left over so the days add up to the month. A week's planned amount is the sum of the daily shares for the dates in that week that fall inside the month. A week with three of the month's days is three daily shares. None of this month's planned amount is placed on a date in another month.

For example, Needs is 50% of a month whose income is $1,000, so the monthly plan is $500. A 30-day month gives each day about $16. A week that contains three of those days is about $48.

The same split runs again when the monthly amount changes, including when income is added, edited, or removed. The user cannot type a weekly or daily planned amount.

A spending rule is met when actual expenses are less than or equal to the planned amount. A savings or debt-paydown rule is met when the actual set-aside is greater than or equal to the planned amount. The difference for a miss is the gap between those two amounts.

A savings category's actual amount is the sum of transfers into the savings accounts the user has marked for that category. On the Budget screen, beside that savings rule, the user marks one or more savings accounts. A transfer into a marked account counts toward the rule. A debt-paydown category's actual amount is the sum of debt payments to the loans or cards the user has marked for that category. Beside that rule, the user marks one or more credit or loan accounts. A debt payment to a marked account counts toward the rule. An account is marked for one rule only. Until a rule has at least one marked account, that rule is not shown as met or missed. Those transfers and payments still stay out of total outflows.

If the period has no income yet, every percentage plan is zero cents. The percentage rules are not marked missed only because income has not arrived.

### 50/30/20 Budget

Default categories and percentages:

- Needs, 50%, spending
- Wants, 30%, spending
- Savings, 20%, savings

The user can change any budget category's percentage, rename a budget category, remove one, and add one with its own percentage. One allowed plan is Needs 50%, Wants 20%, Savings 20%, and Charity 10%. Charity is a spending category. The percentages must add up to exactly 100%. The app rejects a save that does not.

A spending category can point at one of those budget categories. Groceries and Rent can both point at Needs, and both count toward Needs. The percentage stays on Needs. Groceries does not get a percentage of its own.

The user cannot turn off the 100% total. The user does not set a separate dollar plan. The monthly dollars are the percentage times that month's income. Weeks and days are the shares of that monthly amount defined above. A week is not a percentage of the income that arrived during the week.

### Envelope Budget

Default rules:

- Each category is an envelope. The user assigns this month's dollar amount from income already recorded this month. The assigned amounts cannot exceed that income.
- A leftover above zero carries into the next month. Leftover is last month's carry plus this month's assignment minus spending in the category. A miss carries nothing.
- Each envelope shows three amounts for the month: **Last month**, the amount carried in; **This month**, the amount assigned; and **Total**, those two added together. The envelope used for the met check is the total.
- A category is met when spending from it is less than or equal to the total. The difference on a miss is the amount spent beyond the total.
- The weekly and daily views divide the total across the days of the month, then add those days into each week. They do not carry a leftover of their own.

The user can change this month's amount and move an amount from one category to another. The user can turn carry-over off for a single category. While it is off, Last month is zero and the leftover does not enter the next month. The user cannot assign more this month than the income already recorded this month.

### Pay-Yourself-First Budget

Default rule: 20% of the month's income goes to a Savings category before any other plan. Savings uses the savings-account actual amount above. Weeks and days are shares of that monthly amount.

The user can change that 20%, switch the set-aside to a fixed amount in cents, and add more set-asides. A set-aside is either a percentage of income or a fixed amount, and it is either savings or debt paydown. The set-asides do not need to add up to 100%. The income that remains has no category plan and no pass or fail.

Each set-aside is checked. The rest of spending is only part of total outflows.

### No-Budget Budget

There is no plan and no percentage or dollar rule. Categories can still label transactions. The user has no plan rules to change.

The period shows total income, total outflows, and income minus outflows. It also lists spending by category. It does not show rules as met or missed.

### Zero-Based Budget

Default rule: every dollar of the period's income is assigned to a category. The assigned amounts add up to that income. Nothing carries into the next period.

The user can change the dollar amount for each category in the month. The user cannot leave that month's income unassigned or assign more than that month's income. Weekly and daily amounts are the calculated shares of those monthly amounts. A category is met when its spending is less than or equal to the amount assigned to it. A separate rule is met when the assigned amounts equal the period's income. On a miss, the difference is the income still unassigned, or the amount assigned beyond the income.

## Financial goal

The file has one overall financial goal. It is a short statement of what the user is working toward, such as paying off a loan. It is optional. It is not an amount per category, and it is not a second budget.

## Categories and the period

- A category is either income or expense, and has a name.
- A category may point at one budget category. The budget category is the one with the plan: the percentage, the envelope, or the monthly amount. The spending category is the label on a transaction, such as Groceries or Rent. A budget category does not point at another category.
- Spending in a budget category is its own transactions plus the transactions in categories that point at it.
- The saved plan is the monthly amount for each budget category, in cents. A missing monthly amount means zero. While a breakdown is on, each week and day shows the share calculated from that monthly amount.
- Actual spending or income for a period is that combined sum for the dates in the period.
- Carry-over into the next month is on only for an envelope category that still has carry-over turned on. For that category the month shows Last month, This month, and Total.
- A weekly breakdown and a daily breakdown are off until the user turns them on. The monthly plan stays in place either way. Turning a breakdown off hides its lines and keeps them.

## Transactions

A transaction has a date, a payee, a positive amount, a kind, and the account it belongs to. Transfers and debt payments also name the other account. A note is optional.

An income or expense may omit a category, whether it was imported or entered by hand. The app marks that row uncategorized. The amount still counts in the account balance and in money in or money out. It counts toward a named category only after the user sets one. Setting a category removes the mark. A transfer or a debt payment is not marked uncategorized.

## Recurring

Two ideas share the word:

- A **rule** you save: payee, account, amount, kind, weekly or monthly cadence, and the next date. The rule is a reminder. It does not post a transaction by itself.
- A **detected payee**: the same expense payee appears in at least two different months. The assistant can list these. Detection does not create rules.

## First session

A new file has no accounts, no budget type, and no transactions. Overview is still the first screen, and it leads the user through that empty start.

The user adds at least one account and its opening balance, chooses a budget type, and accepts or edits that type's default categories. The first transactions come from the user: a manual entry, a CSV import, or a Plaid sync. The app does not create sample transactions. The month of that work is the first month on the plan.

## Screens

Overview is the first screen. The other screens stay available from it.

- **Overview.** The main screen. It follows the budget workflow for the selected period: the plan, which budget rules are met, the planned-minus-actual difference for each rule that is not met, and money in, money out, and the difference between those totals. It shows the financial goal, and the goal can be edited here. It lists total income for each month, from income transactions in that month. For the selected month, it shows the planned amount assigned to each category. For an envelope category it shows Last month, This month, and Total. It lists known recurring payments: active expense reminders, such as subscriptions and bills, with the payee, amount, cadence, and next date. It includes the net worth calculator: total assets, total liabilities, and assets minus liabilities. It shows how many income and expense rows are marked uncategorized, and it lists them so the user can set a category. It can check whether the local server is up.
- **Budget.** Select one of the five budget types and change the rules that type allows. Pick a month and edit that month's plan. For an envelope category, show Last month, This month, and Total. Beside a savings rule, mark the savings accounts whose incoming transfers count toward it. Beside a debt-paydown rule, mark the cards or loans whose payments count toward it. See the weekly or daily amounts calculated from it when that breakdown is on. Choose the weekday a week starts on, and turn the weekly breakdown and the daily breakdown on or off.
- **Accounts.** List balances. Add an account. Rename it or change the opening balance. Net worth is shown on Overview, not as a second calculator here.
- **Activity.** List transactions for the month. Add income, expenses, transfers, and debt payments. An income or expense can be saved with no category, and that row is marked uncategorized. Its amount still counts. Show how many rows are marked uncategorized and list them. Edit payee, date, note, and category. Setting a category removes the mark. Delete a mistake. See saved recurring rules.
- **Import.** Paste or choose a CSV file. Show how many rows were added and how many were skipped.
- **Banks.** Connect a US bank with Plaid, or save GoCardless credentials for an EU or UK bank, and run a sync. For Plaid, the user sets the first month to import. A transaction dated before that month is not downloaded. Changing the month later does not delete rows already saved. Tokens stay on the server. The screen shows the same added and skipped counts. SimpleFIN is not a provider.
- **Assistant.** A transcript. The question goes to the server. The reply streams back. A suggested budget is a proposal with an Apply button. Apply writes through the normal budget API.

## CSV

The first row is a header. Required columns are `date`, `payee`, `amount`, and `account`. Optional columns are `kind` and `category`.

- `date` is `YYYY-MM-DD`.
- `amount` is a decimal such as `12.34` or `-12.34`.
- `account` and `category` match existing names.
- If `kind` is empty, a negative amount is an expense and a positive amount is income.
- Importing the same row again skips it.
- A Plaid download of a purchase the user already typed is not skipped by this rule. Both rows can remain, and the user decides which to keep.

## Backup

The budget database is one SQLite file. The server keeps a copy of that file.

Opening the app is a login. On this machine that is the first request from the app, because localhost has no password. On the network, a login is a successful password entry. The first login of a calendar day writes one backup. The calendar day is the machine's local date. Later logins on that same day do not write another backup. A day the user does not log in writes nothing. After several days away, the next login writes one backup for that day, not one for each missed day.

The app lists those daily copies. The user can restore one, which replaces the current budget file.

## Who uses it

One person uses the file. On this machine the server listens only on localhost and does not ask for a password. If the server listens on the network, a single password is required for every route except the health check. There are no accounts for multiple people.

## What this file does not decide

Bank sync, hosting, and the assistant are later phases. They use the records above. They do not add a second way to store a transaction.
