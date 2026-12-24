// Implicit casts of `dynamic` values (generic classes, `super`, extensions, compound assignments).
// The CFE converts them where the static type asks for another type; `null` too.
dynamic d = 1;
dynamic n;

class A {
  String f;
  A(this.f);
  String m(String s) => s;
  String operator [](String k) => k;
  void operator []=(String k, String v) {
    print('w$k$v');
  }

  String operator +(String s) => s;
  set p(String v) {
    print('p$v');
  }

  String get p => '';
  dynamic operator *(int i) => i;
  dynamic operator -(int i) => null;
}

class S extends A {
  S() : super('');
  t1() => super + d;
  t2() => super[d];
  t3() {
    super['a'] = d;
  }

  t4() {
    super[d] = 'a';
  }

  t5() {
    super.f = d;
  }

  t6() => super.m(d);
  t7() {
    super.p = d;
  }

  t8() {
    super.f += d;
  }

  t9() {
    super['a'] += d;
  }
}

class G<T> {
  T v;
  G(this.v);
  G.l(List<T> l) : v = l.first;
  T operator +(T o) => o;
  T operator [](T k) => k;
  void operator []=(T k, T v) {
    print('gw$k$v');
  }

  T id(T x) => x;
  set s(T x) {
    print('gs$x');
  }

  G<T> same(dynamic x) => G<T>(x);
  G<List<T>> nest(dynamic x) => G<List<T>>(x);
  T plus(dynamic x) => this + x;
  T idx(dynamic x) => this[x];
  T viaId(dynamic x) => id(x);
  void st(dynamic x) {
    s = x;
  }

  T ret(dynamic x) => x;
  T loc(dynamic x) {
    T y = x;
    return y;
  }

  T late1(dynamic x) {
    late T y = x;
    return y;
  }

  (T, int) rec(dynamic x) => (x, 1);
  T pat(dynamic x) {
    var (T a, _) = (v, 1);
    (a, _) = (x, 1);
    return a;
  }
}

class GS<T> extends G<T> {
  GS(dynamic x) : super(x);
  GS.l(dynamic x) : super.l(x);
  GS.r(dynamic x) : this(x);
  GS.f(T v) : super(v);
  GS.g(dynamic x) : this.f(x);
}

mixin MM {}
class GM<T> = G<List<T>> with MM;

class GMS<T> extends GM<T> {
  GMS(dynamic x) : super(x);
}

G<T> mk<T>(dynamic x) => G<T>(x);
T gid<T>(T x) => x;
T gcall<T>(dynamic x) => gid<T>(x);
T grec<T>(int i, dynamic x) => i == 0 ? x : grec<T>(i - 1, x);
void gvoid<T>(T a) {}
void gv2<T>(dynamic x) {
  gvoid<T>(x);
}

extension X<T> on List<T> {
  String operator *(T x) => '$x';
  String operator [](T x) => 'no';
  String em(T x) => '$x';
  set es(T x) {
    print('es$x');
  }

  String operator -(List<T> x) => '$x';
}

extension Y on A {
  void set1(String s) {}
  set ys(String v) {
    print('ys$v');
  }

  String get ys => '';
  String operator /(String s) => s;
}

extension type E<T>(T v) {
  E.c(List<T> l) : v = l.first;
  String operator +(T o) => '$o';
  set z(T o) {
    print('z$o');
  }

  String em(T o) => '$o';
  T operator [](T k) => k;
  void operator []=(T k, String v) {
    print('ew$k$v');
  }
}
T bnd<T extends A>(T t, dynamic x) {
  t + x;
  t[x];
  t['a'] = x;
  return t;
}

class Fld {
  int i = 0;
  int? q;
  A a = A('');
  late int li;
  List<int> l = [0];
  static int s = 0;
  static A sa = A('');
}

int top = 0;
A ta = A('');
void t(String k, Object? Function() f) {
  try {
    print('$k ${f()}');
  } on TypeError {
    print('$k TE');
  } catch (e) {
    print('$k ${e.runtimeType}');
  }
}

