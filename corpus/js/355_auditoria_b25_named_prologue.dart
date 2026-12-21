// ddc-wrong: dartdevc 3.6.2 checks the named arguments of dynamic calls against plain `{}` objects, so parameters named toString, constructor or hasOwnProperty crash it with an unhandled exception; the VM is right.
// Attacks: the named-parameter prologue (d3921f55, shapes.rs: inline
// `o && "k" in o ? o.k : d` again, t$O opt-in) together with the minifier's
// property renaming. Covers: evaluation order of named arguments written in a
// different order than declared and interleaved with positional ones;
// explicit null vs omitted with non-null defaults; const defaults (identity);
// names that exist on Object.prototype (`toString`, `constructor`,
// `valueOf`, `hasOwnProperty`, `isPrototypeOf`, `propertyIsEnumerable`, `toLocaleString`); dynamic
// calls, Function.apply with Symbols, noSuchMethod's namedArguments, tear-offs,
// generic instantiation with named arguments, super parameters, redirecting
// factories and closures.

final order = <String>[];
T note<T>(String s, T v) {
  order.add(s);
  return v;
}

class Def {
  const Def(this.n);
  final int n;
}

String f(int p, {int a = 1, int? b = 2, Def d = const Def(3), String? c}) =>
    'p$p a$a b$b d${d.n} c$c';

Def defOf({Def d = const Def(3)}) => d;

String protoNames({
  int toString = 1,
  int? constructor,
  int valueOf = 3,
  String? hasOwnProperty,
  int isPrototypeOf = 5,
  int? propertyIsEnumerable,
  int? toLocaleString,
}) =>
    '$toString $constructor $valueOf $hasOwnProperty $isPrototypeOf $propertyIsEnumerable $toLocaleString';

String gen<T>(T x, {T? y, int z = 9}) => '$T $x $y $z';

class Recorder {
  @override
  dynamic noSuchMethod(Invocation i) {
    final n = i.namedArguments;
    return '${i.positionalArguments} ${n.length} ${n.containsKey(#a)} '
        '${n.containsKey(#b)} ${n[#b]} ${n[#a]}';
  }
}

class Base {
  final int x;
  final int y;
  Base({this.x = 10, this.y = 20});
}

class Derived extends Base {
  final int z;
  Derived({super.y, this.z = 30, super.x});
}

abstract class Shape {
  factory Shape({int sides}) = Poly;
  int get sides;
}

class Poly implements Shape {
  @override
  final int sides;
  Poly({this.sides = 4});
}

void main() {
  print(f(note('p', 0), c: note('c', 'x'), b: note('b', 5), a: note('a', 6)));
  print(order);
  order.clear();
  print(f(0, b: note('b', null), d: note('d', const Def(7))));
  print(order);
  print(f(0));
  print(f(0, b: null));
  print(f(0, c: null, a: 4));
  print(identical(defOf(), defOf()));
  print(identical(defOf(), const Def(3)));
  print(identical(defOf(d: const Def(3)), defOf()));

  print(protoNames());
  print(protoNames(valueOf: 30));
  print(protoNames(toString: 10, constructor: 20, hasOwnProperty: 'h'));
  print(protoNames(propertyIsEnumerable: 60, isPrototypeOf: 50));
  print(protoNames(constructor: null, toLocaleString: null));

  dynamic df = f;
  print(df(1, b: 3));
  print(df(1, c: 'dyn', a: 2));
  try {
    print(df(1, nope: 3));
  } on NoSuchMethodError {
    print('NoSuchMethodError');
  }
  dynamic dp = protoNames;
  print(dp(toString: 7, toLocaleString: 8));
  print(Function.apply(f, [2], {#b: null, #a: 3}));
  print(Function.apply(protoNames, [], {#constructor: 4, #valueOf: 6}));
  final tear = f;
  print(tear(3, d: const Def(9)));
  final String Function(int, {int? y, int z}) gi = gen<int>;
  print(gi(1));
  print(gi(1, z: 2, y: 3));
  print(Function.apply(gi, [5], {#y: 6}));
  dynamic dgi = gi;
  print(dgi(7, y: null));

  dynamic r = Recorder();
  print(r.anything(1, b: 2, a: 3));
  print(r.anything(b: null));

  final d1 = Derived();
  final d2 = Derived(x: 1, z: 3);
  final d3 = Derived(y: 2);
  print('${d1.x} ${d1.y} ${d1.z} ${d2.x} ${d2.y} ${d2.z} ${d3.x} ${d3.y}');
  print(Shape().sides);
  print(Shape(sides: 6).sides);

  String closure({int a = 1, int b = 2}) => '$a$b';
  print('${closure()} ${closure(b: 5)} ${closure(b: 6, a: 7)}');
  final anon = ({String s = 'd', String? t}) => '$s$t';
  print('${anon()} ${anon(t: 't')} ${anon(s: 'S', t: null)}');
}
