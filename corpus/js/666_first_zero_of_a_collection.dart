// ddc-wrong: dartdevc keeps -0.0 as 0.0, the key of its JavaScript Map or Set; the VM keeps the first of the two, and so does dart2js except in HashMap and HashSet.
// A map or set keeps the first of 0.0 and -0.0, which are equal, as its key.
// The equality of a map or set of the program may tell them apart.
import 'dart:collection';

String s(Object? v) =>
    v is double && v == 0 ? (v.isNegative ? '-0.0' : '0.0') : '$v';
String all(Iterable<Object?> v) => '[${v.map(s).join(' ')}]';

/// Zeros that no compiler knows ahead of time.
final double zero = double.parse('0.0');
final double minus = double.parse('-0.0');

class Point {
  final double x;
  const Point(this.x);
  @override
  bool operator ==(Object other) => other is Point && other.x == x;
  @override
  int get hashCode => x.hashCode;
  @override
  String toString() => 'Point(${s(x)})';
}

void sets<T>(String name, Set<T> Function() make, T zero, T minus, T other) {
  print('$name a ${all(make()..add(minus))} ${all(make()..add(zero))}');
  print('$name b ${all(make()
    ..add(minus)
    ..add(zero))}');
  print('$name c ${all(make()
    ..add(zero)
    ..add(minus))}');
  final set = make()..add(minus);
  print('$name d ${set.add(zero)} ${set.contains(zero)} ${set.length}');
  print('$name e ${set.remove(zero)} ${set.length} ${set.contains(minus)}');
  set.add(zero);
  print('$name f ${all(set)} ${all(set.toList())}');
  set
    ..clear()
    ..add(minus);
  print('$name g ${all(set)} ${s(set.first)} ${s(set.single)}');
  set.addAll([zero, other, minus]);
  print(
      '$name h ${set.length} ${all(set.where((e) => e == 0))} ${set.contains(other)}');
  set.removeWhere((e) => e == zero);
  print('$name i ${all(set)}');
  set.addAll([zero, minus]);
  set.remove(other);
  print('$name j ${all(set)}');
  print('$name k ${all(set.union({minus}))} ${all({minus}.union(set))}');
  print('$name l ${all(set.map((e) => e))} ${all(set.where((e) => e == 0))}');
}

void maps<T>(
    String name, Map<T, int> Function() make, T zero, T minus, T other) {
  final map = make()..[minus] = 1;
  print('$name a ${all(map.keys)} ${all(map.entries.map((e) => e.key))}');
  map[zero] = 2;
  print('$name b ${all(map.keys)} ${map[minus]} ${map[zero]} ${map.length}');
  print('$name c ${map.putIfAbsent(zero, () => 3)} ${all(map.keys)}');
  print('$name d ${map.remove(zero)} ${map.length} ${map[minus]}');
  print('$name e ${map.putIfAbsent(zero, () => 4)} ${all(map.keys)}');
  map.clear();
  print('$name f ${map.putIfAbsent(minus, () => 5)} ${all(map.keys)}');
  map.forEach((k, v) => print('$name g ${s(k)} $v'));
  for (final MapEntry(:key, :value) in map.entries) {
    print('$name h ${s(key)} $value');
  }
  map.update(zero, (v) => v + 1);
  print('$name i ${s(map.keys.first)} ${map.values.first} $map');
  map
    ..remove(minus)
    ..addAll({other: 7});
  map.addAll({minus: 8, zero: 9});
  print('$name j ${map.length} ${map[zero]}');
  map.remove(other);
  print('$name k ${all(map.keys)} ${map.containsKey(zero)}');
  print('$name l ${all(Map.of(map).keys)} ${all({...map}.keys)}');
  print('$name m ${all(Map.from(map).keys)} ${all(Set.of(map.keys))}');
  print('$name n ${all(map.map((k, v) => MapEntry(v, k)).values)}');
  map.removeWhere((k, v) => v == 9);
  map[zero] = 10;
  print('$name o ${all(map.keys)} ${map.isEmpty}');
}

