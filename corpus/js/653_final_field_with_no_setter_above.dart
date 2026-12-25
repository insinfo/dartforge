// ddc-wrong: dartdevc 3.6.2 finds no setter for a dynamic write of a final field over an assignable field (NoSuchMethodError), and `super.w` of an unset late final field gives null; the VM and dart2js -O2 are right.
// A final field over a member that has no setter in the chain of superclasses:
// a write is a `NoSuchMethodError`. Over a real setter, the write reaches it.
class A {
  late final int x = 1;
}

class B extends A {
  final int x = 2;
}

abstract class C {
  set y(int v);
  int get y;
}

class D extends C {
  final int y = 3;
  set y(int v) => print('D.y= $v');
}

abstract class E extends C {
  final int y = 4;
}

class F extends E {
  set y(int v) => print('F.y= $v');
}

class G {
  late final int w;
}

class H extends G {
  final int w = 5;
  int get sw => super.w;
}

class I {
  late int q = 1;
}

class J extends I {
  final int q = 6;
  int get sq => super.q;
}

class K {
  final int r = 1;
}

class L extends K {
  final int r = 2;
}

abstract interface class S {
  int s = 0;
}

abstract class T implements S {}

class U extends T {
  final int s = 1;
  set s(int v) => print('U.s= $v');
}

class V {
  int get t => 1;
}

class W extends V {
  final int t = 2;
}

class X {
  num u = 1;
}

class Y extends X {
  final int u = 2;
  num get su => super.u;
}

class Z extends Y {
  final int u = 3;
}

mixin N {
  final int x = 9;
}

class O extends A with N {}

class G2<T> {
  T? v;
}

class G3 extends G2<int> {
  final int v = 4;
  int? get sv => super.v;
}

void t(String n, void Function() f) {
  try {
    f();
    print('$n ok');
  } catch (e) {
    print('$n ${e is NoSuchMethodError ? 'NoSuchMethodError' : 'Error'}');
  }
}

void main() {
  dynamic b = B();
  t('b', () => b.x = 3);
  print(b.x);
  dynamic d = D();
  t('d', () => d.y = 3);
  print(d.y);
  dynamic f = F();
  t('f', () => f.y = 3);
  print(f.y);
  dynamic h = H();
  t('h', () => h.w = 3);
  print(h.w);
  t('hs', () => print(h.sw));
  t('h2', () => h.w = 4);
  dynamic j = J();
  t('j', () => j.q = 3);
  print('${j.q} ${j.sq}');
  dynamic l = L();
  t('l', () => l.r = 3);
  print(l.r);
  dynamic u = U();
  t('u', () => u.s = 3);
  print(u.s);
  dynamic w = W();
  t('w', () => w.t = 3);
  print(w.t);
  dynamic z = Z();
  t('z', () => z.u = 3.5);
  print('${z.u} ${z.su}');
  X x = Y();
  t('x', () => x.u = 4.5);
  print('${x.u} ${(x as Y).su}');
  dynamic o = O();
  t('o', () => o.x = 3);
  print(o.x);
  dynamic g = G3();
  t('g', () => g.v = 7);
  print('${g.v} ${g.sv}');
}
