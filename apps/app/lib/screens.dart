import 'package:file_picker/file_picker.dart';
import 'package:material_ui/material_ui.dart';

import 'models.dart';
import 'money.dart';
import 'store.dart';

const budgetTypes = <String, String>{
  'fifty_thirty_twenty': '50/30/20',
  'envelope': 'Envelope',
  'pay_yourself_first': 'Pay yourself first',
  'no_budget': 'No budget',
  'zero_based': 'Zero-based',
};

class DashboardScreen extends StatelessWidget {
  const DashboardScreen({super.key, required this.store});

  final BudgetStore store;

  @override
  Widget build(BuildContext context) {
    final summary = store.homeSummary;
    final type = store.fileSettings?.budgetType;
    final typeLabel = type == null ? 'Not chosen' : (budgetTypes[type] ?? type);
    return ListView(
      padding: const EdgeInsets.all(24),
      children: [
        Text(currentPeriod(), style: Theme.of(context).textTheme.headlineSmall),
        const SizedBox(height: 8),
        Text('Budget type', style: Theme.of(context).textTheme.titleMedium),
        Text(typeLabel),
        const SizedBox(height: 16),
        if (summary == null)
          const Text('No summary yet.')
        else ...[
          _moneyLine(context, 'Total income', summary.incomeCents),
          _moneyLine(context, 'Total spending', summary.outflowsCents),
          _moneyLine(
            context,
            'Net worth',
            summary.netCents,
            onTap: () => _netWorthDetails(context),
          ),
        ],
      ],
    );
  }

  void _netWorthDetails(BuildContext context) {
    final assets = store.accounts.where((account) => !account.isDebt).toList();
    final liabilities = store.accounts.where((account) => account.isDebt).toList();
    final assetTotal = assets.fold<int>(0, (sum, account) => sum + account.balanceCents);
    final liabilityTotal = liabilities.fold<int>(0, (sum, account) => sum + account.balanceCents);
    showDialog<void>(
      context: context,
      builder: (context) => AlertDialog(
        title: const Text('Net worth'),
        content: SingleChildScrollView(
          child: Column(
            mainAxisSize: MainAxisSize.min,
            crossAxisAlignment: CrossAxisAlignment.start,
            children: [
              Text('Assets', style: Theme.of(context).textTheme.titleMedium),
              if (assets.isEmpty) const Text('No asset accounts.'),
              for (final account in assets) _accountLine(account),
              _moneyLine(context, 'Total assets', assetTotal),
              const SizedBox(height: 12),
              Text('Liabilities', style: Theme.of(context).textTheme.titleMedium),
              if (liabilities.isEmpty) const Text('No cards or loans.'),
              for (final account in liabilities) _accountLine(account),
              _moneyLine(context, 'Total liabilities', liabilityTotal),
              const Divider(),
              _moneyLine(context, 'Net worth', assetTotal - liabilityTotal),
            ],
          ),
        ),
        actions: [
          TextButton(onPressed: () => Navigator.pop(context), child: const Text('Close')),
        ],
      ),
    );
  }

  Widget _accountLine(Account account) {
    const labels = {
      'checking': 'Checking account',
      'savings': 'Savings account',
      'cash': 'Cash',
      'credit': 'Credit card',
      'loan': 'Loan',
    };
    return Padding(
      padding: const EdgeInsets.symmetric(vertical: 4),
      child: Row(
        children: [
          Expanded(child: Text('${account.name} · ${labels[account.kind] ?? account.kind}')),
          Text(formatCents(account.balanceCents)),
        ],
      ),
    );
  }

  Widget _moneyLine(BuildContext context, String label, int cents, {VoidCallback? onTap}) {
    final row = Padding(
      padding: const EdgeInsets.symmetric(vertical: 6),
      child: Row(
        children: [
          Expanded(child: Text(label, style: Theme.of(context).textTheme.titleMedium)),
          Text(formatCents(cents), style: Theme.of(context).textTheme.titleMedium),
          if (onTap != null) const Icon(Icons.chevron_right),
        ],
      ),
    );
    if (onTap == null) {
      return row;
    }
    return InkWell(onTap: onTap, child: row);
  }
}

class BudgetScreen extends StatelessWidget {
  const BudgetScreen({super.key, required this.store});

  final BudgetStore store;

  @override
  Widget build(BuildContext context) {
    final month = store.budget;
    final lines = month?.lines ?? [];
    return ListView(
      padding: const EdgeInsets.all(24),
      children: [
        Row(
          children: [
            IconButton(
              tooltip: 'Previous month',
              onPressed: () => store.setPeriod(shiftPeriod(store.period, -1)),
              icon: const Icon(Icons.chevron_left),
            ),
            Text(store.period, style: Theme.of(context).textTheme.headlineSmall),
            IconButton(
              tooltip: 'Next month',
              onPressed: () => store.setPeriod(shiftPeriod(store.period, 1)),
              icon: const Icon(Icons.chevron_right),
            ),
            const Spacer(),
            FilledButton.tonalIcon(
              onPressed: () => _addCategory(context),
              icon: const Icon(Icons.add),
              label: const Text('Category'),
            ),
          ],
        ),
        const SizedBox(height: 8),
        SwitchListTile(
          contentPadding: EdgeInsets.zero,
          title: const Text('Weekly shares'),
          value: store.fileSettings?.useWeek ?? false,
          onChanged: (value) => store.setBreakdown(useWeek: value),
        ),
        SwitchListTile(
          contentPadding: EdgeInsets.zero,
          title: const Text('Daily shares'),
          value: store.fileSettings?.useDay ?? false,
          onChanged: (value) => store.setBreakdown(useDay: value),
        ),
        const SizedBox(height: 8),
        Text(
          'Plans are for this month only. Unspent amounts stay in this month.',
          style: Theme.of(context).textTheme.bodyMedium,
        ),
        const SizedBox(height: 16),
        if (lines.isEmpty)
          const _Empty(text: 'Add a category to start a monthly plan.')
        else
          ...lines.map((line) => _PlanCard(store: store, line: line)),
      ],
    );
  }

