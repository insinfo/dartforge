// ddc-wrong: dartdevc 3.6.2 stores the initializer of a final field through the setter that the class declares with its name (`setP x` in the constructor) and then fails; the VM and dart2js store the value.
// A final variable and a setter that the program declares with its name: the
// initializer stores the value and the setter is only what a write calls (JS17).
import 'lib.dart' deferred as other;

class C {
  final String name;
  C(this.name);
  set name(String v) {
    print('set $v');
  }
}

class D {
  final String name = 'init';
  set name(String v) {
    print('setD $v');
  }
}

class L {
  late final String name = 'late';
  set name(String v) {
    print('setL $v');
  }
}

class P {
  final String _n;
  P(this._n);
  set _n(String v) {
    print('setP $v');
  }
}

class S extends C {
  S(super.name);
}

class O extends C {
  O(String s) : super(s);
  @override
  set name(String v) {
    print('setO $v');
    super.name = v;
  }
}

class G<T> {
  final T item;
  G(this.item);
  set item(covariant T v) {
    print('setG $v');
  }
}

abstract class A {
  set name(String v);
}

class I implements A {
  final String name;
  I(this.name);
  set name(String v) => print('setI $v');
}

class K {
  final String name;
  const K(this.name);
  set name(String v) => print('setK $v');
}

class Q {
  final int length;
  Q(this.length);
  set length(int v) => print('setQ $v');
}

enum E {
  a('x'),
  b('y');

  const E(this.label);
  final String label;
  set label(String v) {
    print('setE $v');
  }
}

enum H {
  a;

  final int plus = 7;
}

int _p = 1;
int get pair => _p;
set pair(int v) {
  print('pair $v');
  _p = v;
}

final String top = 'top';
set top(String v) => print('setTop $v');
final int only = DateTime.now().year > 0 ? 7 : 8;
set only(int v) => print('setOnly $v');
late final int lazy = _p + 1;
set lazy(int v) => print('setLazy $v');
const int konst = 9;
set konst(int v) => print('setKonst $v');
final int unread = 9;
set unread(int v) => print('setUnread $v');
// Read here and written in the part, or the other way round.
final int readHere = 29;
set readHere(int v) => print('setReadHere $v');
final int writtenHere = 39;
set writtenHere(int v) => print('setWrittenHere $v');
final int unwritten = 19;
set unwritten(int v) => print('setUnwritten $v');

class T {
  static final String s = 'static';
  static set s(String v) => print('setS $v');
  static late final int l = _p + 2;
  static set l(int v) => print('setL $v');
  static const int k = 4;
  static set k(int v) => print('setK $v');
  static final int w = 14;
  static set w(int v) => print('setW $v');
}

extension X on int {
  static final int e = 6;
  static set e(int v) => print('setE $v');
  static late final int r = 8;
  static set r(int v) => print('setR $v');
  static void inside() {
    e = 5;
    print(e);
    r += 1;
  }
}

mixin M {
  static final int m = 3;
  static set m(int v) => print('setM $v');
}
extension type Y(int i) {
  static final int y = 2;
  static set y(int v) => print('setY $v');
}

abstract class Up {
  set up(int v) => print('Up $v');
}

abstract class Down extends Up {
  final int up;
  Down(this.up);
  @override
  set up(int v);
}

class Bottom extends Down {
  Bottom(super.up);
}

class N<T> {
  final T? _opt;
  N(this._opt);
  set _opt(T? v) => print('setN $v');
}

class Impl implements C {
  @override
  final String name;
  Impl(this.name);
  @override
  set name(String v) {
    print('setImpl $v');
  }
}

class Inc {
  final int n;
  Inc(this.n);
  set n(int v) => print('setInc $v');
  void bump() {
    n += 1;
    n++;
    print(n);
    this.n = 9;
    print(this.n);
  }
}

class Named {
  static final String name = 'static name';
  static set name(String v) => print('setNamed $v');
}

enum F {
  a;

  final int _q = 7;
  set _q(int v) {
    print('setF $v');
  }

  static final int f = 5;
  static set f(int v) => print('setSF $v');
}

Future<void> main() async {
  final c = C('x');
  c.name = 'z';
  print(c.name);
  final d = D();
  d.name = 'z';
  print(d.name);
  final l = L();
  l.name = 'z';
  print(l.name);
  final p = P('x');
  p._n = 'z';
  print(p._n);
  final s = S('s');
  s.name = 'z';
  print(s.name);
  final o = O('o');
  o.name = 'z';
  print(o.name);
  final g = G<int>(1);
  g.item = 2;
  print(g.item);
  final i = I('i');
  i.name = 'z';
  print(i.name);
  (i as A).name = 'q';
  const k = K('k');
  k.name = 'z';
  print(k.name);
  final q = Q(3);
  q.length = 5;
  print(q.length);
  q.length += 1;
  E.a.label = 'z';
  print(E.a.label);
  print(E.b.label);
  dynamic y = C('dyn');
  y.name = 'w';
  print(y.name);
  dynamic e = E.a;
  e.label = 'w';
  print(e.label);

  F.a._q = 1;
  print(F.a._q);
  final bottom = Bottom(3);
  bottom.up = 4;
  print(bottom.up);
  final nn = N<int>(1);
  nn._opt = 2;
  print(nn._opt);
  print(N<int>(null)._opt);
  final C im = Impl('im');
  im.name = 'z';
  print(im.name);
  Inc(1).bump();
  Named.name = 'z';
  print(Named.name);
  print(top);
  print(only);
  print(lazy);
  print(konst);
  print(pair);
  pair = 2;
  print(pair);
  top = 'a';
  print(top);
  lazy = 3;
  print(lazy);
  konst = 4;
  print(konst);
  unread = 5;
  print(readHere);
  writtenHere = 1;
  print(unwritten);
  T.s = 'b';
  print(T.s);
  T.l = 4;
  print(T.l);
  T.k = 5;
  print(T.k);
  print(T.w);
  F.f = 1;
  print(F.f);
  X.e = 1;
  print(X.e);
  X.r = 2;
  print(X.r);
  X.inside();
  M.m = 1;
  print(M.m);
  Y.y = 1;
  print(Y.y);
  await other.loadLibrary();
  other.go();
  print(top);
  print(pair);
}
