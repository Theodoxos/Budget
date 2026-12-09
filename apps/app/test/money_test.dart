import 'package:flutter_test/flutter_test.dart';

import 'package:budget_app/money.dart';

void main() {
  test('formats and parses minor units', () {
    expect(formatCents(1234), '12.34');
    expect(formatCents(-50), '-0.50');
    expect(parseDollars('12.34'), 1234);
    expect(parseDollars('-0.1'), -10);
    expect(shiftPeriod('2026-12', 1), '2027-01');
  });
}