  Future<void> _addCategory(BuildContext context) async {
    final name = TextEditingController();
    var kind = 'expense';
    final saved = await showDialog<bool>(
      context: context,
      builder: (context) => AlertDialog(
        title: const Text('New category'),
        content: StatefulBuilder(
          builder: (context, setLocal) => Column(
            mainAxisSize: MainAxisSize.min,
            children: [
              TextField(controller: name, decoration: const InputDecoration(labelText: 'Name')),
              const SizedBox(height: 12),
              _ChoiceList(
                groupValue: kind,
                choices: const {'expense': 'Expense', 'income': 'Income'},
                onChanged: (value) => setLocal(() => kind = value),
              ),
            ],
          ),
        ),
        actions: [
          TextButton(onPressed: () => Navigator.pop(context, false), child: const Text('Cancel')),
          FilledButton(onPressed: () => Navigator.pop(context, true), child: const Text('Add')),
        ],
      ),
    );
    if (saved == true && name.text.trim().isNotEmpty) {
      await store.addCategory(name.text.trim(), kind);
    }
    name.dispose();
  }
}

class _PlanCard extends StatefulWidget {
  const _PlanCard({required this.store, required this.line});

  final BudgetStore store;
  final BudgetLine line;

  @override
  State<_PlanCard> createState() => _PlanCardState();
}

class _PlanCardState extends State<_PlanCard> {
  late final TextEditingController _planned;

  @override
  void initState() {
    super.initState();
    _planned = TextEditingController(text: formatCents(widget.line.plannedCents));
  }

  @override
  void didUpdateWidget(covariant _PlanCard oldWidget) {
    super.didUpdateWidget(oldWidget);
    if (oldWidget.line.plannedCents != widget.line.plannedCents && !_planned.value.composing.isValid) {
      _planned.text = formatCents(widget.line.plannedCents);
    }
  }

  @override
  void dispose() {
    _planned.dispose();
    super.dispose();
  }

  @override
  Widget build(BuildContext context) {
    final line = widget.line;
    final remaining = line.remainingCents;
    return Card(
      margin: const EdgeInsets.only(bottom: 12),
      child: Padding(
        padding: const EdgeInsets.all(16),
        child: Column(
          crossAxisAlignment: CrossAxisAlignment.start,
          children: [
            Text(line.name, style: Theme.of(context).textTheme.titleMedium),
            Text(line.kind),
            const SizedBox(height: 12),
            Row(
              children: [
                Expanded(
                  child: TextField(
                    controller: _planned,
                    decoration: const InputDecoration(labelText: 'Planned'),
                    keyboardType: const TextInputType.numberWithOptions(decimal: true),
                  ),
                ),
                const SizedBox(width: 12),
                FilledButton(
                  onPressed: () async {
                    final cents = parseDollars(_planned.text);
                    if (cents == null || cents < 0) {
                      return;
                    }
                    await widget.store.savePlans({line.categoryId: cents});
                  },
                  child: const Text('Save'),
                ),
              ],
            ),
            const SizedBox(height: 8),
            Text('Actual ${formatCents(line.actualCents)}   Remaining ${formatCents(remaining)}'),
          ],
        ),
      ),
    );
  }
}

class AccountsScreen extends StatelessWidget {
  const AccountsScreen({super.key, required this.store});

  final BudgetStore store;

  @override
  Widget build(BuildContext context) {
    return ListView(
      padding: const EdgeInsets.all(24),
      children: [
        Align(
          alignment: Alignment.centerRight,
          child: FilledButton.icon(
            onPressed: () => _add(context),
            icon: const Icon(Icons.add),
            label: const Text('Account'),
          ),
        ),
        const SizedBox(height: 12),
        if (store.accounts.isEmpty)
          const _Empty(text: 'Add a checking account, a card, or a loan.')
        else
          ...store.accounts.map(
            (account) => Card(
              margin: const EdgeInsets.only(bottom: 12),
              child: ListTile(
                title: Text(account.name),
                subtitle: Text(account.kind),
                trailing: Text(
                  formatCents(account.balanceCents),
                  style: Theme.of(context).textTheme.titleMedium,
                ),
              ),
            ),
          ),
      ],
    );
  }

