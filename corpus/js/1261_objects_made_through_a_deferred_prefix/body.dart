String repeated(int n) {
  final out = StringBuffer();
  for (int i = 0; i < n; i++) {
    out.write('m');
  }
  return '$out';
}

extension type Meters(int v) {
  String show() => repeated(v);
  static Meters half(int v) => Meters(v ~/ 2);
}

// Only the argument of a part takes the branch.
String run([int? extra]) {
  if (extra != null) {
    final m = extra as Meters;
    final halves = [4, 6].map(Meters.half);
    return '${m.show()} ${Meters.half(2).show()} ${halves.map((h) => h.show())}';
  }
  return 'plain';
}
