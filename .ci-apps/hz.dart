import 'dart:collection';
import 'dart:math';

int sink = 0;

int insert<K>(Map<K, int> Function() make, List<K> keys, int rounds) {
  var s = 0;
  for (var r = 0; r < rounds; r++) {
    final m = make();
    for (var i = 0; i < keys.length; i++) {
      m[keys[i]] = i;
    }
    s += m.length;
  }
  return s;
}

int rewrite<K>(Map<K, int> m, List<K> keys, int rounds) {
  for (var r = 0; r < rounds; r++) {
    for (var i = 0; i < keys.length; i++) {
      m[keys[i]] = i + r;
    }
  }
  return m.length;
}

int absent<K>(Map<K, int> Function() make, List<K> keys, int rounds) {
  var s = 0;
  for (var r = 0; r < rounds; r++) {
    final m = make();
    for (var i = 0; i < keys.length; i++) {
      s += m.putIfAbsent(keys[i], () => 1);
    }
    for (var i = 0; i < keys.length; i++) {
      s += m.putIfAbsent(keys[i], () => 1);
    }
  }
  return s;
}

int add<K>(Set<K> Function() make, List<K> keys, int rounds) {
  var s = 0;
  for (var r = 0; r < rounds; r++) {
    final m = make();
    for (var i = 0; i < keys.length; i++) {
      if (m.add(keys[i])) s++;
    }
    for (var i = 0; i < keys.length; i++) {
      if (m.add(keys[i])) s++;
    }
  }
  return s;
}

int walk<K>(Map<K, int> m, Set<K> e, int rounds) {
  var s = 0;
  for (var r = 0; r < rounds; r++) {
    for (final k in m.keys) {
      if (k == null) s++;
    }
    m.forEach((k, v) => s += v);
    for (final k in e) {
      if (k == null) s++;
    }
  }
  return s;
}

void time(String name, int Function() f) {
  for (var i = 0; i < 3; i++) {
    sink ^= f();
  }
  var best = 1 << 30;
  for (var i = 0; i < 7; i++) {
    final w = Stopwatch()..start();
    sink ^= f();
    best = min(best, w.elapsedMicroseconds);
  }
  print('$name $best');
}

void kind<K>(String name, Map<K, int> Function() map, Set<K> Function() set, List<K> keys, int f) {
  time('insert $name', () => insert<K>(map, keys, 600 ~/ f));
  final m = map();
  rewrite<K>(m, keys, 1);
  time('rewrite $name', () => rewrite<K>(m, keys, 1200 ~/ f));
  time('absent $name', () => absent<K>(map, keys, 400 ~/ f));
  time('add $name', () => add<K>(set, keys, 400 ~/ f));
  final s = set()..addAll(keys);
  time('walk $name', () => walk<K>(m, s, 800));
}

void main() {
  const n = 1000;
  final ints = [for (var i = 0; i < n; i++) i * 7];
  final doubles = [for (var i = 0; i < n; i++) i + 0.5];
  final nums = <num>[for (var i = 0; i < n; i++) i.isEven ? i * 7 : i + 0.5];
  final strings = [for (var i = 0; i < n; i++) 'key$i'];
  final objects = <Object>[for (var i = 0; i < n; i++) i % 3 == 0 ? i * 7 : 'key$i'];
  final names = <dynamic>[for (var i = 0; i < n; i++) 'key$i'];
  kind<int>('int', () => <int, int>{}, () => <int>{}, ints, 1);
  kind<double>('double', () => <double, int>{}, () => <double>{}, doubles, 1);
  kind<String>('String', () => <String, int>{}, () => <String>{}, strings, 1);
  kind<num>('num', () => <num, int>{}, () => <num>{}, nums, 1);
  kind<Object>('Object', () => <Object, int>{}, () => <Object>{}, objects, 1);
  kind<Object>('Object of String', () => <Object, int>{}, () => <Object>{}, strings, 1);
  kind<dynamic>('dynamic', () => <dynamic, int>{}, () => <dynamic>{}, names, 1);
  kind<Object>('hash Object', () => HashMap<Object, int>(), () => HashSet<Object>(), objects, 1);
  kind<Object>('custom', () => LinkedHashMap<Object, int>(equals: (a, b) => a == b, hashCode: (k) => k.hashCode),
      () => LinkedHashSet<Object>(equals: (a, b) => a == b, hashCode: (k) => k.hashCode), objects, 4);
  print('sink ${sink == 12345}');
  print('END');
}
