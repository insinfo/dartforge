// ddc-wrong: dartdevc 3.6.2 and 3.14.5 keep 0.0 where the set or map holds the -0.0 added first (UP06); the VM is right. dart2js is right too, except that HashSet and HashMap keep 0.0 and lookup gives its argument (UP233).
import 'dart:collection';

// -0.0 == 0.0, so a set or a map holds one of them: the first one added.

String d(Object? x) => x is double && x == 0 ? (x.isNegative ? '-0.0' : '0.0') : '$x';
String all(Iterable<Object?> xs) => '[${xs.map(d).join(', ')}]';

Object? hide(Object? x) => x;

void sets(String name, Set<double> Function() make) {
  final a = make()..add(-0.0);
  final b = make()..add(-0.0)..add(0.0);
  final c = make()..add(0.0)..add(-0.0);
  final e = make()..addAll([-0.0, 0.0]);
  final seen = <String>[];
  for (final x in b) {
    seen.add(d(x));
  }
  print('$name ${all(a)} ${all(b)} ${all(c)} ${all(e)} ${b.length} $seen');
  print('  ${d(a.first)} ${d(a.last)} ${d(a.single)} ${d(a.elementAt(0))} '
      '${d((a.iterator..moveNext()).current)} ${all(a.toList())} ${all(a.toSet())} ${all({...a})}');
  print('  ${a.contains(0.0)} ${c.contains(-0.0)} ${d(a.lookup(0.0))} ${d(c.lookup(-0.0))} '
      '${all(a.union({0.0}))} ${all(a.intersection({0.0}))} ${all(a.where((x) => true))}');
  a.remove(0.0);
  a.add(0.0);
  b.remove(0.0);
  b.add(0.0);
  c.remove(-0.0);
  c.add(-0.0);
  e.clear();
  e.add(0.0);
  print('  ${all(a)} ${all(b)} ${all(c)} ${all(e)}');
}

void maps(String name, Map<double, int> Function() make) {
  final a = make()..[-0.0] = 1;
  final b = make()..[-0.0] = 1..[0.0] = 2;
  final c = make()..[0.0] = 1..[-0.0] = 2;
  final p = make()..putIfAbsent(-0.0, () => 1)..putIfAbsent(0.0, () => 2);
  final u = make()..update(-0.0, (v) => v, ifAbsent: () => 1);
  final e = make()..addAll({-0.0: 1, 0.0: 2});
  final f = <String>[];
  b.forEach((k, v) => f.add('${d(k)}=$v'));
  print('$name ${all(a.keys)} ${all(b.keys)} ${b.values} ${all(c.keys)} ${all(p.keys)} '
      '${all(u.keys)} ${all(e.keys)} ${e.values} $f');
  print('  ${b.entries.map((x) => '${d(x.key)}=${x.value}').toList()} ${all(b.keys.toList())} '
      '${all({...b}.keys)} ${all(Map.of(b).keys)} ${all(b.map((k, v) => MapEntry(k, v)).keys)} '
      '${b[0.0]} ${c[-0.0]} ${b.containsKey(0.0)} ${d(b.keys.first)}');
  b.remove(0.0);
  b[0.0] = 3;
  c.remove(-0.0);
  c[-0.0] = 4;
  print('  ${all(b.keys)} ${all(c.keys)} ${b.values} ${c.values}');
}

// On the web -0.0 and 0.0 are also identical, so an identity set or map
// holds the one zero added here.
void identity(String name, Set<double> s, Map<double, int> m) {
  s.add(-0.0);
  m[-0.0] = 1;
  print('$name ${all(s)} ${d(s.first)} ${all(s.toList())} ${s.contains(-0.0)} ${all(m.keys)} '
      '${m.entries.map((x) => d(x.key)).toList()} ${m[-0.0]}');
}

void main() {
  sets('{}', () => <double>{});
  sets('Set<double>()', () => Set<double>());
  sets('LinkedHashSet', () => LinkedHashSet<double>());
  sets('HashSet', () => HashSet<double>());
  sets('of', () => Set<double>.of(<double>[]));
  identity('identity', Set<double>.identity(), Map<double, int>.identity());
  identity('HashSet.identity', HashSet<double>.identity(), HashMap<double, int>.identity());
  maps('{}', () => <double, int>{});
  maps('LinkedHashMap', () => LinkedHashMap<double, int>());
  maps('HashMap', () => HashMap<double, int>());
  maps('from', () => Map<double, int>.from(<double, int>{}));
  print('literal ${all(<double>{-0.0, 0.0})} ${all(<double>{0.0, -0.0})} ${all(<double, int>{-0.0: 1, 0.0: 2}.keys)} '
      '${all(<num>{-0.0, 1})} ${all(<Object?>{-0.0, 0.0, null})} ${all(<dynamic>{hide(-0.0), hide(0.0)})} '
      '${all(<Object?, int>{-0.0: 1, 0.0: 2}.keys)} ${all([-0.0, 0.0].toSet())} '
      '${all(Set<double>.from([-0.0, 0.0]))} ${all(Map<double, int>.fromIterable([-0.0, 0.0], value: (_) => 1).keys)} '
      '${all(Map<double, int>.fromEntries([MapEntry(-0.0, 1), MapEntry(0.0, 2)]).keys)}');
}
