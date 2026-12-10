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
  Category({
    required this.id,
    required this.name,
    required this.kind,
    this.budgetCategoryId,
    this.hidden = false,
    this.carryOver = false,
  });

  final String id;
  final String name;
  final String kind;
  final String? budgetCategoryId;
  final bool hidden;
  final bool carryOver;

  factory Category.fromJson(Map<String, dynamic> json) {
    return Category(
      id: json['id'] as String,
      name: json['name'] as String,
      kind: json['kind'] as String,
      budgetCategoryId: json['budget_category_id'] as String?,
      hidden: json['hidden'] as bool? ?? false,
      carryOver: json['carry_over'] as bool? ?? false,
    );
  }
}

class AllocationRule {
  AllocationRule({
    required this.id,
    required this.categoryId,
    required this.name,
    required this.role,
    required this.percentBps,
    required this.amountCents,
    required this.accountIds,
  });

  final String id;
  final String categoryId;
  final String name;
  final String role;
  final int? percentBps;
  final int? amountCents;
  final List<String> accountIds;

  factory AllocationRule.fromJson(Map<String, dynamic> json) {
    return AllocationRule(
      id: json['id'] as String,
      categoryId: json['category_id'] as String,
      name: json['name'] as String,
      role: json['role'] as String,
      percentBps: json['percent_bps'] as int?,
      amountCents: json['amount_cents'] as int?,
      accountIds: (json['account_ids'] as List<dynamic>? ?? []).map((item) => item as String).toList(),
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

class FileSettings {
  FileSettings({
    required this.currency,
    required this.weekStartsOn,
    required this.useWeek,
    required this.useDay,
    required this.financialGoal,
    required this.budgetType,
  });

  final String currency;
  final String weekStartsOn;
  final bool useWeek;
  final bool useDay;
  final String? financialGoal;
  final String? budgetType;

  factory FileSettings.fromJson(Map<String, dynamic> json) {
    return FileSettings(
      currency: json['currency'] as String? ?? 'USD',
      weekStartsOn: json['week_starts_on'] as String? ?? 'mon',
      useWeek: json['use_week'] as bool? ?? false,
      useDay: json['use_day'] as bool? ?? false,
      financialGoal: json['financial_goal'] as String?,
      budgetType: json['budget_type'] as String?,
    );
  }
}

class MonthSummary {
  MonthSummary({
    required this.period,
    required this.currency,
    required this.budgetType,
    required this.incomeCents,
    required this.outflowsCents,
    required this.moneyInCents,
    required this.moneyOutCents,
    required this.differenceCents,
    required this.assetsCents,
    required this.liabilitiesCents,
    required this.netCents,
    required this.rules,
    required this.envelopes,
    required this.days,
    required this.weeks,
    required this.uncategorized,
    required this.assignment,
  });

  final String period;
  final String currency;
  final String? budgetType;
  final int incomeCents;
  final int outflowsCents;
  final int moneyInCents;
  final int moneyOutCents;
  final int differenceCents;
  final int assetsCents;
  final int liabilitiesCents;
  final int netCents;
  final List<SummaryRule> rules;
  final List<EnvelopeLine> envelopes;
  final List<ShareGroup> days;
  final List<ShareGroup> weeks;
  final List<TransactionRecord> uncategorized;
  final AssignmentCheck? assignment;

  factory MonthSummary.fromJson(Map<String, dynamic> json) {
    return MonthSummary(
      period: json['period'] as String,
      currency: json['currency'] as String? ?? 'USD',
      budgetType: json['budget_type'] as String?,
      incomeCents: json['income_cents'] as int? ?? 0,
      outflowsCents: json['outflows_cents'] as int? ?? 0,
      moneyInCents: json['money_in_cents'] as int? ?? 0,
      moneyOutCents: json['money_out_cents'] as int? ?? 0,
      differenceCents: json['difference_cents'] as int? ?? 0,
      assetsCents: json['assets_cents'] as int? ?? 0,
      liabilitiesCents: json['liabilities_cents'] as int? ?? 0,
      netCents: json['net_cents'] as int? ?? 0,
      rules: (json['rules'] as List<dynamic>? ?? [])
          .map((item) => SummaryRule.fromJson(item as Map<String, dynamic>))
          .toList(),
      envelopes: (json['envelopes'] as List<dynamic>? ?? [])
          .map((item) => EnvelopeLine.fromJson(item as Map<String, dynamic>))
          .toList(),
      days: (json['days'] as List<dynamic>? ?? [])
          .map((item) => ShareGroup.fromJson(item as Map<String, dynamic>, weeks: false))
          .toList(),
      weeks: (json['weeks'] as List<dynamic>? ?? [])
          .map((item) => ShareGroup.fromJson(item as Map<String, dynamic>, weeks: true))
          .toList(),
      uncategorized: (json['uncategorized'] as List<dynamic>? ?? [])
          .map((item) => TransactionRecord.fromJson(item as Map<String, dynamic>))
          .toList(),
      assignment: json['assignment'] is Map
          ? AssignmentCheck.fromJson(Map<String, dynamic>.from(json['assignment'] as Map))
          : null,
    );
  }
}

class SummaryRule {
  SummaryRule({
    required this.categoryId,
    required this.name,
    required this.role,
    required this.plannedCents,
    required this.actualCents,
    required this.checked,
    required this.met,
    required this.differenceCents,
  });

  final String categoryId;
  final String name;
  final String role;
  final int plannedCents;
  final int actualCents;
  final bool checked;
  final bool met;
  final int differenceCents;

  factory SummaryRule.fromJson(Map<String, dynamic> json) {
    return SummaryRule(
      categoryId: json['category_id'] as String? ?? '',
      name: json['name'] as String? ?? '',
      role: json['role'] as String? ?? '',
      plannedCents: json['planned_cents'] as int? ?? 0,
      actualCents: json['actual_cents'] as int? ?? 0,
      checked: json['checked'] as bool? ?? false,
      met: json['met'] as bool? ?? false,
      differenceCents: json['difference_cents'] as int? ?? 0,
    );
  }
}

class EnvelopeLine {
  EnvelopeLine({
    required this.categoryId,
    required this.name,
    required this.lastMonthCents,
    required this.thisMonthCents,
    required this.totalCents,
  });

  final String categoryId;
  final String name;
  final int lastMonthCents;
  final int thisMonthCents;
  final int totalCents;

  factory EnvelopeLine.fromJson(Map<String, dynamic> json) {
    return EnvelopeLine(
      categoryId: json['category_id'] as String? ?? '',
      name: json['name'] as String? ?? '',
      lastMonthCents: json['last_month_cents'] as int? ?? 0,
      thisMonthCents: json['this_month_cents'] as int? ?? 0,
      totalCents: json['total_cents'] as int? ?? 0,
    );
  }
}

class SharePoint {
  SharePoint({required this.label, required this.plannedCents});

  final String label;
  final int plannedCents;
}

class ShareGroup {
  ShareGroup({required this.categoryId, required this.name, required this.points});

  final String categoryId;
  final String name;
  final List<SharePoint> points;

  factory ShareGroup.fromJson(Map<String, dynamic> json, {required bool weeks}) {
    final raw = (json[weeks ? 'weeks' : 'days'] as List<dynamic>? ?? []);
    return ShareGroup(
      categoryId: json['category_id'] as String? ?? '',
      name: json['name'] as String? ?? '',
      points: raw.map((item) {
        final map = item as Map<String, dynamic>;
        final label = weeks ? '${map['start']} – ${map['end']}' : map['date'] as String? ?? '';
        return SharePoint(label: label, plannedCents: map['planned_cents'] as int? ?? 0);
      }).toList(),
    );
  }
}

class AssignmentCheck {
  AssignmentCheck({
    required this.assignedCents,
    required this.incomeCents,
    required this.met,
    required this.differenceCents,
  });

  final int assignedCents;
  final int incomeCents;
  final bool met;
  final int differenceCents;

  factory AssignmentCheck.fromJson(Map<String, dynamic> json) {
    return AssignmentCheck(
      assignedCents: json['assigned_cents'] as int? ?? 0,
      incomeCents: json['income_cents'] as int? ?? 0,
      met: json['met'] as bool? ?? false,
      differenceCents: json['difference_cents'] as int? ?? 0,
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
