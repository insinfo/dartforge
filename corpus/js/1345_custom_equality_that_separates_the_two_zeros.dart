// ddc-wrong: dartdevc 3.6.2 and 3.14.5 keep one zero where the equality of the set or map separates -0.0 from 0.0, and keep 0.0 where it joins them (UP217); the VM and dart2js are right.
import 'dart:collection';

String d(Object? x) => x is double && x == 0 ? (x.isNegative ? '-0.0' : '0.0') : '$x';

// An equality that tells -0.0 from 0.0, and the usual one.
bool byText(double a, double b) => '$a' == '$b';
int textHash(double a) => '$a'.hashCode;

void main() {
  final s = LinkedHashSet<double>(equals: byText, hashCode: textHash)
    ..add(-0.0)
    ..add(0.0)
    ..add(-0.0);
  print('set ${s.length} ${s.map(d).toList()} ${d(s.lookup(0.0))} ${d(s.lookup(-0.0))}');
  print('set contains ${s.contains(-0.0)} ${s.contains(0.0)}');
  s.remove(-0.0);
  print('set after remove ${s.length} ${s.map(d).toList()}');
  final t = HashSet<double>(equals: byText, hashCode: textHash)..addAll([0.0, -0.0]);
  print('hash set ${t.length}');

  final m = LinkedHashMap<double, int>(equals: byText, hashCode: textHash);
  m[-0.0] = 1;
  m[0.0] = 2;
  m.putIfAbsent(-0.0, () => 3);
  print('map ${m.length} ${m[-0.0]} ${m[0.0]} ${m.keys.map(d).toList()}');
  final order = <String>[];
  m.forEach((k, v) => order.add('${d(k)}=$v'));
  print('map forEach $order ${m.entries.map((e) => d(e.key)).toList()}');
  print('map remove ${m.remove(-0.0)} ${m.length} ${m.keys.map(d).toList()}');

  // The usual equality: one zero, the first inserted.
  final u = LinkedHashSet<double>(equals: (a, b) => a == b, hashCode: (a) => a.hashCode)
    ..add(-0.0)
    ..add(0.0);
  print('usual set ${u.length} ${u.map(d).toList()}');
  final v = LinkedHashMap<double, int>(equals: (a, b) => a == b, hashCode: (a) => a.hashCode);
  v[-0.0] = 1;
  v[0.0] = 2;
  print('usual map ${v.length} ${v.keys.map(d).toList()} ${v[0.0]}');
}
