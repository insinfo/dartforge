// A pattern reads each value it tests once: the getter of an object pattern
// (also for `_`), `length` and the elements of a list pattern (not those
// matched by `_`), the value of a map key (`containsKey` only when it gives
// null and null is a value), through `||`, `?`, `!`, `as`, constants,
// relational patterns, declarations and assignments; the cases of a `switch`
// share their reads, guards or not.
import 'dart:collection';

class Counter {
  int reads = 0;
  int get value => ++reads;
  int? get maybe { reads++; return reads; }
  Object get any { reads++; return reads; }
}

class L<E> extends ListBase<E> {
  final List<E> inner;
  int lengths = 0, indexes = 0;
  L(this.inner);
  @override
  int get length {
    lengths++;
    return inner.length;
  }

  @override
  set length(int n) => inner.length = n;
  @override
  E operator [](int i) {
    indexes++;
    return inner[i];
  }

  @override
  void operator []=(int i, E v) => inner[i] = v;
}

class M extends MapBase<String, int> {
  int contains = 0, gets = 0;
  @override
  bool containsKey(Object? k) {
    contains++;
    return k == 'a';
  }

  @override
  int? operator [](Object? k) {
    gets++;
    return k == 'a' ? 1 : null;
  }

  @override
  void operator []=(String k, int v) {}
  @override
  Iterable<String> get keys => const ['a'];
  @override
  int? remove(Object? k) => null;
  @override
  void clear() {}
}

void main() {
  final a = Counter();
  if (a case Counter(value: > 0 && < 2)) {
    print(true);
  } else {
    print(false);
  }
  print(a.reads);
  final b = Counter();
  if (b case Counter(value: 5 || 6 || 1)) {
    print(true);
  } else {
    print(false);
  }
  print(b.reads);
  final c = Counter();
  if (c case Counter(maybe: final x?)) {
    print(true);
  } else {
    print(false);
  }
  print(c.reads);
  final d = Counter();
  if (d case Counter(maybe: int x!)) {
    print(true);
  } else {
    print(false);
  }
  print(d.reads);
  final e = Counter();
  if (e case Counter(any: int x as int)) {
    print(true);
  } else {
    print(false);
  }
  print(e.reads);
  final f = Counter();
  if (f case Counter(value: _)) {
    print(true);
  } else {
    print(false);
  }
  print(f.reads);
  final g = Counter();
  if (g case Counter(value: var v) when v > 0) {
    print(true);
  } else {
    print(false);
  }
  print(g.reads);
  final h = Counter();
  switch (h) {
    case Counter(value: 5):
      print('five');
    case Counter(value: 6):
      print('six');
    case Counter(value: 1):
      print('one');
  }
  print(h.reads);
  final i = Counter();
  var r = switch (i) { Counter(value: 2) => 'two', Counter(value: 1) => 'one', _ => 'none' };
  print([r, i.reads]);
  final l = L([1, 2, 3]);
  if (l case [1, > 1 && < 3, _]) {
    print(true);
  } else {
    print(false);
  }
  print([l.lengths, l.indexes]);
  final l2 = L([1, 2, 3]);
  if (l2 case [_, ...final rest, 3]) {
    print(true);
  } else {
    print(false);
  }
  // `sublist` of `ListBase` reads `length` itself: only the indexes count.
  print(l2.indexes);
  final m = M();
  if (m case {'a': > 0 && < 2}) {
    print(true);
  } else {
    print(false);
  }
  print([m.contains, m.gets]);
  final j = Counter();
  final (Counter(value: k)) = j;
  print([k, j.reads]);
  final n = Counter();
  var w = 0;
  Counter(value: w) = n;
  print([w, n.reads]);
  final o = Counter();
  if ((o, 1) case (Counter(value: > 0 && < 2), _)) {
    print(true);
  } else {
    print(false);
  }
  print(o.reads);
  final p = Counter();
  if ([p] case [Counter(value: > 0 && < 2)]) {
    print(true);
  } else {
    print(false);
  }
  print(p.reads);
  // JS81: an element tested and bound is read once.
  final one = L([7]);
  if (one case [int x]) {
    print(x);
  }
  print([one.lengths, one.indexes]);
  final two = L<Object?>([1, 'b']);
  if (two case [int a, String b]) {
    print('$a$b');
  }
  print([two.lengths, two.indexes]);
  final tail = L([1, 2, 3, 4]);
  if (tail case [var first, ..., int last]) {
    print([first, last]);
  }
  print([tail.lengths, tail.indexes]);
  final empty = L<int>([]);
  if (empty case []) {
    print('empty');
  }
  print([empty.lengths, empty.indexes]);
  final onlyRest = L([1]);
  if (onlyRest case [...]) {
    print('rest');
  }
  print([onlyRest.lengths, onlyRest.indexes]);
  // A missing key with a non-nullable value type: no `containsKey`.
  final m2 = M();
  if (m2 case {'b': _}) {
    print(true);
  } else {
    print(false);
  }
  print([m2.contains, m2.gets]);
  // A key whose value pattern tests nothing is still looked up.
  final m3 = M();
  if (m3 case {'a': _}) {
    print(true);
  }
  print([m3.contains, m3.gets]);
  final n3 = N();
  if (n3 case {'z': null}) {
    print('z is null');
  }
  if (n3 case {'q': _}) {
    print('q');
  } else {
    print('no q');
  }
  print([n3.contains, n3.gets]);
  // `||` reads a getter once across its branches, also in a loop.
  final q = Counter();
  for (var round = 0; round < 3; round++) {
    if (q case Counter(value: 100) || Counter(value: 101)) {
      print('never');
    }
  }
  print(q.reads);
  // The cases of a switch share their reads: getters, `length`, `[]`,
  // `containsKey`, relational operators and constant `==`, also when a
  // guard fails.
  final s1 = Counter();
  switch (s1) {
    case Counter(value: var v) when v > 5:
      print('big');
    case Counter(value: 1, any: _):
      print('one');
    default:
      print('other');
  }
  print(s1.reads);
  final s2 = L([1, 2]);
  switch (s2) {
    case [3, _]:
      print('three');
    case [_, 3]:
      print('x3');
    case [1, var y] when y > 5:
      print('big y');
    case [1, 2]:
      print('one two');
  }
  print([s2.lengths, s2.indexes]);
  final s3 = M();
  final r3 = switch (s3) {
    {'a': 5} => 'five',
    {'b': _} => 'b',
    {'a': 1} => 'one',
    _ => 'none',
  };
  print([r3, s3.contains, s3.gets]);
  final s4 = N();
  final r4 = switch (s4) {
    {'z': 1} => 'one',
    {'z': null} => 'null',
    _ => 'none',
  };
  print([r4, s4.contains, s4.gets]);
  print(rel(V(7)));
  print([gt, eq]);
  print(con(V(1)));
  print([gt, eq]);
  // Nested reads.
  final nest = Counter();
  if ([(nest, 1)] case [(Counter(value: 2 || 1), 1)]) {
    print('nested');
  }
  print(nest.reads);
  // A dynamic value.
  final Object? dyn = Counter();
  if (dyn case Counter(value: 3 || 1)) {
    print('dynamic');
  }
  print((dyn as Counter).reads);
  // A plain field is read once too when something between two cases can
  // change it: a guard, or a getter with an effect.
  final pf = P(0);
  switch (pf) {
    case P(x: 0) when (pf.x = 5) < 0:
      print('guard');
    case P(x: 5):
      print('re-read');
    case P(x: 0):
      print('cached');
  }
  final pg = P(0);
  switch (pg) {
    case P(bump: 1, x: 7):
      print('never');
    case P(x: 1):
      print('re-read');
    case P(x: 0):
      print('cached');
  }
  // A guard that calls code which writes the field, and a guard without
  // effects (the field may then be read again: same value).
  final pt = P(0);
  switch (pt) {
    case P(x: 0) when touch(pt):
      print('touched');
    case P(x: 9):
      print('re-read');
    case P(x: 0):
      print('cached');
  }
  final pu = P(2);
  var limit = 5;
  switch (pu) {
    case P(x: var v) when v > limit && !(v == 3):
      print('big');
    case P(x: 2) when limit is int:
      print('two');
    case P(x: _):
      print('other');
  }
  // A guard that reads a `late` local runs its initializer, which may write
  // the field.
  final pl = P(0);
  late final bool lateGuard = touch(pl);
  switch (pl) {
    case P(x: 0) when lateGuard:
      print('late');
    case P(x: 9):
      print('re-read');
    case P(x: 0):
      print('cached late');
  }
  final ph = P(3);
  final rh = switch (ph) {
    P(x: 1) => 'one',
    P(x: 2) => 'two',
    P(x: 3) => 'three',
    _ => 'other',
  };
  print(rh);
  // A map value read once and tested twice; a list inside a list.
  final om = N2({'a': 1, 'l': [1, 2]});
  if (om case {'a': int x && > 0}) {
    print([x, om.gets, om.contains]);
  }
  if (om case {'l': [var p1, var p2]}) {
    print([p1, p2, om.gets, om.contains]);
  }
  final innerList = L([10, 20]);
  final outerList = L([innerList]);
  switch (outerList) {
    case [[var a1, var b1]]:
      print([a1, b1]);
  }
  print([outerList.lengths, outerList.indexes, innerList.lengths, innerList.indexes]);
}