  Future<void> _add(BuildContext context) async {
    final name = TextEditingController();
    final opening = TextEditingController(text: '0.00');
    var kind = 'checking';
    final saved = await showDialog<bool>(
      context: context,
      builder: (context) => AlertDialog(
        title: const Text('New account'),
        content: StatefulBuilder(
          builder: (context, setLocal) => Column(
            mainAxisSize: MainAxisSize.min,
            children: [
              TextField(controller: name, decoration: const InputDecoration(labelText: 'Name')),
              const SizedBox(height: 12),
              DropdownButtonFormField<String>(
                initialValue: kind,
                items: const [
                  DropdownMenuItem(value: 'checking', child: Text('Checking')),
                  DropdownMenuItem(value: 'savings', child: Text('Savings')),
                  DropdownMenuItem(value: 'cash', child: Text('Cash')),
                  DropdownMenuItem(value: 'credit', child: Text('Credit card')),
                  DropdownMenuItem(value: 'loan', child: Text('Loan')),
                ],
                onChanged: (value) => setLocal(() => kind = value ?? 'checking'),
              ),
              const SizedBox(height: 12),
              TextField(
                controller: opening,
                decoration: const InputDecoration(labelText: 'Opening balance'),
              ),
            ],
          ),
        ),
        actions: [
          TextButton(onPressed: () => Navigator.pop(context, false), child: const Text('Cancel')),
          FilledButton(onPressed: () => Navigator.pop(context, true), child: const Text('Add')),
        ],
      ),
    );
    final cents = parseDollars(opening.text) ?? 0;
    if (saved == true && name.text.trim().isNotEmpty) {
      await store.addAccount(name.text.trim(), kind, cents);
    }
    name.dispose();
    opening.dispose();
  }
}

class ActivityScreen extends StatelessWidget {
  const ActivityScreen({super.key, required this.store});

  final BudgetStore store;

  @override
  Widget build(BuildContext context) {
    return ListView(
      padding: const EdgeInsets.all(24),
      children: [
        Row(
          children: [
            Text(store.period, style: Theme.of(context).textTheme.titleLarge),
            const Spacer(),
            FilledButton.tonalIcon(
              onPressed: () => _addRule(context),
              icon: const Icon(Icons.event_repeat),
              label: const Text('Rule'),
            ),
            const SizedBox(width: 8),
            FilledButton.icon(
              onPressed: () => _addTransaction(context),
              icon: const Icon(Icons.add),
              label: const Text('Transaction'),
            ),
          ],
        ),
        const SizedBox(height: 16),
        if (store.transactions.isEmpty)
          const _Empty(text: 'No transactions in this month.')
        else
          ...store.transactions.map((transaction) {
            return Card(
              margin: const EdgeInsets.only(bottom: 8),
              child: ListTile(
                title: Text(transaction.payee),
                subtitle: Text(
                  '${transaction.postedOn} · ${transaction.kind} · ${store.nameForAccount(transaction.accountId)}',
                ),
                trailing: Row(
                  mainAxisSize: MainAxisSize.min,
                  children: [
                    Text(formatCents(transaction.amountCents)),
                    IconButton(
                      tooltip: 'Delete',
                      onPressed: () => store.removeTransaction(transaction.id),
                      icon: const Icon(Icons.delete_outline),
                    ),
                  ],
                ),
              ),
            );
          }),
        const SizedBox(height: 24),
        Text('Recurring rules', style: Theme.of(context).textTheme.titleMedium),
        const SizedBox(height: 8),
        if (store.rules.isEmpty)
          const Text('A rule is a reminder. It does not post a transaction.')
        else
          ...store.rules.map(
            (rule) => ListTile(
              contentPadding: EdgeInsets.zero,
              title: Text(rule.payee),
              subtitle: Text('${rule.cadence} · next ${rule.nextOn}'),
              trailing: Text(formatCents(rule.amountCents)),
            ),
          ),
      ],
    );
  }

