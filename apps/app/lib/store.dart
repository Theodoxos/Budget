import 'package:flutter/foundation.dart' hide Category;
import 'package:shared_preferences/shared_preferences.dart';

import 'api.dart';
import 'models.dart';
import 'money.dart';

class BudgetStore extends ChangeNotifier {
  BudgetStore(this.api);

  final BudgetApi api;
  String period = currentPeriod();
  bool serverUp = false;
  bool loading = false;
  String? error;
  String currency = 'USD';
  FileSettings? fileSettings;
  MonthSummary? summary;
  MonthSummary? homeSummary;
  List<AllocationRule> allocations = [];
  List<Account> accounts = [];
  List<Category> categories = [];
  BudgetMonth? budget;
  List<TransactionRecord> transactions = [];
  List<RecurringRule> rules = [];
  List<BankConnection> connections = [];
  List<ChatLine> chat = [];
  String? threadId;
  bool chatBusy = false;

  static Future<BudgetStore> load() async {
    final prefs = await SharedPreferences.getInstance();
    final base = prefs.getString('baseUrl') ?? 'http://127.0.0.1:8787';
    final password = prefs.getString('password') ?? '';
    final store = BudgetStore(BudgetApi(baseUrl: base, password: password));
    store.threadId = prefs.getString('threadId');
    return store;
  }

  String get baseUrl => api.baseUrl;
  String get password => api.password;

  Future<void> saveConnection(String baseUrl, String password) async {
    api.baseUrl = baseUrl.trim().isEmpty ? 'http://127.0.0.1:8787' : baseUrl.trim();
    api.password = password;
    final prefs = await SharedPreferences.getInstance();
    await prefs.setString('baseUrl', api.baseUrl);
    await prefs.setString('password', password);
    notifyListeners();
    await refresh();
  }

  Future<void> refresh() async {
    loading = true;
    error = null;
    notifyListeners();
    try {
      serverUp = await api.health();
      fileSettings = await api.settings();
      summary = await api.summary(period);
      homeSummary = period == currentPeriod() ? summary : await api.summary(currentPeriod());
      accounts = await api.accounts();
      categories = await api.categories();
      allocations = await api.allocations();
      budget = await api.budget(period);
      currency = budget?.currency ?? 'USD';
      transactions = await api.transactions(period);
      rules = await api.recurring();
      connections = await api.connections();
    } on ApiException catch (err) {
      error = err.message;
      serverUp = false;
    } catch (err) {
      error = 'Cannot reach the server.';
      serverUp = false;
    } finally {
      loading = false;
      notifyListeners();
    }
  }

  Future<void> checkHealth() async {
    try {
      serverUp = await api.health();
      error = serverUp ? null : 'The server did not answer.';
    } catch (_) {
      serverUp = false;
      error = 'Cannot reach the server.';
    }
    notifyListeners();
  }

  Future<void> setPeriod(String next) async {
    period = next;
    notifyListeners();
    await refresh();
  }

  Future<void> setBudgetType(String type) async {
    final previous = fileSettings;
    fileSettings = _withSettings(fileSettings, budgetType: type);
    notifyListeners();
    try {
      fileSettings = await api.updateSettings({'budget_type': type});
      summary = await api.summary(period);
      categories = await api.categories();
      budget = await api.budget(period);
      error = null;
    } on ApiException catch (err) {
      fileSettings = previous;
      error = err.message;
    } catch (_) {
      fileSettings = previous;
      error = 'Cannot reach the server.';
    }
    notifyListeners();
  }

  Future<void> setBreakdown({bool? useWeek, bool? useDay}) async {
    final previous = fileSettings;
    fileSettings = _withSettings(fileSettings, useWeek: useWeek, useDay: useDay);
    notifyListeners();
    try {
      final payload = <String, dynamic>{};
      if (useWeek != null) {
        payload['use_week'] = useWeek;
      }
      if (useDay != null) {
        payload['use_day'] = useDay;
      }
      fileSettings = await api.updateSettings(payload);
      summary = await api.summary(period);
      error = null;
    } on ApiException catch (err) {
      fileSettings = previous;
      error = err.message;
    } catch (_) {
      fileSettings = previous;
      error = 'Cannot reach the server.';
    }
    notifyListeners();
  }

  FileSettings _withSettings(FileSettings? current, {String? budgetType, bool? useWeek, bool? useDay}) {
    return FileSettings(
      currency: current?.currency ?? currency,
      weekStartsOn: current?.weekStartsOn ?? 'mon',
      useWeek: useWeek ?? current?.useWeek ?? false,
      useDay: useDay ?? current?.useDay ?? false,
      financialGoal: current?.financialGoal,
      budgetType: budgetType ?? current?.budgetType,
    );
  }