class N2 extends MapBase<String, Object?> {
  final Map<String, Object?> inner;
  int contains = 0, gets = 0;
  N2(this.inner);
  @override
  bool containsKey(Object? k) {
    contains++;
    return inner.containsKey(k);
  }

  @override
  Object? operator [](Object? k) {
    gets++;
    return inner[k];
  }

  @override
  void operator []=(String k, Object? v) => inner[k] = v;
  @override
  Iterable<String> get keys => inner.keys;
  @override
  Object? remove(Object? k) => inner.remove(k);
  @override
  void clear() => inner.clear();
}

bool touch(P p) {
  p.x = 9;
  return false;
}

class P {
  int x;
  P(this.x);
  int get bump {
    x++;
    return x;
  }
}

int gt = 0, eq = 0;

class V {
  final int v;
  const V(this.v);
  bool operator >(Object o) {
    gt++;
    return v > (o as int);
  }

  @override
  bool operator ==(Object o) {
    eq++;
    return o is V && o.v == v;
  }

  @override
  int get hashCode => v;
}

class K {
  final int k;
  const K(this.k);
  @override
  bool operator ==(Object o) {
    eq++;
    return o is V && o.v == k;
  }

  @override
  int get hashCode => k;
}

String rel(Object o) => switch (o) {
      V(v: 9) => 'a',
      V() && > 5 when o.v == 0 => 'b',
      V() && > 5 => 'c',
      _ => 'd',
    };

String con(Object o) {
  switch (o) {
    case const K(1) when o == 0:
      return 'a';
    case const K(1):
      return 'b';
  }
  return 'c';
}

class N extends MapBase<String, int?> {
  int contains = 0, gets = 0;
  @override
  bool containsKey(Object? k) {
    contains++;
    return k == 'z';
  }

  @override
  int? operator [](Object? k) {
    gets++;
    return null;
  }

  @override
  void operator []=(String k, int? v) {}
  @override
  Iterable<String> get keys => const ['z'];
  @override
  int? remove(Object? k) => null;
  @override
  void clear() {}
}
