// A constant collection that only spreads another one is the same object: the spread one may
// be written in place, or come by the name of another constant, in parentheses or in a cast.
const base = <int>[1, 2];
const alias = base;
const parenthesized = (base);
const Object wide = base;
const List<int>? nullable = base;
const List<int>? none = null;
const noneToo = none;
const empty = <int>[];
const emptyToo = empty;
const dynamic between = <num>[...base];
const yes = true;

const map = <int, String>{1: 'a'};
const mapToo = map;
const set = <int>{1, 2};
const setToo = set;

class A {
  static const own = <int>[3];
  static const ownToo = own;
  static const copy = <int>[...ownToo];
  final field = const <int>[...alias];
}

class C {
  const C(this.v, {this.w = alias});
  final List<int> v;
  final List<int> w;
}

const c = C(<int>[...alias]);

List<int> byDefault([List<int> v = const <int>[...alias]]) => v;

String matches(Object o) {
  switch (o) {
    case const <int>[...alias, 3]:
      return 'longer';
    case const <int>[...alias]:
      return 'same';
  }
  return 'other';
}

void locals() {
  const x = 1;
  const a = <Object>[x, 'x$x'];
  const b = a;
  List<Object> inner() => const <Object>[...b];
  {
    const x = 2;
    const a = 'other';
    print([
      const <Object>[...b],
      const <Object>[...b, x, a]
    ]);
    print(identical(const <Object>[...b], const <Object>[1, 'x1']));
  }
  print(identical(inner(), a));
}

void main() {
  print(const <int>[
    ...<int>[1, 2]
  ]);
  print([
    identical(const <int>[
      ...<int>[1, 2]
    ], base),
    identical(const <int>[...alias], base),
    identical(const <int>[...(alias)], base),
    identical(const <int>[...parenthesized], base),
    identical(const <int>[...(wide as List<int>)], base),
    identical(const <int>[...?nullable], base),
    identical(const <int>[...?noneToo], empty),
    identical(const <int>[...empty, ...emptyToo, ...alias, ...empty], base),
    identical(const <int>[...between], base),
    identical(const <int>[if (yes) ...alias], base),
    identical(const <int>[if (!yes) 7 else ...alias], base),
    identical(const <int>[...(yes ? alias : empty)], base),
  ]);
  print(const <int>[...alias, 3, ...alias]);
  print(const <num>[...alias, 1.5]);

  print(const <int, String>{...mapToo});
  print(const <int>{...setToo});
  print([
    identical(const <int, String>{...mapToo}, map),
    identical(const <int, String>{...?mapToo}, const <int, String>{1: 'a'}),
    identical(const <int>{...setToo}, set),
    identical(const <int>{...base}, set),
    identical(const <int>[...setToo], base),
  ]);

  print([identical(A.copy, A.own), identical(A().field, base)]);
  print([identical(c.v, base), identical(c.v, c.w)]);
  print(identical(byDefault(), base));
  print([
    matches(const <int>[1, 2]),
    matches(const <int>[1, 2, 3]),
    matches(const <int>[1])
  ]);
  locals();
}
