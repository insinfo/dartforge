// vm-wrong: a record compared with itself answers `true` without comparing its fields; with a field that is different from itself (`double.nan`, or an object whose `==` answers `false`) the documentation of `Record.==` asks for `false` (UP113)
// `==` of records, positional, named and nested: the same shape and equal
// fields, by the `==` of the field of the left record, whatever the static type
// and also when both sides are the same object.
class Loud {
  final String name;
  final bool Function(Loud) equal;
  Loud(this.name, this.equal);
  @override
  bool operator ==(Object other) {
    print('  $name == ${other is Loud ? other.name : other}');
    return other is Loud && equal(other);
  }

  @override
  int get hashCode => 1;
}

@pragma('dart2js:noInline')
@pragma('vm:never-inline')
T itself<T>(T x) => x;

bool same<T>(T a, T b) => a == b;

void show(String text, bool Function() f) {
  try {
    print('$text ${f()}');
  } on StateError catch (e) {
    print('$text ${e.message}');
  }
}

void main() {
  // Through a function: dart2js folds `p == p` when it knows the field.
  final num nan = itself(double.nan);
  final pair = ('a', nan), named = (s: 'a', d: nan), mixed = (1, d: nan);
  print([pair == pair, pair != pair, named == named, named != named, mixed == mixed]);
  final Object o = pair, n = named;
  final dynamic d = pair, e = named;
  print([o == o, n == n, d == d, e == e, same(pair, pair), same(named, named), same<Object?>(o, n)]);
  print([[pair].contains(pair), [named].contains(named), <Object>[1, o].contains(o), <dynamic>[n].contains(e)]);
  print([[pair].indexOf(pair), [named].lastIndexOf(named), {pair}.contains(pair), {named: 1}.containsKey(named)]);
  final inside = (pair, 1), insideNamed = (r: named, i: 1), deep = (1, (2, (3, r: (pair,))));
  print([inside == inside, insideNamed == insideNamed, deep == deep, identical(deep, deep)]);
  const c = (double.nan, 1), cn = (d: double.nan);
  print([c == itself(c), cn == itself(cn), identical(c, itself(c)), identical(cn, itself(cn))]);
  final int Function(int) f = (x) => x;
  final fine = (1, 'x', true, null, f), fineNamed = (i: 1, s: 'x', b: true, n: null, f: f);
  print([fine == fine, fineNamed == fineNamed, [fine].contains(fine), [fineNamed].contains(fineNamed)]);

  final values = <Object?>[
    (x: 1), (x: 1), (x: 2), (y: 1), (x: 1.5), (x: null), (x: nan), (x: -0.0), (x: 0.0),
    (1, x: 1), (1, x: 1), (1, y: 1), (x: 1, y: 1), (x: 1, y: 1), (y: 1, x: 2),
    (x: (x: 1)), (x: (x: 1)), (x: (1,)), (x: (1,)), (1,), (1,), (1, 1), (nan,), null, 1, 'x', [1],
    (x: [1]), (x: const [1]), (x: const [1]), (s: 'a' * 3), (s: 'aaa'), ('a' * 3,), ('aaa',),
  ];
  for (final a in values) {
    print([for (final b in values) a == b ? 1 : 0].join());
  }

  Loud yes(String n) => Loud(n, (_) => true);
  final no = Loud('no', (_) => false);
  final bad = Loud('bad', (o) => throw StateError('from ${o.name}'));
  show('all', () => (yes('a'), p: yes('b')) == (yes('d'), p: yes('e')));
  show('positional', () => (yes('a'), yes('b')) == (yes('d'), yes('e')));
  show('throws', () => (1, p: bad) == (1, p: yes('e')));
  show('throws positional', () => (1, bad) == (1, yes('e')));
  show('shape', () => ((p: bad) as Object) == (q: bad));
  show('length', () => ((bad,) as Object) == (bad, 1));
  show('dynamic', () => ((p: bad) as dynamic) == 1);
  final one = (p: no), two = (no, 1);
  show('itself', () => one == one);
  show('itself positional', () => two == two);
  show('itself in a list', () => [two].contains(two));
  show('nested', () => (r: (p: yes('a'))) == (r: (p: yes('b'))));
  show('null field', () => (p: null as Loud?) == (p: yes('b')));
}
