// `super.x` and `super.x = v` reach the field above, never the one that
// overrides it: a mixin applied more than once has a field per application,
// and a `final` or abstract field is no setter.
mixin M {
  int m = 0;
  int get r => m;
}

class A with M {
  int superM() => m;
}

class B extends A with M {
  int sup() => super.m;
  void setSup(int v) {
    super.m = v;
  }
}

class C extends B with M {
  int sup2() => super.m;
}

class P {
  int a = 1;
  int get aRead => a;
}

class R extends P {
  @override
  final int a = 3;
}

class S extends R {
  void w(int v) {
    a = v;
  }

  void ws(int v) {
    super.a = v;
  }
}

class R2 extends P {
  @override
  int a = 3;
}

class S2 extends R2 {
  void ws(int v) {
    super.a = v;
  }

  int g() => super.a;
}

mixin L {
  late int l;
  late final int once;
  int get readL => l;
}

class LA with L {
  int superL() => l;
}

class LB extends LA with L {
  int upL() => super.l;
  void setUp(int v) {
    super.l = v;
    super.once = v;
  }

  int upOnce() => super.once;
}

class LC extends LB with L {}

mixin N on A {
  int inner() => super.m;
  void setInner(int v) {
    super.m = v;
  }
}

class NA extends B with N, M {}

abstract class Q extends P {
  @override
  abstract int a;
}

class QR extends Q {
  @override
  final int a = 6;
  void up(int v) {
    super.a = v;
  }

  int g() => super.a;
}

String t(Object? Function() f) {
  try {
    return '${f()}';
  } catch (e) {
    return e is Error && e is! TypeError ? 'LateError' : '${e.runtimeType}';
  }
}

void main() {
  final b = B()..m = 1;
  print('${b.m} ${b.sup()} ${b.superM()} ${b.r}');
  b.setSup(2);
  print('${b.m} ${b.sup()} ${b.superM()} ${b.r}');
  final c = C()..m = 5;
  c.setSup(7);
  print('${c.m} ${c.sup()} ${c.sup2()} ${c.r}');
  final s = S()..w(4);
  print('${s.a} ${s.aRead}');
  s.ws(5);
  print('${s.a} ${s.aRead}');
  P p = s;
  p.a = 7;
  print('${p.a} ${p.aRead}');
  dynamic d = s;
  d.a = 9;
  print('${d.a} ${d.aRead}');
  final s2 = S2()..ws(8);
  print('${s2.a} ${s2.g()}');
  final l = LC();
  l.l = 1;
  print('${l.l} ${l.readL} ${t(l.upL)} ${t(l.superL)}');
  l.setUp(3);
  print('${l.l} ${l.upL()} ${l.upOnce()} ${t(() => l.once)}');
  print(t(() => l.setUp(4)));
  final n = NA()..m = 1;
  print('${n.m} ${n.inner()} ${n.sup()}');
  n.setInner(2);
  print('${n.m} ${n.inner()} ${n.sup()}');
  final q = QR()..up(9);
  print('${q.a} ${q.g()} ${q.aRead}');
}
