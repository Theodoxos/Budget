String formatCents(int cents) {
  final negative = cents < 0;
  final absolute = cents.abs();
  final whole = absolute ~/ 100;
  final fraction = (absolute % 100).toString().padLeft(2, '0');
  final body = '$whole.$fraction';
  return negative ? '-$body' : body;
}

int? parseDollars(String value) {
  final text = value.trim();
  if (text.isEmpty) {
    return null;
  }
  var negative = false;
  var digits = text;
  if (digits.startsWith('-')) {
    negative = true;
    digits = digits.substring(1);
  } else if (digits.startsWith('+')) {
    digits = digits.substring(1);
  }
  final parts = digits.split('.');
  if (parts.length > 2 || parts.first.isEmpty) {
    return null;
  }
  if (!RegExp(r'^\d+$').hasMatch(parts.first)) {
    return null;
  }
  if (parts.length == 2 && (parts[1].isEmpty || parts[1].length > 2 || !RegExp(r'^\d+$').hasMatch(parts[1]))) {
    return null;
  }
  final fraction = (parts.length == 2 ? parts[1] : '').padRight(2, '0');
  final cents = int.tryParse('${parts.first}$fraction');
  if (cents == null) {
    return null;
  }
  return negative ? -cents : cents;
}

String currentPeriod() {
  final now = DateTime.now();
  final month = now.month.toString().padLeft(2, '0');
  return '${now.year}-$month';
}

String shiftPeriod(String period, int delta) {
  final parts = period.split('-');
  var year = int.parse(parts[0]);
  var month = int.parse(parts[1]) + delta;
  while (month < 1) {
    month += 12;
    year -= 1;
  }
  while (month > 12) {
    month -= 12;
    year += 1;
  }
  return '$year-${month.toString().padLeft(2, '0')}';
}

String todayIso() {
  final now = DateTime.now();
  final month = now.month.toString().padLeft(2, '0');
  final day = now.day.toString().padLeft(2, '0');
  return '${now.year}-$month-$day';
}