  Future<bool> saveBudgetSettings({
    required String type,
    required List<Map<String, dynamic>> rules,
    required Map<String, bool> carryOver,
  }) async {
    try {
      if (fileSettings?.budgetType != type) {
        fileSettings = await api.updateSettings({'budget_type': type});
      }
      if (type == 'fifty_thirty_twenty' || type == 'pay_yourself_first') {
        final payload = <Map<String, dynamic>>[];
        for (final rule in rules) {
          final name = (rule['name'] as String).trim();
          if (name.isEmpty) {
            error = 'Each rule needs a category name.';
            notifyListeners();
            return false;
          }
          var categoryId = rule['category_id'] as String?;
          final named = _categoryNamed(name);
          if (categoryId == null && named != null) {
            categoryId = named.id;
          }
          if (categoryId == null) {
            categoryId = (await api.createCategory(name: name, kind: 'expense')).id;
          } else {
            final current = _categoryById(categoryId);
            if (current != null && current.name != name) {
              await api.updateCategory(categoryId, {'name': name});
            }
          }
          payload.add({
            'category_id': categoryId,
            'role': rule['role'],
            'percent_bps': rule['percent_bps'],
            'amount_cents': rule['amount_cents'],
            'account_ids': rule['role'] == 'spending' ? <String>[] : rule['account_ids'],
          });
        }
        allocations = await api.replaceAllocations(payload);
      }
      if (type == 'envelope') {
        for (final entry in carryOver.entries) {
          await api.updateCategory(entry.key, {'carry_over': entry.value});
        }
      }
      await refresh();
      return true;
    } on ApiException catch (err) {
      error = err.message;
      notifyListeners();
      return false;
    } catch (_) {
      error = 'Cannot reach the server.';
      notifyListeners();
      return false;
    }
  }

  Category? _categoryNamed(String name) {
    final lower = name.toLowerCase();
    for (final category in categories) {
      if (category.name.toLowerCase() == lower) {
        return category;
      }
    }
    return null;
  }

  Category? _categoryById(String id) {
    for (final category in categories) {
      if (category.id == id) {
        return category;
      }
    }
    return null;
  }

  Future<void> addAccount(String name, String kind, int opening) async {
    await api.createAccount(name: name, kind: kind, openingBalanceCents: opening);
    await refresh();
  }

  Future<void> addCategory(String name, String kind) async {
    try {
      await api.createCategory(name: name, kind: kind);
      await refresh();
    } on ApiException catch (err) {
      error = err.message;
      notifyListeners();
    } catch (_) {
      error = 'Cannot reach the server.';
      notifyListeners();
    }
  }

  Future<void> savePlans(Map<String, int> plans) async {
    final lines = plans.entries
        .map((entry) => {'category_id': entry.key, 'planned_cents': entry.value})
        .toList();
    budget = await api.saveBudget(period, lines);
    notifyListeners();
  }

  Future<void> addTransaction(Map<String, dynamic> payload) async {
    try {
      await api.createTransaction(payload);
      await refresh();
    } on ApiException catch (err) {
      error = err.message;
      notifyListeners();
    } catch (_) {
      error = 'Cannot reach the server.';
      notifyListeners();
    }
  }

  Future<void> removeTransaction(String id) async {
    await api.deleteTransaction(id);
    await refresh();
  }

  Future<void> addRecurring(Map<String, dynamic> payload) async {
    await api.createRecurring(payload);
    await refresh();
  }

  Future<ImportResult> importCsv(String csv) async {
    final result = await api.importCsv(csv);
    await refresh();
    return result;
  }

  Future<void> addSimplefin(String label, String accessUrl) async {
    await api.createSimplefin(label: label, accessUrl: accessUrl);
    await refresh();
  }

  Future<void> addGocardless(String label, String secretId, String secretKey, String requisitionId) async {
    await api.createGocardless(
      label: label,
      secretId: secretId,
      secretKey: secretKey,
      requisitionId: requisitionId,
    );
    await refresh();
  }

  Future<ImportResult> sync(String id) async {
    final result = await api.syncConnection(id);
    await refresh();
    return result;
  }

  Future<void> sendChat(String message) async {
    chatBusy = true;
    chat = [...chat, ChatLine(role: 'user', body: message)];
    final index = chat.length;
    chat = [...chat, ChatLine(role: 'assistant', body: '')];
    notifyListeners();
    try {
      await for (final event in api.chat(message: message, threadId: threadId)) {
        if (event['thread_id'] is String) {
          threadId = event['thread_id'] as String;
          final prefs = await SharedPreferences.getInstance();
          await prefs.setString('threadId', threadId!);
        }
        final delta = event['delta'];
        if (delta is String && delta.isNotEmpty) {
          final current = chat[index];
          chat[index] = ChatLine(role: current.role, body: current.body + delta, proposal: current.proposal);
        }
        if (event['proposal'] is Map) {
          final current = chat[index];
          chat[index] = ChatLine(
            role: current.role,
            body: current.body,
            proposal: Map<String, dynamic>.from(event['proposal'] as Map),
          );
        }
        notifyListeners();
      }
    } on ApiException catch (err) {
      final current = chat[index];
      chat[index] = ChatLine(role: 'assistant', body: err.message, proposal: current.proposal);
    } catch (_) {
      chat[index] = ChatLine(role: 'assistant', body: 'The assistant is unavailable.');
    } finally {
      chatBusy = false;
      notifyListeners();
    }
  }

  Future<void> applyProposal(Map<String, dynamic> proposal) async {
    final period = proposal['period'] as String? ?? this.period;
    final lines = (proposal['lines'] as List<dynamic>? ?? [])
        .map((item) => Map<String, dynamic>.from(item as Map))
        .toList();
    budget = await api.saveBudget(period, lines);
    this.period = period;
    notifyListeners();
    await refresh();
  }

  String nameForAccount(String id) {
    for (final account in accounts) {
      if (account.id == id) {
        return account.name;
      }
    }
    return 'Account';
  }

  String nameForCategory(String? id) {
    if (id == null) {
      return 'Uncategorized';
    }
    for (final category in categories) {
      if (category.id == id) {
        return category.name;
      }
    }
    return 'Category';
  }
}