  Future<void> _addTransaction(BuildContext context) async {
    if (store.accounts.isEmpty) {
      return;
    }
    final payee = TextEditingController();
    final amount = TextEditingController();
    final note = TextEditingController();
    var kind = 'expense';
    var accountId = store.accounts.first.id;
    String? categoryId = store.categories.where((item) => item.kind == 'expense').map((item) => item.id).firstOrNull;
    String? otherId = store.accounts.length > 1 ? store.accounts[1].id : null;
    var date = todayIso();
    final saved = await showDialog<bool>(
      context: context,
      builder: (context) => AlertDialog(
        title: const Text('New transaction'),
        content: StatefulBuilder(
          builder: (context, setLocal) => SingleChildScrollView(
            child: Column(
              mainAxisSize: MainAxisSize.min,
              children: [
                TextField(controller: payee, decoration: const InputDecoration(labelText: 'Payee')),
                const SizedBox(height: 12),
                TextField(controller: amount, decoration: const InputDecoration(labelText: 'Amount')),
                const SizedBox(height: 12),
                _ChoiceList(
                  groupValue: kind,
                  choices: const {
                    'expense': 'Expense',
                    'income': 'Income',
                    'transfer': 'Transfer',
                    'debt_payment': 'Debt payment',
                  },
                  onChanged: (value) => setLocal(() {
                    kind = value;
                    categoryId = _categoryForKind(store, value);
                  }),
                ),
                const SizedBox(height: 12),
                DropdownButtonFormField<String>(
                  initialValue: accountId,
                  decoration: const InputDecoration(labelText: 'Account'),
                  items: store.accounts
                      .map((account) => DropdownMenuItem(value: account.id, child: Text(account.name)))
                      .toList(),
                  onChanged: (value) => setLocal(() => accountId = value ?? accountId),
                ),
                if (kind == 'transfer' || kind == 'debt_payment') ...[
                  const SizedBox(height: 12),
                  DropdownButtonFormField<String>(
                    initialValue: otherId,
                    decoration: const InputDecoration(labelText: 'Other account'),
                    items: store.accounts
                        .map((account) => DropdownMenuItem(value: account.id, child: Text(account.name)))
                        .toList(),
                    onChanged: (value) => setLocal(() => otherId = value),
                  ),
                ],
                if (kind == 'expense' || kind == 'income') ...[
                  const SizedBox(height: 12),
                  Align(
                    alignment: Alignment.centerLeft,
                    child: Text('Category', style: Theme.of(context).textTheme.titleSmall),
                  ),
                  _ChoiceList(
                    groupValue: categoryId ?? '',
                    choices: {
                      '': 'No category',
                      for (final category in store.categories.where((category) => category.kind == kind))
                        category.id: category.name,
                    },
                    onChanged: (value) => setLocal(() => categoryId = value.isEmpty ? null : value),
                  ),
                ],
                const SizedBox(height: 12),
                ListTile(
                  contentPadding: EdgeInsets.zero,
                  title: Text(date),
                  trailing: const Icon(Icons.calendar_today),
                  onTap: () async {
                    final picked = await showDatePicker(
                      context: context,
                      firstDate: DateTime(2000),
                      lastDate: DateTime(2100),
                      initialDate: DateTime.tryParse(date) ?? DateTime.now(),
                    );
                    if (picked != null) {
                      final month = picked.month.toString().padLeft(2, '0');
                      final day = picked.day.toString().padLeft(2, '0');
                      setLocal(() => date = '${picked.year}-$month-$day');
                    }
                  },
                ),
                TextField(controller: note, decoration: const InputDecoration(labelText: 'Note')),
              ],
            ),
          ),
        ),
        actions: [
          TextButton(onPressed: () => Navigator.pop(context, false), child: const Text('Cancel')),
          FilledButton(onPressed: () => Navigator.pop(context, true), child: const Text('Add')),
        ],
      ),
    );
    final cents = parseDollars(amount.text);
    final matchingCategory = categoryId != null &&
        store.categories.any((category) => category.id == categoryId && category.kind == kind);
    if (saved == true && payee.text.trim().isNotEmpty && cents != null && cents > 0) {
      await store.addTransaction({
        'account_id': accountId,
        'posted_on': date,
        'payee': payee.text.trim(),
        'amount_cents': cents,
        'kind': kind,
        'category_id': kind == 'expense' || kind == 'income'
            ? (matchingCategory ? categoryId : null)
            : null,
        'counterparty_account_id': kind == 'transfer' || kind == 'debt_payment' ? otherId : null,
        'note': note.text,
      });
    }
    payee.dispose();
    amount.dispose();
    note.dispose();
  }

  Future<void> _addRule(BuildContext context) async {
    if (store.accounts.isEmpty) {
      return;
    }
    final payee = TextEditingController();
    final amount = TextEditingController();
    var cadence = 'monthly';
    final saved = await showDialog<bool>(
      context: context,
      builder: (context) => AlertDialog(
        title: const Text('Recurring rule'),
        content: Column(
          mainAxisSize: MainAxisSize.min,
          children: [
            TextField(controller: payee, decoration: const InputDecoration(labelText: 'Payee')),
            const SizedBox(height: 12),
            TextField(controller: amount, decoration: const InputDecoration(labelText: 'Amount')),
            const SizedBox(height: 12),
            DropdownButtonFormField<String>(
              initialValue: cadence,
              items: const [
                DropdownMenuItem(value: 'monthly', child: Text('Monthly')),
                DropdownMenuItem(value: 'weekly', child: Text('Weekly')),
              ],
              onChanged: (value) => cadence = value ?? 'monthly',
            ),
          ],
        ),
        actions: [
          TextButton(onPressed: () => Navigator.pop(context, false), child: const Text('Cancel')),
          FilledButton(onPressed: () => Navigator.pop(context, true), child: const Text('Save')),
        ],
      ),
    );
    final cents = parseDollars(amount.text);
    if (saved == true && payee.text.trim().isNotEmpty && cents != null && cents > 0) {
      await store.addRecurring({
        'payee': payee.text.trim(),
        'account_id': store.accounts.first.id,
        'amount_cents': cents,
        'kind': 'expense',
        'cadence': cadence,
        'next_on': todayIso(),
      });
    }
    payee.dispose();
    amount.dispose();
  }
}

class ImportScreen extends StatefulWidget {
  const ImportScreen({super.key, required this.store});

  final BudgetStore store;

  @override
  State<ImportScreen> createState() => _ImportScreenState();
}

class _ImportScreenState extends State<ImportScreen> {
  final _csv = TextEditingController(
    text: 'date,payee,amount,account,category,kind\n',
  );
  ImportResult? _result;
  String? _error;

  @override
  void dispose() {
    _csv.dispose();
    super.dispose();
  }

