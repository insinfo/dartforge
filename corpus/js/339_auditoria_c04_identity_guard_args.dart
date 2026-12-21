// Identity guard `a === b || f(a, b)`: arguments read twice (pure ones) or
// once into temporaries; effects in arguments (`x = 2`, `x++`, getters that
// count, a callee that mutates the field read in place), records,
// tear-offs (top-level, static, instance, generic instantiation), constant
// strings, the `false` variant, optional trailing parameter.
// The guarded function also has an effect after the identity test, so a
// wrongly skipped or doubled call shows in `calls`.

int calls = 0;
final log = <String>[];

bool same(Object? a, Object? b, [String? tag]) {
  if (identical(a, b)) return true;
  calls++;
  if (tag != null) log.add(tag);
  return a == b;
}

bool differs(Object? a, Object? b) {
  if (identical(a, b)) return false;
  calls++;
  return a != b;
}

bool swapped(Object? a, Object? b) {
  if (identical(b, a)) return true;
  calls++;
  return false;
}

int topFn(int x) => x;
T gen<T>(T x) => x;

class K {
  static int sm(int x) => x;
  int m(int x) => x;
  Object? field = 1;
  int reads = 0;
  Object? get counted {
    reads++;
    return field;
  }

  bool selfVsMutate() => same(field, mutate());
  bool thisVsMutate() => same(this.field, mutate());
  Object? mutate() {
    field = 2;
    return 2;
  }

  bool getterTwice() => same(counted, counted);
}

class P {
  final int v;
  const P(this.v);
}

Object? counter(int i) {
  log.add('arg$i');
  return i;
}

void main() {
  var x = 1;
  print(['assign', same(x, x = 2), x, calls]);
  print(['inc', same(x++, x), x, calls]);
  print(['inc2', same(x, x++), x, calls]);
  print(['order', same(counter(1), counter(1), 'o'), log, calls]);
  log.clear();

  final k = K();
  print(['mutate', k.selfVsMutate(), k.field, calls]);
  k.field = 1;
  print(['mutateThis', k.thisVsMutate(), k.field, calls]);
  k.field = 'q';
  print(['getter', k.getterTwice(), k.reads, calls]);

  // Cases where the VM and JS `identical` may legitimately differ (records,
  // instantiated tear-offs, instance tear-offs): only the result, which is
  // the same either way (`a == b` after the identity test).
  final before = calls;
  print(['records', same((1, 2), (1, 2))]);
  const r = (1, 'a');
  print(['constRecord', same(r, r)]);
  print(['constP', same(const P(1), const P(1))]);
  print(['newP', same(P(1), P(1))]);
  print(['topTearoff', same(topFn, topFn)]);
  print(['staticTearoff', same(K.sm, K.sm)]);
  print(['instTearoff', same(k.m, k.m)]);
  final int Function(int) g1 = gen;
  final int Function(int) g2 = gen;
  print(['genericInst', same(g1, g2)]);
  print(['genericSame', same(g1, g1)]);
  calls = before;
  print(['strings', same('ab', 'ab'), calls]);
  print(['nullNull', same(null, null), calls]);
  print(['nullFalse', same(null, false), calls]);
  print(['intZero', same(0, 0), calls]);

  print(['differs', differs(1, 1), differs(1, 2), differs(null, null), calls]);
  print(['swapped', swapped(3, 3), swapped(3, 4), calls]);

  var y = 'a';
  final f = () => y = 'b';
  print(['closure', same(y, f()), y, calls]);
  print(['list', same(log, log), same(<int>[], <int>[]), calls]);
  print(['tearoffCalls', same(topFn, topFn), same(K.sm, K.sm), calls]);
}
