// ddc-wrong: dartdevc 3.6.2 and 3.14.5 keep one NaN where a set or map whose equality is == keeps each one, and lose the NaN keys that another equality tells apart (UP235); the VM is right. dart2js is right too, except that the values of a HashMap with a NaN key throw (UP234), and in 3.6.2 those of a LinkedHashMap (UP110).
import 'dart:collection';

// NaN == NaN is false: a set or map whose equality is == keeps each NaN added
// and finds none, as the VM and dart2js do, also with an equality of its own.

bool same(double a, double b) => a == b;
int zero(double a) => 0;

// An equality under which every NaN is one value.
bool nanIsNan(double a, double b) => a == b || a.isNaN && b.isNaN;
int nanHash(double a) => a.isNaN ? 7 : a.hashCode;

// An equality under which 1.0 finds a NaN (not an equivalence, but fixed).
bool oneFindsNan(double a, double b) => a == b || a.isNaN && b == 1.0 || b.isNaN && a == 1.0;

void sets(String name, Set<double> s, bool linked) {
  s..add(double.nan)..add(double.nan);
  if (linked) s.add(1.5);
  final seen = <String>[];
  for (final x in s) {
    seen.add('$x');
  }
  print('$name ${s.length} ${s.toList()} $seen ${s.contains(double.nan)} ${s.lookup(double.nan)} '
      '${s.remove(double.nan)} ${s.length} ${s.where((x) => x.isNaN).length} ${s.toSet().length}');
}

void maps(String name, Map<double, int> m, bool linked) {
  m[double.nan] = 1;
  m[double.nan] = 2;
  m.putIfAbsent(double.nan, () => 3);
  if (linked) m[1.5] = 4;
  final seen = <String>[];
  m.forEach((k, v) => seen.add('$k=$v'));
  // The order of a HashMap is its own.
  if (!linked) seen.sort();
  final values = m.values.toList();
  if (!linked) values.sort();
  print('$name ${m.length} ${m.keys.toList()} $values $seen '
      '${m[double.nan]} '
      '${m.containsKey(double.nan)} ${m.remove(double.nan)} ${m.length} ${Map.of(m).length}');
}

void main() {
  sets('LinkedHashSet', LinkedHashSet<double>(equals: same, hashCode: zero), true);
  sets('HashSet', HashSet<double>(equals: same, hashCode: zero), false);
  maps('LinkedHashMap', LinkedHashMap<double, int>(equals: same, hashCode: zero), true);
  maps('HashMap', HashMap<double, int>(equals: same, hashCode: zero), false);

  final s = LinkedHashSet<double>(equals: nanIsNan, hashCode: nanHash)
    ..add(double.nan)
    ..add(double.nan);
  final m = LinkedHashMap<double, int>(equals: nanIsNan, hashCode: nanHash);
  m[double.nan] = 1;
  m[double.nan] = 2;
  m.update(double.nan, (v) => v * 10);
  print('one NaN ${s.length} ${s.toList()} ${s.contains(double.nan)} ${s.lookup(double.nan)} '
      '${m.length} ${m.keys.toList()} ${m.values.toList()} ${m[double.nan]} ${m.remove(double.nan)} ${m.length}');

  final o = LinkedHashMap<double, int>(equals: oneFindsNan, hashCode: zero);
  o[double.nan] = 1;
  o[double.nan] = 2;
  o[1.0] = 10;
  print('found by 1.0 ${o.length} ${o.keys.toList()} ${o.values.toList()} ${o[1.0]}');
  print('${o.remove(1.0)} ${o.keys.toList()} ${o.values.toList()} ${o[1.0]}');
  o[1.0] = 20;
  print('${o.keys.toList()} ${o.values.toList()} ${o.remove(1.0)} ${o.keys.toList()} ${o.values.toList()}');
  final t = LinkedHashSet<double>(equals: oneFindsNan, hashCode: zero)
    ..add(double.nan)
    ..add(double.nan)
    ..add(2.5);
  print('set found by 1.0 ${t.length} ${t.contains(1.0)} ${t.lookup(1.0)} ${t.remove(1.0)} ${t.toList()} '
      '${t.remove(1.0)} ${t.toList()} ${t.remove(1.0)} ${t.toList()}');
}