  @override
  Widget build(BuildContext context) {
    return ListView(
      padding: const EdgeInsets.all(24),
      children: [
        const Text('Columns: date, payee, amount, account. Optional: category, kind.'),
        const SizedBox(height: 12),
        TextField(
          controller: _csv,
          minLines: 8,
          maxLines: 16,
          decoration: const InputDecoration(labelText: 'CSV'),
        ),
        const SizedBox(height: 12),
        Wrap(
          spacing: 8,
          children: [
            OutlinedButton(
              onPressed: () async {
                final file = await FilePicker.platform.pickFiles(
                  type: FileType.custom,
                  allowedExtensions: ['csv'],
                  withData: true,
                );
                final bytes = file?.files.single.bytes;
                if (bytes != null) {
                  setState(() => _csv.text = String.fromCharCodes(bytes));
                }
              },
              child: const Text('Choose file'),
            ),
            FilledButton(
              onPressed: () async {
                try {
                  final result = await widget.store.importCsv(_csv.text);
                  setState(() {
                    _result = result;
                    _error = null;
                  });
                } catch (err) {
                  setState(() => _error = err.toString());
                }
              },
              child: const Text('Import'),
            ),
          ],
        ),
        if (_result != null) ...[
          const SizedBox(height: 16),
          Text('Added ${_result!.added}. Skipped ${_result!.skipped}.'),
          ..._result!.errors.map((error) => Text(error)),
        ],
        if (_error != null) ...[
          const SizedBox(height: 16),
          Text(_error!),
        ],
      ],
    );
  }
}

class BanksScreen extends StatelessWidget {
  const BanksScreen({super.key, required this.store});

  final BudgetStore store;

  @override
  Widget build(BuildContext context) {
    return ListView(
      padding: const EdgeInsets.all(24),
      children: [
        const Text('Credentials stay on the server. A sync adds transactions through the same importer as CSV.'),
        const SizedBox(height: 12),
        Wrap(
          spacing: 8,
          children: [
            FilledButton(onPressed: () => _simplefin(context), child: const Text('Add SimpleFIN')),
            FilledButton.tonal(onPressed: () => _gocardless(context), child: const Text('Add GoCardless')),
          ],
        ),
        const SizedBox(height: 16),
        if (store.connections.isEmpty)
          const _Empty(text: 'No bank connections yet.')
        else
          ...store.connections.map((connection) => _ConnectionTile(store: store, connection: connection)),
      ],
    );
  }

  Future<void> _simplefin(BuildContext context) async {
    final label = TextEditingController(text: 'SimpleFIN');
    final url = TextEditingController();
    final saved = await _dialog(
      context,
      'SimpleFIN',
      [label, url],
      const ['Label', 'Access URL'],
    );
    if (saved && url.text.trim().isNotEmpty) {
      await store.addSimplefin(label.text.trim(), url.text.trim());
    }
    label.dispose();
    url.dispose();
  }

  Future<void> _gocardless(BuildContext context) async {
    final label = TextEditingController(text: 'GoCardless');
    final secretId = TextEditingController();
    final secretKey = TextEditingController();
    final requisition = TextEditingController();
    final saved = await _dialog(
      context,
      'GoCardless',
      [label, secretId, secretKey, requisition],
      const ['Label', 'Secret ID', 'Secret key', 'Requisition ID'],
    );
    if (saved && secretId.text.isNotEmpty && secretKey.text.isNotEmpty && requisition.text.isNotEmpty) {
      await store.addGocardless(label.text.trim(), secretId.text.trim(), secretKey.text.trim(), requisition.text.trim());
    }
    label.dispose();
    secretId.dispose();
    secretKey.dispose();
    requisition.dispose();
  }

  Future<bool> _dialog(
    BuildContext context,
    String title,
    List<TextEditingController> fields,
    List<String> labels,
  ) async {
    final saved = await showDialog<bool>(
      context: context,
      builder: (context) => AlertDialog(
        title: Text(title),
        content: Column(
          mainAxisSize: MainAxisSize.min,
          children: [
            for (var i = 0; i < fields.length; i++) ...[
              TextField(controller: fields[i], decoration: InputDecoration(labelText: labels[i])),
              const SizedBox(height: 12),
            ],
          ],
        ),
        actions: [
          TextButton(onPressed: () => Navigator.pop(context, false), child: const Text('Cancel')),
          FilledButton(onPressed: () => Navigator.pop(context, true), child: const Text('Save')),
        ],
      ),
    );
    return saved == true;
  }
}

class _ConnectionTile extends StatefulWidget {
  const _ConnectionTile({required this.store, required this.connection});

  final BudgetStore store;
  final BankConnection connection;

  @override
  State<_ConnectionTile> createState() => _ConnectionTileState();
}

class _ConnectionTileState extends State<_ConnectionTile> {
  ImportResult? _result;
  String? _error;
  bool _busy = false;

  @override
  Widget build(BuildContext context) {
    return Card(
      margin: const EdgeInsets.only(bottom: 12),
      child: ListTile(
        title: Text(widget.connection.label),
        subtitle: Text(
          _error ??
              (_result == null
                  ? widget.connection.provider
                  : 'Added ${_result!.added}. Skipped ${_result!.skipped}.'),
        ),
        trailing: FilledButton(
          onPressed: _busy
              ? null
              : () async {
                  setState(() {
                    _busy = true;
                    _error = null;
                  });
                  try {
                    final result = await widget.store.sync(widget.connection.id);
                    setState(() => _result = result);
                  } catch (err) {
                    setState(() => _error = err.toString());
                  } finally {
                    setState(() => _busy = false);
                  }
                },
          child: Text(_busy ? 'Syncing' : 'Sync'),
        ),
      ),
    );
  }
}

class ChatScreen extends StatefulWidget {
  const ChatScreen({super.key, required this.store});

  final BudgetStore store;

  @override
  State<ChatScreen> createState() => _ChatScreenState();
}

class _ChatScreenState extends State<ChatScreen> {
  final _message = TextEditingController();

  @override
  void dispose() {
    _message.dispose();
    super.dispose();
  }

