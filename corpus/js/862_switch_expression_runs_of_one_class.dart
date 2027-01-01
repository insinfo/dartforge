// Switch expressions whose consecutive cases test the same class at the root:
// guards with effects, a refutable last case, generic and nested patterns, a
// subclass run, captured variables and cases of one class apart.
var reads = 0;
var log = <String>[];

sealed class S {}

class A extends S {
  final int x;
  int get counted {
    reads++;
    return x;
  }

  A(this.x);
}

class B extends S {
  final String s;
  B(this.s);
}

class C extends A {
  C(super.x);
}

class Box<T> {
  final T v;
  Box(this.v);
}

bool note(String m) {
  log.add(m);
  return true;
}

String f1(S v) => switch (v) {
      A(x: var x) when x > 10 => 'a big $x',
      A(x: 0) => 'a zero',
      A(x: var x) => 'a $x',
      B(s: var s) when s.isEmpty => 'b empty',
      B(s: var s) => 'b $s',
    };

// The last case of the A run is refutable: an A falls to the next run.
String f2(Object? v) => switch (v) {
      A(x: var x) when x > 10 => 'a big $x',
      A(x: 1) => 'a one',
      B(s: 'q') => 'b q',
      A(counted: var c) when c < 0 => 'a neg $c',
      C() => 'c',
      A() => 'a other',
      null => 'null',
      _ => v is B ? 'other B' : 'other',
    };

// Guards with effects, in order.
String f3(S v) => switch (v) {
      A(x: var x) when note('g1 $x') && x == 1 => 'one',
      A(x: var x) when note('g2 $x') && x == 2 => 'two',
      A(counted: var c) when note('g3 $c') && c == 3 => 'three',
      A() => 'a',
      B() => 'b',
    };

// Parenthesized and nested object patterns.
String f4(Object v) => switch (v) {
      (A(x: var x)) when x.isEven => 'even $x',
      (A(x: var x)) => 'odd $x',
      Box<int>(v: var i) when i > 5 => 'box big $i',
      Box<int>(v: var i) => 'box int $i',
      Box<String>(v: var s) => 'box str $s',
      Box(v: A(x: var x)) => 'box a $x',
      Box() => 'box',
      _ => 'other',
    };

// A run on a subclass, the value statically the superclass.
String f5(A v) => switch (v) {
      C(x: var x) when x > 0 => 'c pos',
      C() => 'c',
      A(x: var x) => 'a $x',
    };

// Closures that capture case variables.
List<int Function()> fs = [];
int f6(S v) => switch (v) {
      A(x: var x) when (fs..add(() => x)).isNotEmpty && x > 100 => x,
      A(x: var x) => (fs..add(() => x * 2)).length,
      B(s: var s) => s.length,
    };

// A not-exhaustive switch over a non-sealed type with a default.
String f7(Object v) => switch (v) {
      int(isEven: true) => 'even',
      int() => 'int',
      String(length: 0) => 'empty',
      String(length: var n) => 'str $n',
      _ => 'other',
    };

// The same class, cases not consecutive.
String f8(S v) => switch (v) {
      A(x: 1) => 'one',
      B() => 'b',
      A(x: var x) => 'a $x',
    };

void main() {
  for (final v in [A(0), A(5), A(20), C(7), B(''), B('z')]) print(f1(v));
  for (final v in [A(20), A(1), B('q'), B('r'), A(-3), C(-4), C(2), A(4), null, 3]) {
    print(f2(v));
  }
  print('reads $reads');
  for (final v in [A(1), A(2), A(3), A(4), B('x')]) print(f3(v));
  print(log.join(','));
  print('reads $reads');
  for (final v in [A(2), A(3), Box(7), Box(2), Box('s'), Box(A(9)), Box(1.5), 'x']) {
    print(f4(v));
  }
  for (final v in [C(1), C(-1), A(3)]) print(f5(v));
  for (final v in [A(1), A(200), B('abc')]) print(f6(v));
  print(fs.map((f) => f()).toList());
  for (final v in [2, 3, '', 'ab', 1.5]) print(f7(v));
  for (final v in [A(1), B('b'), A(2)]) print(f8(v));
}
