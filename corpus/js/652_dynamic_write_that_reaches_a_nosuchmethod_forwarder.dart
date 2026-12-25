// A dynamic write of a final field over an abstract setter: the setter is the
// `noSuchMethod` forwarder of the superclass, and nothing when there is none.
class A {
  set x(num v);
  @override
  dynamic noSuchMethod(Invocation i) {
    print('nsm ${i.memberName} ${i.isSetter} ${i.positionalArguments}');
  }
}

class B extends A {
  final int x = 1;
}

class C extends A {
  int get x => 2;
}

class C2 extends B {
  final int x = 3;
}

class L extends A {
  late final int x = 4;
}

abstract class I {
  set y(int v);
  int get z;
  void m();
}

class D implements I {
  @override
  dynamic noSuchMethod(Invocation i) {
    print('D ${i.memberName} ${i.isSetter} ${i.positionalArguments}');
    return 0;
  }
}

class E extends D {
  final int y = 5;
  final int z = 6;
}

class F extends E {
  @override
  int get y => 7;
}

mixin M {
  final int x = 8;
}

class G extends A with M {}

abstract class Q {
  set w(int v);
  @override
  dynamic noSuchMethod(Invocation i) => print('Q ${i.memberName}');
}

class Q1 extends Q {
  final int w = 1;
}

class Q2 extends Q {}

class Q3 extends Q2 {
  final int w = 2;
}

class P {
  set _p(int v);
  int get _p;
  @override
  dynamic noSuchMethod(Invocation i) {
    print('P ${i.isSetter}');
    return 0;
  }
}

class P1 extends P {
  final int _p = 1;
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
  t('B', () => b.x = 2);
  print(b.x);
  A a = B();
  t('A', () => a.x = 2.5);
  dynamic c = C();
  t('C', () => c.x = 2);
  print(c.x);
  dynamic c2 = C2();
  t('C2', () => c2.x = 2);
  print(c2.x);
  dynamic l = L();
  t('L', () => l.x = 2);
  print(l.x);
  dynamic e = E();
  t('E', () => e.y = 2);
  print(e.y);
  t('E z', () => e.z = 1);
  print(e.z);
  dynamic f = F();
  t('F', () => f.y = 3);
  print(f.y);
  dynamic g = G();
  t('G', () => g.x = 3);
  print(g.x);
  dynamic q1 = Q1();
  t('Q1', () => q1.w = 3);
  print(q1.w);
  dynamic q3 = Q3();
  t('Q3', () => q3.w = 3);
  print(q3.w);
  dynamic p1 = P1();
  t('P1', () => p1._p = 3);
  print(p1._p);
}
