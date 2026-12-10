import 'package:material_ui/material_ui.dart';

import 'screens.dart';
import 'store.dart';
import 'theme.dart';

class BudgetApp extends StatefulWidget {
  const BudgetApp({super.key, required this.store});

  final BudgetStore store;

  @override
  State<BudgetApp> createState() => _BudgetAppState();
}

class _BudgetAppState extends State<BudgetApp> {
  int _index = 0;

  @override
  void initState() {
    super.initState();
    widget.store.addListener(_onStore);
    widget.store.refresh();
  }

  @override
  void dispose() {
    widget.store.removeListener(_onStore);
    super.dispose();
  }

  void _onStore() => setState(() {});

  @override
  Widget build(BuildContext context) {
    final store = widget.store;
    final pages = [
      DashboardScreen(store: store),
      BudgetScreen(store: store),
      AccountsScreen(store: store),
      ActivityScreen(store: store),
      ImportScreen(store: store),
      BanksScreen(store: store),
      ChatScreen(store: store),
      SettingsScreen(store: store),
    ];
    const labels = ['Dashboard', 'Budget', 'Accounts', 'Activity', 'Import', 'Banks', 'Assistant', 'Settings'];
    const icons = [
      Icons.dashboard_outlined,
      Icons.calendar_month,
      Icons.account_balance_wallet,
      Icons.receipt_long,
      Icons.upload_file,
      Icons.account_balance,
      Icons.chat_bubble_outline,
      Icons.tune,
    ];
    return MaterialApp(
      title: 'Budget',
      theme: budgetTheme(),
      home: Scaffold(
        appBar: AppBar(
          title: const Text('Budget'),
          actions: [
            Padding(
              padding: const EdgeInsets.symmetric(vertical: 12),
              child: Text(store.serverUp ? 'Server up' : 'Server down'),
            ),
            IconButton(
              tooltip: 'Check server',
              onPressed: store.checkHealth,
              icon: const Icon(Icons.wifi_tethering),
            ),
            IconButton(
              tooltip: 'Server settings',
              onPressed: () => _settings(context),
              icon: const Icon(Icons.settings),
            ),
            const SizedBox(width: 8),
          ],
        ),
        body: Column(
          children: [
            if (store.error != null)
              MaterialBanner(
                content: Text(store.error!),
                actions: [
                  TextButton(onPressed: store.refresh, child: const Text('Retry')),
                ],
              ),
            Expanded(
              child: LayoutBuilder(
                builder: (context, constraints) {
                  final wide = constraints.maxWidth >= 900;
                  final page = store.loading && store.accounts.isEmpty && store.budget == null
                      ? const Center(child: CircularProgressIndicator())
                      : pages[_index];
                  if (!wide) {
                    return page;
                  }
                  return Row(
                    children: [
                      NavigationRail(
                        selectedIndex: _index,
                        onDestinationSelected: (value) => setState(() => _index = value),
                        labelType: NavigationRailLabelType.all,
                        destinations: [
                          for (var i = 0; i < labels.length; i++)
                            NavigationRailDestination(
                              icon: Icon(icons[i]),
                              label: Text(labels[i]),
                            ),
                        ],
                      ),
                      const VerticalDivider(width: 1),
                      Expanded(child: page),
                    ],
                  );
                },
              ),
            ),
          ],
        ),
        bottomNavigationBar: LayoutBuilder(
          builder: (context, constraints) {
            if (MediaQuery.sizeOf(context).width >= 900) {
              return const SizedBox.shrink();
            }
            return NavigationBar(
              selectedIndex: _index,
              onDestinationSelected: (value) => setState(() => _index = value),
              destinations: [
                for (var i = 0; i < labels.length; i++)
                  NavigationDestination(icon: Icon(icons[i]), label: labels[i]),
              ],
            );
          },
        ),
      ),
    );
  }

  Future<void> _settings(BuildContext context) async {
    final base = TextEditingController(text: widget.store.baseUrl);
    final password = TextEditingController(text: widget.store.password);
    final saved = await showDialog<bool>(
      context: context,
      builder: (context) => AlertDialog(
        title: const Text('Server'),
        content: Column(
          mainAxisSize: MainAxisSize.min,
          children: [
            TextField(controller: base, decoration: const InputDecoration(labelText: 'Base URL')),
            const SizedBox(height: 12),
            TextField(
              controller: password,
              obscureText: true,
              decoration: const InputDecoration(labelText: 'Password'),
            ),
          ],
        ),
        actions: [
          TextButton(onPressed: () => Navigator.pop(context, false), child: const Text('Cancel')),
          FilledButton(onPressed: () => Navigator.pop(context, true), child: const Text('Save')),
        ],
      ),
    );
    if (saved == true) {
      await widget.store.saveConnection(base.text, password.text);
    }
    base.dispose();
    password.dispose();
  }
}
