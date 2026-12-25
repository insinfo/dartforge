// ddc-wrong: dartdevc 3.6.2 has two keys for null in an identity map or set, null and undefined; the VM and dart2js are right.
// The holes of a list that grew as keys of maps and elements of sets.
enum Color { red }

void main() {
  final l = <int?>[1];
  l.length = 2;
  final m = <int?, String>{null: 'N'};
  print(m[l[1]]);
  print(m.containsKey(l[1]));
  m[l[1]] = 'M';
  print(m);
  print(m.length);
  final n = <int?, String>{};
  n[l[1]] = 'A';
  print(n[null]);
  print(n);
  n[null] = 'B';
  print(n);
  print(n.keys.first == null);
  print(n.keys.toList());
  print(n.remove(l[1]));
  print(n);
  print(n.putIfAbsent(l[1], () => 'P'));
  print(n.putIfAbsent(null, () => 'Q'));
  print(n);
  final s = <String?>[];
  s.length = 1;
  final ms = <String?, int>{s[0]: 1, null: 2};
  print(ms);
  print(ms.length);
  ms.update(s[0], (v) => v + 1);
  print(ms);
  ms.addAll({s[0]: 9});
  print(ms);
  final b = List<bool?>.filled(1, null, growable: true)..length = 2;
  print({b[1]: 1, b[0]: 2});
  final d = <double?>[];
  d.length = 1;
  final md = {for (final x in d) x: 'd'};
  print(md[null]);
  print(Map.of(md)[d[0]]);
  print(Map<double?, String>.from(md)[null]);
  final e = <Color?>[];
  e.length = 1;
  final me = <Color?, int>{e[0]: 1};
  print(me[null]);
  final set = <int?>{l[1], null};
  print(set.length);
  print(set.contains(l[1]));
  print(set.remove(null));
  print(set);
  final id = Map<int?, int>.identity();
  id[l[1]] = 1;
  id[null] = 2;
  print(id);
  final is2 = Set<int?>.identity()
    ..add(l[1])
    ..add(null);
  print(is2);
  final o = <Object?>[];
  o.length = 1;
  final mo = <Object?, int>{o[0]: 1, null: 2};
  print(mo);
  mo[o[0]] = 3;
  print(mo[null]);
  print(Map.fromIterables(l, [1, 2])[null]);
  print(Map.fromEntries([MapEntry(l[1], 1)])[null]);
  print(m.entries.map((e) => '${e.key}:${e.value}').toList());
  final g = <int?, int>{};
  for (final x in l) {
    g.update(x, (v) => v + 1, ifAbsent: () => 1);
  }
  print(g);
  print(g.containsKey(null));
}