  @override
  Widget build(BuildContext context) {
    final store = widget.store;
    return Column(
      children: [
        Expanded(
          child: ListView(
            padding: const EdgeInsets.all(24),
            children: [
              if (store.chat.isEmpty)
                const _Empty(text: 'Ask about recurring purchases, debt, or a reasonable monthly plan.'),
              ...store.chat.map((line) {
                final mine = line.role == 'user';
                return Align(
                  alignment: mine ? Alignment.centerRight : Alignment.centerLeft,
                  child: Container(
                    margin: const EdgeInsets.only(bottom: 12),
                    padding: const EdgeInsets.all(12),
                    constraints: const BoxConstraints(maxWidth: 560),
                    decoration: BoxDecoration(
                      color: mine ? const Color(0xFFD7EBE8) : Colors.white,
                      borderRadius: BorderRadius.circular(16),
                    ),
                    child: Column(
                      crossAxisAlignment: CrossAxisAlignment.start,
                      children: [
                        Text(line.body.isEmpty ? '…' : line.body),
                        if (line.proposal != null)
                          Padding(
                            padding: const EdgeInsets.only(top: 8),
                            child: FilledButton(
                              onPressed: () => store.applyProposal(line.proposal!),
                              child: const Text('Apply this plan'),
                            ),
                          ),
                      ],
                    ),
                  ),
                );
              }),
            ],
          ),
        ),
        Padding(
          padding: const EdgeInsets.fromLTRB(24, 0, 24, 24),
          child: Row(
            children: [
              Expanded(
                child: TextField(
                  controller: _message,
                  decoration: const InputDecoration(hintText: 'Ask about your budget'),
                  onSubmitted: store.chatBusy ? null : _send,
                ),
              ),
              const SizedBox(width: 8),
              FilledButton(
                onPressed: store.chatBusy ? null : () => _send(_message.text),
                child: const Text('Send'),
              ),
            ],
          ),
        ),
      ],
    );
  }

  Future<void> _send(String value) async {
    final text = value.trim();
    if (text.isEmpty) {
      return;
    }
    _message.clear();
    await widget.store.sendChat(text);
  }
}

class SettingsScreen extends StatefulWidget {
  const SettingsScreen({super.key, required this.store});

  final BudgetStore store;

  @override
  State<SettingsScreen> createState() => _SettingsScreenState();
}

class _SettingsScreenState extends State<SettingsScreen> {
  String? _type;
  List<_RuleDraft> _rules = [];
  Map<String, bool> _carry = {};
  var _saving = false;
  var _dirty = false;

  @override
  void initState() {
    super.initState();
    widget.store.addListener(_onStore);
    _load(widget.store.fileSettings?.budgetType);
  }

  @override
  void dispose() {
    widget.store.removeListener(_onStore);
    _disposeRules(_rules);
    super.dispose();
  }

  void _onStore() {
    if (!mounted || _dirty || _saving) {
      return;
    }
    final previous = _rules;
    setState(() => _load(widget.store.fileSettings?.budgetType));
    _disposeRulesLater(previous);
  }

  void _load(String? type) {
    final saved = widget.store.fileSettings?.budgetType;
    _type = type;
    _rules = _rulesFor(type, saved);
    _carry = _carryFor(type, saved);
  }

  List<_RuleDraft> _rulesFor(String? type, String? saved) {
    if (type == 'fifty_thirty_twenty' || type == 'pay_yourself_first') {
      if (type == saved) {
        return widget.store.allocations.map(_RuleDraft.fromRule).toList();
      }
      final defaults = type == 'fifty_thirty_twenty'
          ? [
              _RuleDraft.named('Needs', 'spending', percent: '50'),
              _RuleDraft.named('Wants', 'spending', percent: '30'),
              _RuleDraft.named('Savings', 'savings', percent: '20'),
            ]
          : [_RuleDraft.named('Savings', 'savings', percent: '20')];
      for (final rule in defaults) {
        rule.categoryId = _categoryIdNamed(rule.name.text);
      }
      return defaults;
    }
    return [];
  }

  Map<String, bool> _carryFor(String? type, String? saved) {
    if (type != 'envelope') {
      return {};
    }
    return {
      for (final category in widget.store.categories.where((category) => category.kind == 'expense'))
        category.id: type == saved ? category.carryOver : true,
    };
  }

  String? _categoryIdNamed(String name) {
    final lower = name.trim().toLowerCase();
    for (final category in widget.store.categories) {
      if (category.name.toLowerCase() == lower) {
        return category.id;
      }
    }
    return null;
  }

  void _selectType(String value) {
    if (value == _type) {
      return;
    }
    final previous = _rules;
    setState(() {
      _dirty = true;
      _load(value);
    });
    _disposeRulesLater(previous);
  }

  void _disposeRules(List<_RuleDraft> rules) {
    for (final rule in rules) {
      rule.dispose();
    }
  }

  void _disposeRulesLater(List<_RuleDraft> rules) {
    WidgetsBinding.instance.addPostFrameCallback((_) {
      if (!mounted) {
        _disposeRules(rules);
        return;
      }
      _disposeRules(rules);
    });
  }

  void _addRule() {
    setState(() {
      _dirty = true;
      _rules = [
        ..._rules,
        _RuleDraft.named(
          '',
          _type == 'pay_yourself_first' ? 'savings' : 'spending',
          percent: '',
        ),
      ];
    });
  }

