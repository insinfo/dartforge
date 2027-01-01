// vm-wrong: in the copy of a message, the VM 3.6.2 and 3.14.5 make the index of `_Map` and `_Set` again and not the one of the identity tables, of the ones with `equals` and `hashCode` of the program, of `HashMap` and of `HashSet`, which do not find their own keys (UP127)
// Hash tables in a message: the copy finds its own keys, whatever gives the hash
// codes, and the iterators that arrive under way go on (N231).
import 'dart:collection';
import 'dart:isolate';

class Plain {
  final int n;
  Plain(this.n);
}

class ByPlain {
  final Plain p;
  ByPlain(this.p);
  int get hashCode => identityHashCode(p);
  bool operator ==(Object o) => o is ByPlain && identical(o.p, p);
}

/// Its hash code is looked up in a table of the same message.
class Indirect {
  final Map<Plain, int> codes;
  final Plain p;
  Indirect(this.codes, this.p);
  int get hashCode => codes[p] ?? -1;
  bool operator ==(Object o) => o is Indirect && identical(o.p, p);
}

int hashOf(Plain p) => identityHashCode(p) ^ 5;

/// Its hash code is looked up in a table that reaches the key again.
class Cyclic {
  final Map<ByPlain, Object?> codes;
  final ByPlain p;
  Cyclic(this.codes, this.p);
  int get hashCode => codes.containsKey(p) ? identityHashCode(p.p) : -1;
  bool operator ==(Object o) => o is Cyclic && o.p == p;
}

bool same(Plain a, Plain b) => identical(a, b);
int nameHash(String s) => s.toLowerCase().hashCode;
bool nameEquals(String a, String b) => a.toLowerCase() == b.toLowerCase();

Map<String, Map<Plain, int>> plainMaps() => {
      'literal': {},
      'LinkedHashMap': LinkedHashMap(),
      'LinkedHashMap.identity': LinkedHashMap.identity(),
      'Map.identity': Map.identity(),
      'LinkedHashMap custom': LinkedHashMap(equals: same, hashCode: hashOf),
      'HashMap': HashMap(),
      'HashMap.identity': HashMap.identity(),
      'HashMap custom': HashMap(equals: same, hashCode: hashOf),
    };

Map<String, Set<Plain>> plainSets() => {
      'literal': {},
      'LinkedHashSet': LinkedHashSet(),
      'LinkedHashSet.identity': LinkedHashSet.identity(),
      'Set.identity': Set.identity(),
      'LinkedHashSet custom': LinkedHashSet(equals: same, hashCode: hashOf),
      'HashSet': HashSet(),
      'HashSet.identity': HashSet.identity(),
      'HashSet custom': HashSet(equals: same, hashCode: hashOf),
    };

void checkMap(String name, Map<Plain, int> m, List<Plain> gone) {
  final found = m.keys.where((k) => m[k] == k.n * 10).length;
  final order = m.keys.map((k) => k.n).toList();
  final sorted = [...order]..sort();
  final linked =
      name.contains('Hash') && !name.startsWith('Linked') ? sorted : order;
  m[m.keys.first] = -1;
  print('map $name: $found of ${m.length}, $linked, '
      'gone ${gone.where(m.containsKey).length}');
  m.keys.toList().forEach(m.remove);
  print('  left ${m.length}');
}

void checkSet(String name, Set<Plain> s, List<Plain> gone) {
  final found = s.where(s.contains).length;
  final order = s.map((k) => k.n).toList();
  final sorted = [...order]..sort();
  s.addAll(s.toList());
  print(
      'set $name: $found of ${s.length}, ${name.startsWith('Hash') ? sorted : order}, '
      'gone ${gone.where(s.contains).length}');
  s.toList().forEach(s.remove);
  print('  left ${s.length}');
}

void check(Object? message) {
  final [
    maps as Map,
    sets as Map,
    gone as List<Plain>,
    others as List,
    its as List
  ] = message as List;
  maps.forEach((n, m) => checkMap(n as String, m as Map<Plain, int>, gone));
  sets.forEach((n, s) => checkSet(n as String, s as Set<Plain>, gone));
  final [
    names as Map,
    nameSet as Set,
    by as Map,
    bySet as Set,
    codes as Map,
    ind as Map,
    indSet as Set,
    empty as Map,
    scalars as Map,
    strings as Map,
    stringSet as Set,
    cyclic as Map,
    cyclicCodes as Map,
  ] = others;
  print([
    names['ALPHA'],
    names['beta'],
    nameSet.contains('GAMMA'),
    nameSet.contains('x')
  ]);
  print([
    by.keys.every(by.containsKey),
    bySet.every(bySet.contains),
    codes.length
  ]);
  print([ind.keys.every(ind.containsKey), indSet.every(indSet.contains)]);
  empty[Plain(1)] = 1;
  print([empty.length, empty.keys.every(empty.containsKey)]);
  print([
    scalars[3],
    scalars[1 << 40],
    scalars[2.5],
    scalars[null],
    scalars[true]
  ]);
  print([
    strings.keys.every(strings.containsKey),
    stringSet.every(stringSet.contains)
  ]);
  print([
    cyclic.keys.every(cyclic.containsKey),
    cyclicCodes.keys.every(cyclicCodes.containsKey)
  ]);
  for (final [it as Iterator, seen as List, linked as bool]
      in its.cast<List>()) {
    // The element of before the message is still the current one.
    final all = [...seen];
    if (seen.isNotEmpty) print(identical(it.current, seen.last));
    while (it.moveNext()) {
      all.add(it.current);
    }
    final numbers = [for (final p in all) (p as Plain).n];
    if (!linked) numbers.sort();
    print('${seen.length}: $numbers ${it.moveNext()}');
  }
}

