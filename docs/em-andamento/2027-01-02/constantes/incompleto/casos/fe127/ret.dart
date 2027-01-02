extension X on String {
  void operator <(Object o) {}
  int operator >(Object o) => 1;
  dynamic operator <=(Object o) => o == 1 ? true : 'no';
  Object? operator >=(Object o) => o == 1 ? false : null;
}
String run(bool Function() f) {
  try {
    return '${f()}';
  } on TypeError {
    return 'TypeError';
  } catch (e) {
    return 'other';
  }
}
void main() {
  final Object a = 'a';
  const s = 'a';
  print(run(() { if (s case < 1) return true; return false; }));
  print(run(() { if (s case > 1) return true; return false; }));
  print(run(() { if (s case <= 1) return true; return false; }));
  print(run(() { if (s case <= 2) return true; return false; }));
  print(run(() { if (s case >= 1) return true; return false; }));
  print(run(() { if (s case >= 2) return true; return false; }));
  print(a);
}