  void _removeRule(_RuleDraft rule) {
    final next = [..._rules]..remove(rule);
    setState(() {
      _dirty = true;
      _rules = next;
    });
    _disposeRulesLater([rule]);
  }

  Future<void> _save() async {
    final type = _type;
    if (type == null || _saving) {
      return;
    }
    final rules = <Map<String, dynamic>>[];
    if (type == 'fifty_thirty_twenty' || type == 'pay_yourself_first') {
      for (final rule in _rules) {
        final usePercent = type == 'fifty_thirty_twenty' || rule.usePercent;
        rules.add({
          'category_id': rule.categoryId,
          'name': rule.name.text,
          'role': rule.role,
          'percent_bps': usePercent ? _percentToBps(rule.percent.text) : null,
          'amount_cents': usePercent ? null : parseDollars(rule.amount.text),
          'account_ids': rule.accounts.toList(),
        });
      }
    }
    setState(() => _saving = true);
    final saved = await widget.store.saveBudgetSettings(type: type, rules: rules, carryOver: _carry);
    if (!mounted) {
      return;
    }
    final previous = _rules;
    setState(() {
      _saving = false;
      if (saved) {
        _dirty = false;
        _load(widget.store.fileSettings?.budgetType);
      }
    });
    if (saved) {
      _disposeRulesLater(previous);
    }
  }

  @override
  Widget build(BuildContext context) {
    final type = _type;
    return ListView(
      padding: const EdgeInsets.all(24),
      children: [
        Text('Budget settings', style: Theme.of(context).textTheme.titleLarge),
        const SizedBox(height: 12),
        DropdownMenu<String>(
          key: ValueKey(widget.store.fileSettings?.budgetType),
          initialSelection: type,
          label: const Text('Budget type'),
          expandedInsets: EdgeInsets.zero,
          dropdownMenuEntries: [
            for (final entry in budgetTypes.entries) DropdownMenuEntry<String>(value: entry.key, label: entry.value),
          ],
          onSelected: (value) {
            if (value != null) {
              _selectType(value);
            }
          },
        ),
        const SizedBox(height: 16),
        if (type == null)
          const Text('Choose a budget type.')
        else if (type == 'no_budget')
          const Text('This type has no plan rules.')
        else if (type == 'zero_based')
          const Text(
            'Assign this month\'s income on the Budget screen. The assigned amounts have to equal that month\'s income.',
          )
        else if (type == 'envelope') ...[
          if (_carry.isEmpty)
            const Text('Add an expense category on the Budget screen. Each one can carry a leftover into the next month.')
          else
            for (final category in widget.store.categories.where((category) => _carry.containsKey(category.id)))
              SwitchListTile(
                contentPadding: EdgeInsets.zero,
                title: Text(category.name),
                subtitle: const Text('Carry leftover into next month'),
                value: _carry[category.id] ?? false,
                onChanged: (value) => setState(() {
                  _dirty = true;
                  _carry[category.id] = value;
                }),
              ),
        ] else ...[
          Text(
            type == 'fifty_thirty_twenty'
                ? 'Percentages have to add up to 100%.'
                : 'Each set-aside is a percentage or a fixed amount.',
          ),
          const SizedBox(height: 8),
          for (final rule in _rules) _ruleCard(rule),
          Align(
            alignment: Alignment.centerLeft,
            child: TextButton.icon(
              onPressed: _addRule,
              icon: const Icon(Icons.add),
              label: Text(type == 'pay_yourself_first' ? 'Add set-aside' : 'Add rule'),
            ),
          ),
        ],
        const SizedBox(height: 16),
        Align(
          alignment: Alignment.centerLeft,
          child: FilledButton(
            onPressed: type == null || _saving ? null : _save,
            child: Text(_saving ? 'Saving' : 'Save'),
          ),
        ),
      ],
    );
  }

