import 'package:flutter/widgets.dart';

import 'app.dart';
import 'store.dart';

Future<void> main() async {
  WidgetsFlutterBinding.ensureInitialized();
  final store = await BudgetStore.load();
  runApp(BudgetApp(store: store));
}