List<Object?> build() {
  final plain = [for (var i = 0; i < 20; i++) Plain(i)];
  final gone = [plain[3], plain[4], plain[11]];
  final maps = plainMaps();
  for (final m in maps.values) {
    for (final p in plain) {
      m[p] = p.n * 10;
    }
    gone.forEach(m.remove);
  }
  final sets = plainSets();
  for (final s in sets.values) {
    s.addAll(plain);
    s.removeAll(gone);
  }
  final codes = HashMap<Plain, int>.identity();
  for (final p in plain) {
    codes[p] = 1000 + p.n;
  }
  final others = [
    HashMap<String, int>(equals: nameEquals, hashCode: nameHash)
      ..addAll({'Alpha': 1, 'BETA': 2}),
    LinkedHashSet<String>(equals: nameEquals, hashCode: nameHash)
      ..addAll(['Gamma', 'delta']),
    HashMap<ByPlain, int>()..addAll({for (final p in plain) ByPlain(p): p.n}),
    HashSet<ByPlain>()..addAll([for (final p in plain) ByPlain(p)]),
    codes,
    HashMap<Indirect, int>()
      ..addAll({for (final p in plain) Indirect(codes, p): p.n}),
    LinkedHashSet<Indirect>()
      ..addAll([for (final p in plain) Indirect(codes, p)]),
    HashMap<Plain, int>(),
    HashMap<Object?, int>.identity()
      ..addAll({3: 1, 1 << 40: 2, 2.5: 3, null: 4, true: 5}),
    Map<String, int>.identity()
      ..addAll({for (final p in plain) 's${p.n}': p.n}),
    Set<String>.identity()..addAll([for (final p in plain) 't${p.n}']),
    HashMap<Cyclic, int>(),
    HashMap<ByPlain, Object?>(),
  ];
  final cyclicCodes = others.last as HashMap<ByPlain, Object?>;
  final cyclic = others[others.length - 2] as HashMap<Cyclic, int>;
  for (final p in plain) {
    cyclicCodes[ByPlain(p)] = cyclic;
  }
  for (final k in cyclicCodes.keys) {
    cyclic[Cyclic(cyclicCodes, k)] = k.p.n;
  }
  final its = <List<Object?>>[];
  final map = {for (final p in plain) p: 0};
  for (final (c, linked) in <(Iterable<Plain>, bool)>[
    (map.keys, true),
    ({...plain}, true),
    (LinkedHashSet<Plain>.identity()..addAll(plain), true),
    ((LinkedHashMap<Plain, int>.identity()..addAll(map)).keys, true),
    ((HashMap<Plain, int>()..addAll(map)).keys, false),
    ((HashMap<Plain, int>.identity()..addAll(map)).keys, false),
    (
      (HashMap<int, Plain>()..addAll({for (final p in plain) p.n: p})).values,
      false
    ),
    (
      (HashMap<Plain, Plain>()..addAll({for (final p in plain) p: p})).values,
      false
    ),
    (HashSet<Plain>()..addAll(plain), false),
    (HashSet<Plain>.identity()..addAll(plain), false),
    (HashSet<Plain>(equals: same, hashCode: hashOf)..addAll(plain), false),
  ]) {
    for (final n in [0, 1, 15, 20]) {
      final it = c.iterator;
      final seen = <Plain>[];
      while (seen.length < n && it.moveNext()) {
        seen.add(it.current);
      }
      its.add([it, seen, linked]);
    }
  }
  return [maps, sets, gone, others, its];
}

Future<void> main() async {
  final port = RawReceivePort();
  port.handler = (Object? m) {
    port.close();
    check(m);
    other();
  };
  port.sendPort.send(build());
}

Future<void> other() async {
  print('from another isolate');
  check(await Isolate.run(build));
  print('to another isolate');
  final message = build();
  await Isolate.run(() => check(message));
}
