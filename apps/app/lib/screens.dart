import 'package:file_picker/file_picker.dart';
import 'package:material_ui/material_ui.dart';

import 'models.dart';
import 'money.dart';
import 'store.dart';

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
              DropdownButtonFormField<String>(
                initialValue: kind,
                decoration: const InputDecoration(labelText: 'Kind'),
                items: const [
                  DropdownMenuItem(value: 'expense', child: Text('Expense')),
                  DropdownMenuItem(value: 'income', child: Text('Income')),
                ],
                onChanged: (value) => setLocal(() => kind = value ?? 'expense'),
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
                DropdownButtonFormField<String>(
                  initialValue: kind,
                  items: const [
                    DropdownMenuItem(value: 'expense', child: Text('Expense')),
                    DropdownMenuItem(value: 'income', child: Text('Income')),
                    DropdownMenuItem(value: 'transfer', child: Text('Transfer')),
                    DropdownMenuItem(value: 'debt_payment', child: Text('Debt payment')),
                  ],
                  onChanged: (value) => setLocal(() => kind = value ?? 'expense'),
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
                  DropdownButtonFormField<String>(
                    initialValue: categoryId,
                    decoration: const InputDecoration(labelText: 'Category'),
                    items: store.categories
                        .where((category) => category.kind == kind)
                        .map((category) => DropdownMenuItem(value: category.id, child: Text(category.name)))
                        .toList(),
                    onChanged: (value) => setLocal(() => categoryId = value),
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
    if (saved == true && payee.text.trim().isNotEmpty && cents != null && cents > 0) {
      await store.addTransaction({
        'account_id': accountId,
        'posted_on': date,
        'payee': payee.text.trim(),
        'amount_cents': cents,
        'kind': kind,
        'category_id': kind == 'expense' || kind == 'income' ? categoryId : null,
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
