// diverge-ddc: the JavaScript `Set` and `Map` behind the collections of dartdevc find a `NaN`
// prod-follows-vm: as in dart2js, whose 3.6.2 throws on `values` with a `NaN` key (UP110)
// `NaN == NaN` is false, so a set keeps every `NaN` added and a map every `NaN` key, and neither
// finds one.
void set<T>(String name, Set<T> s, T nan, T half, T other) {
  final added = [for (var i = 0; i < 2; i++) s.add(nan)];
  added.addAll([s.add(half), s.add(half), s.add(other)]);
  print('$name $added ${s.length} $s ${s.contains(double.nan)} ${s.lookup(double.nan)} '
      '${s.remove(double.nan)} ${s.contains(0.5)} ${s.toList().length}');
  s.addAll([nan, half]);
  print('${s.length} ${s.toSet().length} ${s.union({nan}).length} '
      '${s.where((x) => x is double && x.isNaN).length}');
  s.clear();
  print('$s ${s.length}');
}

void map(String name, Map<Object?, int> m) {
  m[double.nan] = 1;
  m[double.nan] = 2;
  m[0.5] = 3;
  m[0.5] = 4;
  m.addAll({double.nan: 5, 'a': 6});
  print('$name $m ${m.length} ${m[double.nan]} ${m.containsKey(double.nan)} ${m.remove(double.nan)}');
  print('${m.putIfAbsent(double.nan, () => 7)} ${m.length} ${m.keys.toList()} ${m.values.toList()}');
  var seen = 0;
  m.forEach((k, v) {
    if (k is double && k.isNaN) seen += v;
  });
  print(seen);
}

void main() {
  set('double', <double?>{}, double.nan, 0.5, 2.5);
  set('num', <num?>{}, double.nan, 0.5, 3);
  set('Object?', <Object?>{}, double.nan, 0.5, 'a');
  set('dynamic', <dynamic>{}, double.nan, 0.5, true);
  map('Object?', <Object?, int>{});
  map('dynamic', <dynamic, int>{});
  print({double.nan, double.nan}.length);
  print({double.nan: 1, double.nan: 2}.length);
  print([double.nan, double.nan, 1.5, 1.5].toSet().length);
  final s = <Object?>{double.nan};
  try {
    for (final x in s) {
      if (s.length < 3) s.add(x);
    }
  } on ConcurrentModificationError {
    print('changed while iterated');
  }
  print(s);
}
