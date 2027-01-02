// ddc-wrong: dartdevc 3.6.2 and 3.14.5 keep one NaN in a map or set whose keys are compared with == and hashCode, where NaN == NaN is false (UP255); the VM is right.
import 'dart:collection';

// NaN == NaN is false: a map or set of the default kind keeps each NaN put
// into it and finds none, as on the VM, and so does every copy of it.

void check(String what, Object? Function() run) {
  try {
    print('$what: ${run()}');
  } catch (e) {
    print('$what: ${e.runtimeType}');
  }
}

// The order of a HashMap or HashSet is its own: those lists are sorted.
List<String> sorted(Iterable<Object?> items, bool sort) {
  final list = [for (final x in items) '$x'];
  if (sort) list.sort();
  return list;
}

Map<K, int> fill<K>(Map<K, int> m, K nan, K other) {
  m[nan] = 1;
  m[nan] = 2;
  m[other] = 3;
  return m;
}

Set<K> fillSet<K>(Set<K> s, K nan, K other) => s..add(nan)..add(nan)..add(other);

void maps<K>(String name, Map<K, int> Function() make, K nan, K other, bool sort) {
  Map<K, int> full() => fill(make(), nan, other);
  check('$name length', () => full().length);
  check('$name keys', () => sorted(full().keys, sort));
  check('$name values', () => sorted(full().values, sort));
  check('$name forEach', () {
    final seen = <String>[];
    full().forEach((k, v) => seen.add('$k=$v'));
    return sorted(seen, sort);
  });
  check('$name Map.of', () => Map.of(full()).length);
  check('$name Map.from', () => Map<K, int>.from(full()).length);
  check('$name spread', () => {...full()}.length);
  check('$name spread with an entry', () => {...full(), other: 4}.length);
  check('$name addAll', () => (make()..addAll(full())).length);
  check('$name [nan]', () => full()[nan]);
  check('$name containsKey', () => full().containsKey(nan));
  check('$name remove', () {
    final m = full();
    return '${m.remove(nan)} ${m.length}';
  });
  check('$name update', () {
    final m = full();
    return '${m.update(nan, (v) => v * 10, ifAbsent: () => 7)} ${m.length}';
  });
  check('$name putIfAbsent', () {
    final m = full();
    return '${m.putIfAbsent(nan, () => 9)} ${m.length}';
  });
  check('$name containsValue', () => full().containsValue(2));
}

void sets<K>(String name, Set<K> Function() make, K nan, K other, bool sort) {
  Set<K> full() => fillSet(make(), nan, other);
  check('$name length', () => full().length);
  check('$name elements', () => sorted(full(), sort));
  check('$name toSet', () => full().toSet().length);
  check('$name Set.of', () => Set.of(full()).length);
  check('$name contains', () => full().contains(nan));
  check('$name lookup', () => full().lookup(nan));
  check('$name remove', () {
    final s = full();
    return '${s.remove(nan)} ${s.length}';
  });
  check('$name spread', () => {...full()}.length);
  check('$name union', () => full().union({nan}).length);
  check('$name difference', () => full().difference({nan}).length);
}

void main() {
  const nan = double.nan;
  maps<double>('<double, int>{}', () => <double, int>{}, nan, 1.5, false);
  maps<num>('<num, int>{}', () => <num, int>{}, nan, 1, false);
  maps<Object>('<Object, int>{}', () => <Object, int>{}, nan, 'a', false);
  maps<double>('LinkedHashMap', () => LinkedHashMap<double, int>(), nan, 1.5, false);
  maps<double>('HashMap', () => HashMap<double, int>(), nan, 1.5, true);
  sets<double>('<double>{}', () => <double>{}, nan, 1.5, false);
  sets<Object>('<Object>{}', () => <Object>{}, nan, 'a', false);
  sets<double>('LinkedHashSet', () => LinkedHashSet<double>(), nan, 1.5, false);
  sets<double>('HashSet', () => HashSet<double>(), nan, 1.5, true);
  check('literal with two NaN', () => <double, int>{nan: 1, nan: 2, 1.5: 3}.length);
  check('set literal with two NaN', () => <double>{nan, nan, 1.5}.length);
  check('toSet of a list', () => [nan, nan, 1.5].toSet().length);
  check('Map.fromIterable', () => Map<double, int>.fromIterable([nan, nan], value: (_) => 1).length);
  check('Map.fromEntries', () => Map.fromEntries([MapEntry(nan, 1), MapEntry(nan, 2)]).length);
  check('a list per key', () {
    final m = <double, List<int>>{};
    for (final x in [nan, nan]) {
      (m[x] ??= []).add(1);
    }
    return '${m.length} ${m.values.toList()}';
  });
}
