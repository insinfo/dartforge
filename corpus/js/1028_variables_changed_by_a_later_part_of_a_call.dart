// A variable passed to a call keeps the value it had at its place in the text,
// even when a later argument, or the getter that gives the function, changes it.
String three(Object? a, [Object? b, Object? c]) => '$a $b $c';
String named(Object? a, {Object? b, Object? c}) => '$a $b $c';

class Callable {
  String call(Object? a, [Object? b]) => 'call $a $b';
}

class A {
  void Function() change = () {};

  String Function(Object?, [Object?]) get g {
    change();
    return (a, [b]) => 'g $a $b';
  }

  Function get untyped {
    change();
    return (a, [b]) => 'untyped $a $b';
  }

  Callable get object {
    change();
    return Callable();
  }

  String Function(Object?, {Object? n}) get withNamed {
    change();
    return (a, {n}) => 'named $a $n';
  }

  void inside() {
    var x = 1;
    print(g(x, x = 2));
    print(this.g(x, x = 3));
    print(untyped(x, x = 4));
    print(object(x, x = 5));
    print(withNamed(x, n: x = 6));
    print(withNamed(n: x, x = 7));
    change = () => x++;
    print(g(x));
    print(this.g(x));
    print(untyped(x));
    print(object(x));
    print(withNamed(x, n: x));
    change = () {};
  }

  Future<void> later() async {
    var x = 1;
    Future<int> set(int v) async => x = v;
    print(g(x, await set(5)));
    print(untyped(x, await set(6)));
    print(object(x, await set(7)));
    print(withNamed(n: x, await set(8)));
  }
}

class B extends A {
  @override
  String Function(Object?, [Object?]) get g => (a, [b]) => 'other $a $b';
}

extension on A {
  void inExtension() {
    var x = 1;
    print(g(x, x = 2));
    print(this.g(x, x = 3));
    change = () => x++;
    print(g(x));
    print(untyped(x));
    change = () {};
  }
}

class H {
  final String Function(int) f;
  H(this.f);
}

void receiver() {
  var h = H((x) => 'old $x');
  int swap() {
    h = H((x) => 'new $x');
    return 1;
  }

  print(h.f(swap()));
  print(h.f(2));
}

extension type Box(H h) {}

/// The same variable behind `!`, `as`, `?.`, a cascade and an extension type.
void receiverForms() {
  H? h;
  void reset() => h = H((x) => 'old $x');
  int swap() {
    h = H((x) => 'new $x');
    return 1;
  }

  reset();
  print(h!.f(swap()));
  reset();
  print((h as H).f(swap()));
  reset();
  print(h?.f(swap()));
  reset();
  print((h!..f(swap())).f(2));
  reset();
  print(Box(h!).h.f(swap()));
  int? a = 1;
  final three = H((x) => '$x');
  String Function(int, int) two() => (x, y) => '$x $y';
  final Two t = Two(two());
  print(t.f(a!, a = 2));
  print(t.f(a as int, a = 3));
  print(t.f((a), a = 4));
  print(t.n(n: a!, a = 5));
  print(three.f(a));
}

class Two {
  final String Function(int, int) f;
  final String Function(int, {int n}) n = (x, {n = 0}) => '$x $n';
  Two(this.f);
}

class Limits {
  static const int max = 5;
  static const bool flag = true;
  static const double big = 1e21;
}

/// Variables that a pattern declares, and that one assigns.
void patterns(Object y) {
  final a = A();
  final (c, d) = (1, y);
  print(a.g(c, switch (d) { final int c => c + 1, _ => 0 }));
  print(a.g(c, [if (y case final int c) c + 2, for (final (c, d) in [(1, 2)]) c + d]));
  var (e, f) = (1, 2);
  print(a.g(e, () {
    (e, f) = (f, e);
    return e;
  }()));
  print('$e $f');
  var n = 3;
  print(a.g(n, () {
    (x: n,) = (x: 9,);
    return n;
  }()));
  print(a.g(Limits.max, Limits.flag));
  print(a.g(Limits.big, n = 4));
}

/// What only the body writes, and what something that the getter runs writes.
void writers() {
  final a = A();
  for (var i = 0; i < 2; i++) {
    print(a.g(i));
    print(a.g(i, i));
  }
  var x = 1;
  late final int y = x++;
  a.change = () => y;
  print(a.g(x));
  print('$x $y');
  var depth = 0;
  late void Function() step;
  step = () {
    depth++;
    a.change = depth < 3 ? step : () {};
    print(a.g(depth));
  };
  step();
  a.change = () {};
  void inner(int n) {
    for (; n < 3; n++) {
      print(a.g(n));
    }
    a.change = () => n = 9;
    print(a.g(n));
    a.change = () {};
  }

  inner(1);
  Object? promoted = 1;
  var runs = 0;
  void again() {
    if (runs++ < 2 && promoted is int) {
      print(a.g(promoted));
    }
    a.change = () {};
    promoted = 'changed';
  }

  a.change = again;
  again();
}

Future<void> main() async {
  receiver();
  receiverForms();
  patterns(5);
  writers();
  var a = A();
  a.inside();
  a.inExtension();
  await a.later();
  print(a.g(1, (a = B()) is B));
  print(a.g(1, 2));
  a = A();
  print(a.untyped(1, (a = B()) is B));
  var x = 1;
  print(named(c: x, b: x = 2, x));
  print(named(b: x, x = 3));
  print(named(c: x, x, b: x = 4));
  dynamic d = three;
  print(d(x, x = 5, x));
  d = named;
  print(d(c: x, b: x = 6, x));
  dynamic o = A();
  print(o.g(x, x = 7));
  o.change = () => x = 20;
  print(o.g(x));
  print(x);
  for (var i = 0; i < 2; i++) {
    print(A().g(i, i + 1));
  }
}