void literals() {
  print('literal a ${all(<double>{-0.0})} ${all(<double>{-0.0, 0.0})}');
  print('literal b ${all(<num>{0.0, -0.0})} ${all(<Object>{-0.0, 'x'})}');
  print('literal c ${all(<dynamic>{-0.0, null})} ${all({minus, null})}');
  print('literal d ${all((<double, int>{-0.0: 1, 0.0: 2}).keys)}');
  print('literal e ${all((<Object, int>{'a': 0, -0.0: 1}).keys)}');
  print('literal f ${all((<num?, int>{null: 0, -0.0: 1}).keys)}');
  print('literal g ${all([-0.0, 0.0].toSet())} ${all([0.0, -0.0].toSet())}');
  print('literal h ${all({Point(minus), Point(zero)})}');
  print('literal i ${all({
        for (final z in [minus, zero]) z
      })}');
  print('literal j ${all({
    for (final z in [zero, minus]) z: 1
  }.keys)}');
}

/// The order of the program tells the two zeros apart.
int order(Object a, Object b) =>
    a is num && b is num ? a.compareTo(b) : '$a'.compareTo('$b');

void apart() {
  final set = LinkedHashSet<Object>(
      equals: (a, b) => order(a, b) == 0, hashCode: (k) => k == 0 ? 0 : 1);
  print('apart a ${set.add(minus)} ${set.add(zero)} ${set.add(minus)}');
  print('apart b ${all(set)} ${set.length} ${set.contains(minus)}');
  print('apart c ${set.remove(minus)} ${all(set)} ${set.contains(zero)}');
  print('apart d ${set.add(minus)} ${all(set)} ${set.remove(zero)}');
  print('apart e ${all(set)} ${set.length}');
  final map = LinkedHashMap<Object, String>(
      equals: (a, b) => order(a, b) == 0, hashCode: (k) => k == 0 ? 0 : 1);
  map[zero] = 'zero';
  map[minus] = 'minus';
  print('apart f ${map[zero]} ${map[minus]} ${all(map.keys)}');
  map[zero] = 'other';
  print('apart g ${map[zero]} ${map[minus]} ${map.length}');
  print('apart h ${map.remove(minus)} ${map[zero]} ${map[minus]}');
  print('apart i ${map.putIfAbsent(minus, () => 'new')} ${all(map.keys)}');
  print('apart j ${map.putIfAbsent(minus, () => 'late')} ${map.remove(zero)}');
  map.forEach((k, v) => print('apart k ${s(k)} $v'));
}

void changed() {
  for (final first in [minus, zero]) {
    final set = <Object>{first, 'a', 'b'};
    try {
      for (final e in set) {
        if (e == 'a') set.add('c');
      }
      print('no error');
    } on ConcurrentModificationError {
      print('changed ${s(first)} ${all(set)}');
    }
    final map = <Object, int>{first: 0, 'a': 1};
    try {
      map.forEach((k, v) => map.remove(k));
      print('no error');
    } on ConcurrentModificationError {
      print('changed ${s(first)} ${all(map.keys)}');
    }
  }
}

void main() {
  sets<double>('Set<double>', () => <double>{}, zero, minus, 1.5);
  sets<double?>('Set<double?>', () => <double?>{}, zero, minus, null);
  sets<num>('Set<num>', () => <num>{}, zero, minus, 2.5);
  sets<Object>('Set<Object>', () => <Object>{}, zero, minus, 'x');
  sets<dynamic>('Set<dynamic>', () => <dynamic>{}, zero, minus, null);
  sets<double>('HashSet<double>', () => HashSet<double>(), zero, minus, 1.5);
  sets<Object>('HashSet<Object>', () => HashSet<Object>(), zero, minus, 'x');
  sets<double>(
      'Custom set',
      () => HashSet(equals: (a, b) => a == b, hashCode: (k) => 1),
      zero,
      minus,
      1.5);
  sets<double>(
      'SplayTreeSet',
      () => SplayTreeSet((a, b) => a < b
          ? -1
          : a > b
              ? 1
              : 0),
      zero,
      minus,
      1.5);
  maps<double>('Map<double>', () => <double, int>{}, zero, minus, 1.5);
  maps<double?>('Map<double?>', () => <double?, int>{}, zero, minus, null);
  maps<num>('Map<num>', () => <num, int>{}, zero, minus, 2.5);
  maps<Object>('Map<Object>', () => <Object, int>{}, zero, minus, 'x');
  maps<dynamic>('Map<dynamic>', () => <dynamic, int>{}, zero, minus, null);
  maps<double>('HashMap<double>', () => HashMap(), zero, minus, 1.5);
  maps<Object>('HashMap<Object>', () => HashMap(), zero, minus, 'x');
  maps<double>(
      'Custom map',
      () => LinkedHashMap(equals: (a, b) => a == b, hashCode: (k) => 1),
      zero,
      minus,
      1.5);
  literals();
  apart();
  changed();
}
