// The fields of an enum without a declared constructor: each value runs the
// implicit one (`buildEnumSyntheticConstructors` of the CFE), which evaluates
// the initializers of the enum's fields. They used to stay at zero or null,
// without any error. (A mixin with a field is an error in an enum: what comes
// from a mixin is an accessor, and the enum's field goes over it.)

class Point {
  final int x;
  final String label;
  const Point(this.x, this.label);
  @override
  String toString() => 'Point($x, $label)';
}

int twice(int x) => 2 * x;
const shared = [1, 2];

/// One field per representation.
enum Plain {
  a,
  b;

  final int i = 7;
  final double d = 1.5;
  final double fromInt = 2;
  final bool t = true;
  final String s = 'text';
  final int? none = null;
  final num u = 3;
  final Object o = #symbol;
  final (int, String) r = (1, 'r');
  final int Function(int) f = twice;
  final Point p = const Point(1, 'k');
  final List<int> l = shared;
  int get sum => i + d.toInt();
}

/// Fields over the members of mixins: a getter with a body, an abstract one, a
/// getter and setter pair, a private one; and over an interface's.
mixin Weight {
  int get weight => 1;
  String get unit;
  int get _secret => 2;
  String get text => '$weight$unit$_secret';
}

mixin Tagged<T> on Weight {
  List<T> get tags;
  int get score => weight + tags.length;
  set score(int v) {}
  Type get type => T;
}

abstract interface class Sized {
  int get size;
}

enum Mixed with Weight, Tagged<String> implements Sized {
  p,
  q;

  @override
  final int weight = 40;
  @override
  final String unit = 'kg';
  @override
  final int _secret = 9;
  @override
  final List<String> tags = const ['x', 'y'];
  @override
  final int size = 4;
}

enum OverPair with Weight, Tagged<int> {
  m;

  @override
  final int score = 12;
  @override
  final String unit = 't';
  @override
  final List<int> tags = const [];
}

/// Generic, with and without explicit type arguments.
enum Generic<T> {
  x<int>(),
  y<String>(),
  z;

  final int code = 11;
  final List<T> empty = const [];
  bool accepts(Object? o) => o is T;
}

/// Declared constructors next to the implicit one: with initializers and
/// parameters, named, and a factory (which does not replace the implicit one).
enum Declared with Weight {
  one(10),
  two.twice(10);

  const Declared(this.v);
  const Declared.twice(int v) : v = v * 2;
  final int v;
  final String s = 'declared';
  @override
  final String unit = 'g';
}

enum WithFactory {
  first,
  second;

  factory WithFactory.of(int i) => i == 0 ? first : second;
  final int n = 5;
}

/// Values that reach one another through their fields.
enum Chain {
  start;

  final Next next = Next.n;
}

enum Next {
  n;

  final Last last = Last.z;
  final List<Last> all = Last.values;
}

enum Last {
  y,
  z;

  final double k = 0.25;
}

const byValue = {Chain.start: Next.n};

class User {
  static const c = Chain.start;
  final Last last;
  const User(this.last);
}

const user = User(Last.z);

void main() {
  for (final v in Plain.values) {
    print('$v ${v.index} ${v.name} ${v.i} ${v.d} ${v.fromInt} ${v.t} ${v.s}');
    print('${v.none} ${v.u} ${v.o} ${v.r} ${v.f(4)} ${v.p} ${v.l} ${v.sum}');
  }
  print(identical(Plain.a.p, Plain.b.p) && identical(Plain.a.l, shared));
  for (final v in Mixed.values) {
    print('$v ${v.size} ${v.text} ${v.tags} ${v.score} ${v.type}');
  }
  const Weight asMixin = Mixed.q;
  const Sized asInterface = Mixed.q;
  print('${asMixin.weight} ${asMixin._secret} ${asInterface.size}');
  print(
      '${OverPair.m.score} ${(OverPair.m as Tagged).score} ${OverPair.m.text} ${OverPair.m.type}');
  for (final v in Generic.values) {
    print('$v ${v.code} ${v.empty} ${v.accepts(1)} ${v.accepts('s')} ${v.runtimeType}');
  }
  for (final v in Declared.values) {
    print('$v ${v.v} ${v.s} ${v.text}');
  }
  print('${WithFactory.of(0).n} ${WithFactory.of(1)} ${WithFactory.of(1).n}');
  print('${Chain.start.next.last.k} ${byValue[User.c]!.all} ${user.last.k}');
  print(identical(Next.n.all, Last.values));

  final dynamic d = Plain.b;
  print('${d.i} ${d.d} ${d.s}');
  try {
    d.i = 3;
    print('written');
  } on NoSuchMethodError {
    print('no setter');
  }
  print(switch (Mixed.q) { Mixed(size: 4, :final score) => 'matched $score', _ => 'none' });
}
