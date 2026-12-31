// ddc-wrong: dartdevc 3.6.2 and dart2js 3.6.2 and 3.14.5 keep one storage for the fields of a mixin that is twice in the chain of superclasses; the VM has one for each application, as the language says (a mixin application is a class with the declarations of the mixin).
// prod-list-class: 45: dart2js cannot be the reference, because it has the same defect as dartdevc.
// A mixin that is twice in the chain of superclasses: `extends M` and then
// `with M`, or `with M, M`. Each copy has its own fields, `super` reaches the
// one below, and the methods of both copies use the one above.
int count = 0;
int next(String s) {
  print('init $s');
  return ++count;
}

mixin class MC {
  late int _m;
  int _p = 0;
  int? _n;
  late int? _ln;
  final List<int> _l = [];
  int get m => _m;
  set m(int v) => _m = v;
  int get p => _p;
  set p(int v) => _p = v;
  int? get n => _n;
  int? get ln => _ln;
  void setN(int? v) {
    _n = v;
    _ln = v;
  }

  List<int> get l => _l;
}

class E extends MC {
  int superM() => super._m;
  int superP() => super._p;
  int? superN() => super._n;
  int? superLn() => super._ln;
  void superSetP(int v) => super._p = v;
  List<int> get superL => super._l;
}

class F extends E with MC {}

class G extends F with MC {
  int gp() => super._p;
  List<int> get gl => super._l;
}

mixin class Pub {
  int n = 1;
  late final int k = n * 10;
  late final int once;
  late int z = next('z');
  void inc() => n++;
}

class A1 extends Pub {
  int superN() => super.n;
  int superK() => super.k;
  int superZ() => super.z;
  int superOnce() => super.once;
  void superInc() => super.inc();
}

class B1 extends A1 with Pub {
  void both() {
    inc();
    superInc();
    super.n += 5;
  }
}

mixin M {
  int a = next('a');
  final int b = next('b');
  int sum() => a + b;
}
class T = Object with M, M;

class U1 extends Object with M {}

class U2 extends U1 with M {
  int below() => super.a;
}

mixin class Outer = Object with M;

class V extends U1 with Outer {}

class W1 extends Outer {}

class W2 extends W1 with M {}

abstract class Base {
  void inc();
  int get c;
}

class Root implements Base {
  int c = 100;
  void inc() {
    c++;
  }
}

mixin On on Root {
  int d = 0;
  @override
  void inc() {
    d++;
    super.inc();
  }

  String show() => '$d $c';
}

class X1 extends Root with On {
  int d1() => super.d;
}

class X2 extends X1 with On {
  int d2() => super.d;
}

mixin class Gen<X> {
  List<X> items = <X>[];
  X? last;
  void add(X x) {
    items.add(x);
    last = x;
  }

  Type get type => X;
}

class H1 extends Gen<int> {
  List<int> get lower => super.items;
  int? get lowerLast => super.last;
}

class H2 extends H1 with Gen<int> {}

mixin class Over {
  int o = 1;
  int get twice => o * 2;
}

class O1 extends Over {
  @override
  int o = 2;
  int superO() => super.o;
}

class O2 extends O1 with Over {
  int mid() => super.o;
}

class O3 extends O2 {
  @override
  int get o => 30;
  @override
  set o(int v) {
    super.o = v;
  }
}

class K {
  final int v;
  const K(this.v);
}

mixin class Fin {
  final int f = 7;
  final K k = const K(1);
}

class C1 extends Fin {
  int get lowF => super.f;
}

class C2 extends C1 with Fin {
  int get upF => super.f;
}

void t(String name, Object? Function() f) {
  try {
    print('$name ${f()}');
  } catch (e) {
    print(
        '$name ${e is TypeError ? 'TypeError' : e is NoSuchMethodError ? 'NoSuchMethodError' : e is Error ? 'Error' : e}');
  }
}

void main() {
  final f = F();
  f.m = 1;
  t('m', () => f.m);
  t('superM', f.superM);
  f.p = 7;
  t('p', () => f.p);
  t('superP', f.superP);
  f.superSetP(9);
  t('p', () => f.p);
  t('superP', f.superP);
  t('n', () => '${f.n} ${f.superN()}');
  t('ln', () => f.ln);
  f.setN(null);
  t('ln', () => f.ln);
  t('superLn', f.superLn);
  f.setN(3);
  t('n', () => '${f.n} ${f.superN()} ${f.ln}');
  f.l.add(1);
  t('l', () => '${f.l} ${f.superL}');
  final g = G();
  g.p = 3;
  g.l.add(5);
  t('g', () => '${g.p} ${g.gp()} ${g.superP()} ${g.l} ${g.gl} ${g.superL}');
  final E e = f;
  e.p = 4;
  t('e', () => '${f.p} ${f.superP()}');
  final plain = E();
  plain.p = 2;
  t('plain', () => '${plain.p} ${plain.superP()}');
  final b = B1();
  b.both();
  t('b', () => '${b.n} ${b.superN()} ${b.k} ${b.superK()}');
  t('z', () => '${b.superZ()} ${b.z} ${b.z}');
  b.once = 1;
  t('once', () => b.once);
  t('superOnce', b.superOnce);
  t('once again', () {
    b.once = 2;
    return b.once;
  });
  t('T', () => T().sum());
  t('U2', () {
    final u = U2();
    return '${u.a} ${u.b} ${u.below()}';
  });
  t('V', () => V().sum());
  t('W2', () => W2().sum());
  final x = X2();
  x.inc();
  x.inc();
  t('x', () => '${x.show()} ${x.d1()} ${x.d2()}');
  final x1 = X1()..inc();
  t('x1', () => '${x1.show()} ${x1.d1()}');
  final h = H2();
  h.add(1);
  t(
      'h',
      () =>
          '${h.items} ${h.lower} ${h.last} ${h.lowerLast} ${h.type} ${h.items.runtimeType}');
  dynamic d = h;
  t('dynamic', () {
    d.items = <int>[4];
    d.last = 8;
    return '${h.items} ${h.lower} ${h.last} ${h.lowerLast}';
  });
  t('dynamic read', () => '${d.items} ${d.last}');
  final o = O2();
  o.o = 5;
  t('o', () => '${o.o} ${o.mid()} ${o.superO()} ${o.twice}');
  final o3 = O3();
  o3.o = 6;
  t('o3', () => '${o3.o} ${o3.mid()} ${o3.superO()} ${o3.twice}');
  final c = C2();
  t('c', () => '${c.f} ${c.upF} ${c.lowF} ${identical(c.k, C1().k)}');
}
