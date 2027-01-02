// A default value sees none of the parameters of its own list, so a name that one of them
// also has is that of the constant, the function, the type or the import outside.
import 'dart:math' as math;

const x = 1;
int top() => 7;

class V {
  const V([this.v = 3]);
  final Object v;
  String toString() => 'V$v';
}

Object a1({int x = x}) => x;
Object a2([Object x = 'd$x']) => x;
Object a3([Object x = const [x]]) => x;
Object a4([Object top = top]) => (top as Function)();
Object a5([Object V = V]) => '$V'.isNotEmpty;
Object a6([Object V = const V(x)]) => V;
Object a7([Object math = math.pi]) => math;

class C {
  static const k = 2;
  static int s() => 8;
  const C();
  Object m([int k = k]) => k;
  Object n([Object k = const [k, 'e$k']]) => k;
  Object t([Object s = s]) => (s as Function)();
  static Object u({Object k = k}) => k;
}

class K {
  static const j = 6;
  const K([this.v = j, int j = j]) : w = j;
  final Object v, w;
}

enum E {
  one,
  two;

  Object m([Object one = one]) => one;
  Object n([Object two = const [two]]) => two;
}

extension X on int {
  static const q = 5;
  static int r() => 9;
  Object m([Object q = q]) => q;
  Object n([Object q = const [q, 'f$q']]) => q;
  Object t([Object r = r]) => (r as Function)();
  static Object u({Object q = q}) => q;
}

extension type T(int it) {
  static const q = 4;
  static int r() => 10;
  Object m([Object q = q]) => q;
  Object t([Object r = r]) => (r as Function)();
}
mixin M {
  static const g = 11;
  Object m([Object g = g, Object h = const [g]]) => [g, h];
}

class N with M {}

String before(int x, [Object a = const ['d$x'], int b = x]) => '$x $a $b';
String both({int x = 5, int y = x}) => '$x $y';

class Two {
  Two(int x, {this.c = const ['e$x'], this.d = x});
  const Two.k(int x, {this.c = x, this.d = 'f$x'});
  final Object c, d;
  Object m(int x, {Object a = x}) => [x, a];
}

Iterable<Object> lazy(int x, [int b = x]) sync* {
  x++;
  yield [x, b];
}

Future<Object> later(int x, [int b = x]) async {
  await null;
  x++;
  return [x, b];
}

// The caller has a constant of that name too.
Object caller() {
  const x = 9;
  return [
    before(x),
    a2(),
    const ['d$x'],
    const Two.k(x).d,
    'f$x'
  ];
}

void main() async {
  print([before(3), both(), both(x: 7)]);
  print([Two(4).c, Two(4).d, const Two.k(5).c, Two.k(6).d, Two(1).m(8)]);
  print([lazy(1).toList(), await later(2)]);
  print([a1(), a2(), a3(), a4(), a5(), a6(), a7()]);
  print([C().m(), C().n(), C().t(), C.u(), K().v, K().w, const K().w]);
  print([
    E.one.m(),
    E.one.n(),
    1.m(),
    1.n(),
    1.t(),
    X.u(),
    T(1).m(),
    T(1).t(),
    N().m()
  ]);
  const y = 5;
  Object h([int y = y]) => y;
  Object i({Object y = const [y]}) => y;
  print([h(), i(), (([int y = y]) => y)()]);
  String local(int x, [int b = x]) => '$x $b';
  print([local(9), ((int x, {int z = x}) => x + z)(10)]);
  Object around(int z, [int y = y, Object w = const ['g$y']]) {
    const z = 20;
    Object inner([int z = z, int y = z]) => [z, y];
    return [y, w, inner(), inner(1)];
  }

  print(around(0));
  print(around(0, 1));
  print(caller());
}