  Widget _ruleCard(_RuleDraft rule) {
    final type = _type;
    final roles = type == 'pay_yourself_first'
        ? const {'savings': 'Savings', 'debt_paydown': 'Debt paydown'}
        : const {'spending': 'Spending', 'savings': 'Savings'};
    final accounts = widget.store.accounts.where((account) {
      if (rule.role == 'savings') {
        return account.kind == 'savings';
      }
      if (rule.role == 'debt_paydown') {
        return account.isDebt;
      }
      return false;
    }).toList();
    return Card(
      margin: const EdgeInsets.only(bottom: 12),
      child: Padding(
        padding: const EdgeInsets.all(16),
        child: Column(
          crossAxisAlignment: CrossAxisAlignment.start,
          children: [
            Row(
              children: [
                Expanded(
                  child: TextField(
                    controller: rule.name,
                    decoration: const InputDecoration(labelText: 'Category'),
                  ),
                ),
                IconButton(
                  tooltip: 'Remove',
                  onPressed: () => _removeRule(rule),
                  icon: const Icon(Icons.delete_outline),
                ),
              ],
            ),
            const SizedBox(height: 12),
            DropdownMenu<String>(
              key: ValueKey('${identityHashCode(rule)}-${rule.role}'),
              initialSelection: roles.containsKey(rule.role) ? rule.role : roles.keys.first,
              label: const Text('Role'),
              dropdownMenuEntries: [
                for (final entry in roles.entries) DropdownMenuEntry<String>(value: entry.key, label: entry.value),
              ],
              onSelected: (value) {
                if (value == null || value == rule.role) {
                  return;
                }
                setState(() {
                  _dirty = true;
                  rule.role = value;
                  rule.accounts.clear();
                });
              },
            ),
            if (type == 'fifty_thirty_twenty') ...[
              const SizedBox(height: 12),
              TextField(
                controller: rule.percent,
                decoration: const InputDecoration(labelText: 'Percentage'),
                keyboardType: const TextInputType.numberWithOptions(decimal: true),
              ),
            ] else ...[
              RadioGroup<bool>(
                groupValue: rule.usePercent,
                onChanged: (value) {
                  if (value != null) {
                    setState(() {
                      _dirty = true;
                      rule.usePercent = value;
                    });
                  }
                },
                child: const Column(
                  children: [
                    RadioListTile<bool>(title: Text('Percentage'), value: true),
                    RadioListTile<bool>(title: Text('Fixed amount'), value: false),
                  ],
                ),
              ),
              TextField(
                controller: rule.usePercent ? rule.percent : rule.amount,
                decoration: InputDecoration(labelText: rule.usePercent ? 'Percentage' : 'Amount'),
                keyboardType: const TextInputType.numberWithOptions(decimal: true),
              ),
            ],
            if (rule.role != 'spending') ...[
              const SizedBox(height: 8),
              Text(rule.role == 'savings' ? 'Savings accounts' : 'Cards and loans'),
              if (accounts.isEmpty)
                Text(rule.role == 'savings' ? 'No savings accounts yet.' : 'No cards or loans yet.')
              else
                for (final account in accounts)
                  CheckboxListTile(
                    contentPadding: EdgeInsets.zero,
                    title: Text(account.name),
                    value: rule.accounts.contains(account.id),
                    onChanged: (value) {
                      setState(() {
                        _dirty = true;
                        if (value ?? false) {
                          rule.accounts.add(account.id);
                        } else {
                          rule.accounts.remove(account.id);
                        }
                      });
                    },
                  ),
            ],
          ],
        ),
      ),
    );
  }
}

class _RuleDraft {
  _RuleDraft({
    this.categoryId,
    required String name,
    required this.role,
    required String percent,
    required String amount,
    required this.usePercent,
    Set<String>? accounts,
  }) : name = TextEditingController(text: name),
       percent = TextEditingController(text: percent),
       amount = TextEditingController(text: amount),
       accounts = accounts ?? <String>{};

  String? categoryId;
  final TextEditingController name;
  String role;
  final TextEditingController percent;
  final TextEditingController amount;
  bool usePercent;
  final Set<String> accounts;

  factory _RuleDraft.named(String name, String role, {required String percent}) {
    return _RuleDraft(name: name, role: role, percent: percent, amount: '', usePercent: true);
  }

  factory _RuleDraft.fromRule(AllocationRule rule) {
    return _RuleDraft(
      categoryId: rule.categoryId,
      name: rule.name,
      role: rule.role,
      percent: rule.percentBps == null ? '' : _formatPercent(rule.percentBps!),
      amount: rule.amountCents == null ? '' : formatCents(rule.amountCents!),
      usePercent: rule.percentBps != null,
      accounts: rule.accountIds.toSet(),
    );
  }

  void dispose() {
    name.dispose();
    percent.dispose();
    amount.dispose();
  }
}

String _formatPercent(int bps) {
  final whole = bps ~/ 100;
  final fraction = bps % 100;
  if (fraction == 0) {
    return '$whole';
  }
  if (fraction % 10 == 0) {
    return '$whole.${fraction ~/ 10}';
  }
  return '$whole.${fraction.toString().padLeft(2, '0')}';
}

int? _percentToBps(String text) {
  final trimmed = text.trim();
  if (trimmed.isEmpty) {
    return null;
  }
  final parts = trimmed.split('.');
  if (parts.length > 2 || parts.first.isEmpty || !RegExp(r'^\d+$').hasMatch(parts.first)) {
    return null;
  }
  if (parts.length == 2 && (parts[1].isEmpty || parts[1].length > 2 || !RegExp(r'^\d+$').hasMatch(parts[1]))) {
    return null;
  }
  final whole = int.parse(parts.first);
  final fraction = parts.length == 2 ? int.parse(parts[1].padRight(2, '0')) : 0;
  return whole * 100 + fraction;
}

String? _categoryForKind(BudgetStore store, String kind) {
  if (kind != 'expense' && kind != 'income') {
    return null;
  }
  return store.categories.where((category) => category.kind == kind).map((category) => category.id).firstOrNull;
}

class _ChoiceList extends StatelessWidget {
  const _ChoiceList({required this.groupValue, required this.choices, required this.onChanged});

  final String? groupValue;
  final Map<String, String> choices;
  final ValueChanged<String> onChanged;

  @override
  Widget build(BuildContext context) {
    return RadioGroup<String>(
      groupValue: groupValue,
      onChanged: (value) {
        if (value != null) {
          onChanged(value);
        }
      },
      child: Column(
        children: [
          for (final entry in choices.entries) RadioListTile<String>(title: Text(entry.value), value: entry.key),
        ],
      ),
    );
  }
}

class _Empty extends StatelessWidget {
  const _Empty({required this.text});

  final String text;

  @override
  Widget build(BuildContext context) {
    return Padding(
      padding: const EdgeInsets.symmetric(vertical: 32),
      child: Text(text, style: Theme.of(context).textTheme.bodyLarge),
    );
  }
}