void main() {
  final s = S();
  final g = G<String>('');
  final a = A('');
  final fl = Fld();
  t('s1', () => s.t1());
  t('s2', () => s.t2());
  t('s3', () => s.t3());
  t('s4', () => s.t4());
  t('s5', () => s.t5());
  t('s6', () => s.t6());
  t('s7', () => s.t7());
  t('s8', () => s.t8());
  t('s9', () => s.t9());
  t('g+', () => g + d);
  t('g[]', () => g[d]);
  t('g[]=', () {
    g['a'] = d;
  });
  t('g[]=k', () {
    g[d] = 'a';
  });
  t('gid', () => g.id(d));
  t('gs', () {
    g.s = d;
  });
  t('gv', () {
    g.v = d;
  });
  t('same', () => g.same(d));
  t('nest', () => g.nest(<int>[1]));
  t('nestok', () => g.nest(<String>['1']).v);
  t('plus', () => g.plus(d));
  t('idx', () => g.idx(d));
  t('viaId', () => g.viaId(d));
  t('st', () {
    g.st(d);
  });
  t('ret', () => g.ret(d));
  t('loc', () => g.loc(d));
  t('late1', () => g.late1(d));
  t('rec', () => g.rec(d));
  t('pat', () => g.pat(d));
  t('GS', () => GS<String>(d));
  t('GSl', () => GS<String>.l(<int>[1]));
  t('GSr', () => GS<String>.r(d));
  t('GSg', () => GS<String>.g(d));
  t('GSok', () => GS<String>.g('k').v);
  t('GM', () => GM<String>(<int>[] as dynamic));
  t('GMS', () => GMS<String>(<int>[]));
  t('GMSok', () => GMS<String>(<String>[]).v);
  t('mk', () => mk<String>(d));
  t('gcall', () => gcall<String>(d));
  t('grec', () => grec<String>(1, d));
  t('gv2', () => gv2<String>(d));
  t('x*', () => <String>['a'] * d);
  t('xem', () => <String>['a'].em(d));
  t('xes', () {
    <String>['a'].es = d;
  });
  t('x-', () => <String>['a'] - (<int>[1] as dynamic));
  t('xx[]', () => X(<String>['a'])[d]);
  t('ys', () {
    a.ys = d;
  });
  t('ysc', () {
    a.ys += d;
  });
  t('y/', () => a / d);
  t('yset', () => a.set1(d));
  t('e+', () => E<String>('') + d);
  t('ez', () {
    E<String>('').z = d;
  });
  t('eem', () => E<String>('').em(d));
  t('ec', () => E<String>.c(<int>[1] as dynamic));
  t('e[]', () => E<String>('')[d]);
  t('e[]=', () {
    E<String>('')['a'] = d;
  });
  t('e[]=k', () {
    E<String>('')[d] = 'v';
  });
  t('bnd', () => bnd(a, d));
  t('c2', () {
    a.p += d;
  });
  t('c3', () {
    a.f += d;
  });
  t('c4', () {
    fl.i -= 0;
    return fl.i;
  });
  t('c5', () {
    num z = 1;
    z += 'a' as dynamic;
  });
  t('r1', () {
    fl.a *= 1;
  });
  t('r2', () {
    ta *= 1;
  });
  t('r3', () {
    A z = A('');
    z *= 1;
  });
  t('r4', () {
    Fld.sa -= 1;
  });
  t('r5', () {
    fl.a--;
  });
  t('r6', () {
    List<A> l = [A('')];
    l[0] *= 2;
  });
  t('r7', () {
    a.f = (a * 1);
  });
  t('q', () {
    fl.q ??= 'a' as dynamic;
  });
  t('q2', () {
    int? z;
    z ??= 'a' as dynamic;
  });
  t('li', () {
    fl.li = d;
    fl.li = 'a' as dynamic;
  });
  t('st1', () {
    Fld.s = 'a' as dynamic;
  });
  t('l0', () {
    fl.l[0] = 'a' as dynamic;
  });
  t('l1', () {
    List<num> z = [1];
    z[0] += 'a' as dynamic;
  });
  t('ca', () {
    a..f = d;
  });
  t('cb', () {
    a..m(d);
  });
  t('cc', () {
    a..[d] = 'a';
  });
  t('cd', () {
    a..['a'] = d;
  });
  A? na = a;
  t('na', () => na?.m(d));
  t('nb', () {
    na?.f = d;
  });
  t('nc', () => na?[d]);
  t('nd', () {
    na?['a'] = d;
  });
  t('recn', () {
    ({String a, int b}) r = (a: d, b: 1);
    return r;
  });
  t('recnest', () {
    ((String, int), int) r = ((d, 1), 2);
    return r;
  });
  t('recarg', () {
    String f((String, int) r) => r.$1;
    return f((d, 1));
  });
  t('recret', () {
    (String, int) f() => (d, 1);
    return f();
  });
  t('reclist', () => <(String, int)>[(d, 1)]);
  t('recd', () {
    var r = (d, 1);
    return r;
  });
  t('fi', () {
    for (int i = 'a' as dynamic; i < 1; i++) {}
  });
  t('dn', () => -(d as dynamic));
  t('cm', () => A(d).f);
  t(
      'cl',
      () => [1].map((x) {
            String s = d;
            return s;
          }).toList());
  t('cr', () {
    String Function() f = () => d;
    return f();
  });
  t('cr2', () {
    String Function() f = () {
      return n;
    };
    return f();
  });
  t('eq', () => a == n);
  t('is', () => d is String);
  t('li2', () {
    List<String> l = [
      for (final x in [1]) d
    ];
    return l;
  });
  t('li3', () {
    List<String> l = [if (true) d];
    return l;
  });
  t('m1', () {
    Map<String, int> m = {
      for (final x in [1]) d: 1
    };
    return m;
  });
  t('fo', () {
    Set<String> m = {...d};
    return m;
  });
  t('fo2', () {
    Set<String> m = {
      ...<dynamic>[1]
    };
    return m;
  });
  t('sw', () {
    switch (d) {
      case String s:
        return s;
      case int i:
        return i;
    }
    return 0;
  });
  t('thr', () {
    throw d;
  });
}
