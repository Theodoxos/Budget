import 'package:material_ui/material_ui.dart';

ThemeData budgetTheme() {
  const ink = Color(0xFF1B2430);
  const paper = Color(0xFFF4F0E7);
  const accent = Color(0xFF0E6B66);
  const card = Color(0xFFFFFCF7);
  final scheme = ColorScheme.fromSeed(
    seedColor: accent,
    brightness: Brightness.light,
  ).copyWith(
    primary: accent,
    onPrimary: Colors.white,
    surface: card,
    onSurface: ink,
  );
  return ThemeData(
    useMaterial3: true,
    colorScheme: scheme,
    scaffoldBackgroundColor: paper,
    appBarTheme: const AppBarTheme(
      backgroundColor: paper,
      foregroundColor: ink,
      elevation: 0,
      centerTitle: false,
    ),
    cardTheme: const CardThemeData(
      color: card,
      elevation: 0,
      shape: RoundedRectangleBorder(
        borderRadius: BorderRadius.all(Radius.circular(16)),
        side: BorderSide(color: Color(0xFFE2D9CB)),
      ),
    ),
    inputDecorationTheme: const InputDecorationTheme(
      filled: true,
      fillColor: card,
      border: OutlineInputBorder(borderRadius: BorderRadius.all(Radius.circular(12))),
    ),
    navigationRailTheme: const NavigationRailThemeData(
      backgroundColor: paper,
      indicatorColor: Color(0xFFD7EBE8),
    ),
  );
}
