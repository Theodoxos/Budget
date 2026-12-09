class Account {
  Account({
    required this.id,
    required this.name,
    required this.kind,
    required this.openingBalanceCents,
    required this.balanceCents,
  });

  final String id;
  final String name;
  final String kind;
  final int openingBalanceCents;
  final int balanceCents;

  factory Account.fromJson(Map<String, dynamic> json) {
    return Account(
      id: json['id'] as String,
      name: json['name'] as String,
      kind: json['kind'] as String,
      openingBalanceCents: json['opening_balance_cents'] as int,
      balanceCents: json['balance_cents'] as int,
    );
  }

  bool get isDebt => kind == 'credit' || kind == 'loan';
}

class Category {
  Category({required this.id, required this.name, required this.kind});

  final String id;
  final String name;
  final String kind;

  factory Category.fromJson(Map<String, dynamic> json) {
    return Category(
      id: json['id'] as String,
      name: json['name'] as String,
      kind: json['kind'] as String,
    );
  }
}

class BudgetLine {
  BudgetLine({
    required this.categoryId,
    required this.name,
    required this.kind,
    required this.plannedCents,
    required this.actualCents,
  });

  final String categoryId;
  final String name;
  final String kind;
  final int plannedCents;
  final int actualCents;

  int get remainingCents => plannedCents - actualCents;

  factory BudgetLine.fromJson(Map<String, dynamic> json) {
    return BudgetLine(
      categoryId: json['category_id'] as String,
      name: json['name'] as String,
      kind: json['kind'] as String,
      plannedCents: json['planned_cents'] as int,
      actualCents: json['actual_cents'] as int,
    );
  }
}

class BudgetMonth {
  BudgetMonth({required this.period, required this.currency, required this.lines});

  final String period;
  final String currency;
  final List<BudgetLine> lines;

  factory BudgetMonth.fromJson(Map<String, dynamic> json) {
    return BudgetMonth(
      period: json['period'] as String,
      currency: json['currency'] as String,
      lines: (json['lines'] as List<dynamic>)
          .map((item) => BudgetLine.fromJson(item as Map<String, dynamic>))
          .toList(),
    );
  }
}

class TransactionRecord {
  TransactionRecord({
    required this.id,
    required this.accountId,
    required this.postedOn,
    required this.payee,
    required this.amountCents,
    required this.kind,
    required this.categoryId,
    required this.counterpartyAccountId,
    required this.note,
  });

  final String id;
  final String accountId;
  final String postedOn;
  final String payee;
  final int amountCents;
  final String kind;
  final String? categoryId;
  final String? counterpartyAccountId;
  final String note;

  factory TransactionRecord.fromJson(Map<String, dynamic> json) {
    return TransactionRecord(
      id: json['id'] as String,
      accountId: json['account_id'] as String,
      postedOn: json['posted_on'] as String,
      payee: json['payee'] as String,
      amountCents: json['amount_cents'] as int,
      kind: json['kind'] as String,
      categoryId: json['category_id'] as String?,
      counterpartyAccountId: json['counterparty_account_id'] as String?,
      note: json['note'] as String? ?? '',
    );
  }
}

class RecurringRule {
  RecurringRule({
    required this.id,
    required this.payee,
    required this.accountId,
    required this.amountCents,
    required this.kind,
    required this.cadence,
    required this.nextOn,
    required this.active,
  });

  final String id;
  final String payee;
  final String accountId;
  final int amountCents;
  final String kind;
  final String cadence;
  final String nextOn;
  final bool active;

  factory RecurringRule.fromJson(Map<String, dynamic> json) {
    return RecurringRule(
      id: json['id'] as String,
      payee: json['payee'] as String,
      accountId: json['account_id'] as String,
      amountCents: json['amount_cents'] as int,
      kind: json['kind'] as String,
      cadence: json['cadence'] as String,
      nextOn: json['next_on'] as String,
      active: json['active'] as bool,
    );
  }
}

class ImportResult {
  ImportResult({required this.added, required this.skipped, required this.errors});

  final int added;
  final int skipped;
  final List<String> errors;

  factory ImportResult.fromJson(Map<String, dynamic> json) {
    return ImportResult(
      added: json['added'] as int,
      skipped: json['skipped'] as int,
      errors: (json['errors'] as List<dynamic>? ?? []).map((item) => item.toString()).toList(),
    );
  }
}

class BankConnection {
  BankConnection({required this.id, required this.provider, required this.label});

  final String id;
  final String provider;
  final String label;

  factory BankConnection.fromJson(Map<String, dynamic> json) {
    return BankConnection(
      id: json['id'] as String,
      provider: json['provider'] as String,
      label: json['label'] as String,
    );
  }
}

class ChatLine {
  ChatLine({required this.role, required this.body, this.proposal});

  final String role;
  final String body;
  final Map<String, dynamic>? proposal;
}

class BudgetProposal {
  BudgetProposal({required this.period, required this.lines});

  final String period;
  final List<Map<String, dynamic>> lines;

  factory BudgetProposal.fromJson(Map<String, dynamic> json) {
    return BudgetProposal(
      period: json['period'] as String? ?? '',
      lines: (json['lines'] as List<dynamic>? ?? [])
          .map((item) => Map<String, dynamic>.from(item as Map))
          .toList(),
    );
  }
}
