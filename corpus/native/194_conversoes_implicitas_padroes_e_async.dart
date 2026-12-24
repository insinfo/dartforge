// Implicit casts of `dynamic` values (patterns, `for`-`in`, conditions, async bodies).
// The CFE converts them where the static type asks for another type; `null` too.
import 'dart:async';
import 'dart:typed_data';

dynamic d = 1;
dynamic n;
dynamic dl = <dynamic>[1];
dynamic dr = (1, 2);
dynamic ds = 'a';

extension X on String {
  String get tw => '$this$this';
  String op(String s) => '$this$s';
  String operator *(String s) => '$this*$s';
  set z(String v) {
    print('z$v');
  }

  static String sf = '';
  static set ss(String v) {
    print('ss$v');
  }
}

extension XL<T> on List<T> {
  List<T> operator *(T x) {
    print('$T $x');
    return this;
  }
}

extension type E(String v) {
  static String s = '';
}
extension type EL<T>(List<T> v) {
  T get f => v.first;
}

class A {
  String f;
  A(this.f);
  factory A.fac(String s) => A(s);
  factory A.red(String s) = A;
}

class B {
  String f;
  final Object? g;
  B(this.f, [this.g]);
  factory B.fac(String s) => B(s);
  factory B.red(String s) = B;
  B.n({required this.f}) : g = null;
  static String s = '';
  static set st(String v) {
    print('st$v');
  }

  String call(String s) => s;
  set p(String v) {
    print('p$v');
  }

  String operator [](int i) => 'i$i';
  void operator []=(String i, String v) {
    print('w$i$v');
  }

  bool operator ==(covariant num o) => true;
  int get hashCode => 1;
  dynamic operator +(int i) => i;
  dynamic operator -(int i) => this;
}

class G<T> {
  T? v;
  G();
  factory G.fac(T x) => G()..v = x;
  factory G.red(T x) = G<T>.w;
  G.w(this.v);
  static T st<T>(T x) => x;
  void m<U>(U u, T t) {
    print('$U $T $u $t');
  }

  T Function(T) get fn => (x) => x;
  late T lt;
  void setlt(dynamic x) {
    lt = x;
  }

  T Function() cl(dynamic x) => () => x;
  Iterable<T> it(dynamic x) sync* {
    yield x;
  }

  Iterable<T> its(dynamic x) sync* {
    yield* x;
  }

  Future<T> fu(dynamic x) async => x;
  List<T> li(dynamic x) => [x, ...x is List ? x : []];
  Map<T, T> mp(dynamic x) => {x: x};
  T cond(bool b, dynamic x, T y) => b ? x : y;
  T nn(dynamic x, T y) => x ?? y;
  T sw(dynamic x) => switch (x) { _ => x };
  T asg(dynamic x, T y) {
    T z;
    z = x;
    return z;
  }

  void named({required T t}) {
    print('$t');
  }
}

enum En {
  a('x');

  final String s;
  const En(this.s);
}

String gs = '';
set gset(String v) {
  print('g$v');
}

String get gset => '';
dynamic get dyng => 'q';
int gi = 0;
double gd = 0;
num gn = 1;
bool gb = true;
void t(String k, Object? Function() f) {
  try {
    print('$k ${f()}');
  } on TypeError {
    print('$k TE');
  } catch (e) {
    print('$k ${e.runtimeType} $e');
  }
}

Future<void> ta(String k, FutureOr<Object?> Function() f) async {
  try {
    print('$k ${await f()}');
  } on TypeError {
    print('$k TE');
  } catch (e) {
    print('$k ${e.runtimeType}');
  }
}

void main() async {
  final b = B('');
  final g = G<String>();
  B? nb = b;
  B? nn;
  t('Xd', () => X(d).tw);
  t('Xok', () => X(ds).tw);
  t('Xop', () => X(ds).op(d));
  t('X*', () => X('q') * ds);
  t('X*=', () {
    String s = 'q';
    s *= ds;
    return s;
  });
  t('X*=t', () {
    String s = 'q';
    s *= d;
    return s;
  });
  t('Xz', () {
    X('q').z = d;
  });
  t('Xsf', () {
    X.sf = d;
  });
  t('Xss', () {
    X.ss = d;
  });
  t('XL', () {
    var l = <String>['a'];
    l *= 'b';
    l *= ds;
    l * 'c';
    l *= d;
  });
  t('E', () => E(d));
  t('Es', () {
    E.s = d;
  });
  t('EL', () => EL<String>(<int>[] as dynamic));
  t('ELi', () {
    EL<String> e = dl;
    return e;
  });
  t('fac', () => B.fac(d));
  t('red', () => B.red(d));
  t('nam', () => B.n(f: d));
  t('bs', () {
    B.s = d;
  });
  t('bst', () {
    B.st = d;
  });
  t('call', () => b(d));
  t('ccall', () => b.call(d));
  t('ncall', () => nb?.call(d));
  t('p?', () {
    nb?.p = d;
  });
  t('p?n', () {
    nn?.p = d;
  });
  t('f?', () {
    nb?.f = d;
  });
  t('f??', () {
    nb?.f ??= d;
  });
  t('idx', () {
    b[d as dynamic] = 'a';
  });
  t('idxr', () => b[ds]);
  t('idxc', () {
    b[d] += ds;
  });
  t('idxc2', () {
    b[ds] += 'a';
  });
  t('b?[', () => nb?[ds]);
  t('b?[=', () {
    nb?[ds] = d;
  });
  t('eq', () => b == ds);
  t('eqn', () => b == d);
  t('b+', () {
    B x = b;
    x += 1;
    return 0;
  });
  t('b++', () {
    B x = b;
    x++;
  });
  t('++b', () {
    B x = b;
    ++x;
  });
  t('b--', () {
    B x = b;
    x--;
    return x == 1;
  });
  t('b--r', () {
    B x = b;
    B y = x--;
    return identical(x, y);
  });
  t('gs', () {
    gs = d;
  });
  t('gset', () {
    gset = d;
  });
  t('gset+', () {
    gset += d;
  });
  t('gset??', () {
    gs ??= d;
    return gs;
  });
  t('gi', () {
    gi = ds;
  });
  t('gd', () {
    gd = d;
  });
  t('gd+', () {
    gd += d;
    return gd;
  });
  t('gn', () {
    gn += d;
    return gn;
  });
  t('gn2', () {
    gn += ds;
    return gn;
  });
  t('gb', () {
    gb = d;
  });
  t('gb&', () => gb && d);
  t('gb|', () => !gb || d);
  t('gb!', () => !d);
  t('if', () {
    if (d) return 1;
    return 2;
  });
  t('ifn', () {
    if (n) return 1;
    return 2;
  });
  t('?:', () => d ? 1 : 2);
  t('wh', () {
    while (d) {}
  });
  t('do', () {
    do {} while (d);
  });
  t('for', () {
    for (; d;) {}
  });
  t('cif', () => [if (d) 1]);
  t('b&=', () {
    bool x = true;
    x &= d;
  });
  t('b&&', () {
    bool x = gb && (ds as dynamic);
    return x;
  });
  t('i+', () => 1 + (ds as num));
  t('i+d', () => 1 + ds);
  t('i<', () => 1 < ds);
  t('i&', () => 1 & ds);
  t('i<<', () => 1 << n);
  t('d/', () => 1.5 / ds);
  t('s*', () => 'a' * ds);
  t('s[]', () => 'a'[ds]);
  t('l[]', () => [1][ds]);
  t('m[]', () => {'a': 1}[d]);
  t('i++', () {
    dynamic x = 'a';
    x++;
  });
  t('dc', () {
    dynamic x = 1;
    int y = 0;
    y = x + 1;
    return y;
  });
  t('dc2', () {
    dynamic x = 1;
    String y = '';
    y = x + 1;
    return y;
  });
  t('Gf', () => G<String>.fac(d));
  t('Gr', () => G<String>.red(d));
  t('Gst', () => G.st<String>(d));
  t('Gm', () {
    g.m<int>(ds, 'a');
  });
  t('Gm2', () {
    g.m<int>(1, d);
  });
  t('Gm3', () {
    g.m(d, ds);
  });
  t('Gfn', () => g.fn(d));
  t('Gfn2', () => g.fn(ds));
  t('lt', () {
    g.setlt(d);
  });
  t('lt2', () {
    g.setlt(ds);
    return g.lt;
  });
  t('cl', () => g.cl(d)());
  t('it', () => g.it(d).toList());
  t('its', () => g.its(dl).toList());
  t('its2', () => g.its(d).toList());
  t('its3', () => g.its(<String>['z']).toList());
  t('li', () => g.li(d));
  t('li2', () => G<Object>().li(dl));
  t('mp', () => g.mp(d));
  t('cond', () => g.cond(true, d, ''));
  t('cond2', () => g.cond(false, d, 'y'));
  t('nn', () => g.nn(d, ''));
  t('nn2', () => g.nn(n, 'y'));
  t('sw', () => g.sw(d));
  t('asg', () => g.asg(d, ''));
  t('named', () {
    g.named(t: d);
  });
  t('lf', () {
    String f(String s) => s;
    return f(d);
  });
  t('lfg', () {
    T f<T>(T s) => s;
    return f<String>(d);
  });
  t('fe', () => ((String s) => s)(d));
  t('to', () {
    String Function(String) f = G.st;
    return f(d);
  });
  t('opt', () {
    String f([String s = '']) => s;
    return f(d);
  });
  t('nm', () {
    String f({String s = ''}) => s;
    return f(s: d);
  });
  t('p1', () {
    var (String a, int c) = dr;
    return a;
  });
  t('p2', () {
    var (a, c) = dr;
    return a;
  });
  t('p3', () {
    String a;
    int c;
    (a, c) = dr;
    return a;
  });
  t('p4', () {
    var [String a] = dl;
    return a;
  });
  t('p5', () {
    var [String a] = <dynamic>[1];
    return a;
  });
  t('p6', () {
    String a;
    [a] = <dynamic>[1];
    return a;
  });
  t('p7', () {
    var [a, c] = dl;
    return a;
  });
  t('p8', () {
    var {'a': String a} = <String, dynamic>{'a': 1};
    return a;
  });
  t('p9', () {
    var B(:String f) = d;
    return f;
  });
  t('p10', () {
    var (String a,) = (d,);
    return a;
  });
  t('p11', () {
    int c;
    String a;
    (c, a) = (d, d);
    return a;
  });
  t('p12', () {
    var (int a, int c) = dr;
    return a + c;
  });
  t('p13', () {
    for (var (String a, _) in [dr]) return a;
  });
  t('p14', () {
    for (var (int a, _) in [dr]) return a;
  });
  t('p15', () {
    for (final [String a] in <dynamic>[dl]) return a;
  });
  t('p16', () {
    var {'b': a} = <String, dynamic>{'a': 1};
    return a;
  });
  t('p17', () {
    var (String a, _) = (d as dynamic, 1);
    return a;
  });
  t('p18', () {
    final <String>[a] = dl;
    return a;
  });
  t('p19', () {
    var (x as String, _) = dr;
    return x;
  });
  t('p20', () {
    String? a;
    (a!, _) = (n, 1);
    return a;
  });
  t('p21', () {
    String a;
    (a, _) = (n, 1);
    return a;
  });
  t('p22', () {
    final List<String>(length: x) = dl;
    return x;
  });
  t('fi1', () {
    String s;
    for (s in <dynamic>[1]) {}
  });
  t('fi3', () {
    for (gs in <dynamic>[1]) {}
  });
  t('fi4', () {
    for (gset in <dynamic>[1]) {}
  });
  t('fi5', () {
    for (String s in dl) {}
  });
  t('fi6', () {
    for (final s in d) {}
  });
  t('fi8', () {
    for (var s in [1]) {
      String q = s as dynamic;
    }
  });
  t('ld', () {
    late final String a = d;
    return a;
  });
  t('ld2', () {
    late String a = d;
    a = 'x';
    return a;
  });
  t('ld3', () {
    late final String a = d;
    f() => a;
    return f();
  });
  t('simd', () {
    Float32x4 v = d;
    return v;
  });
  t('simd2', () {
    var v = Float32x4.zero();
    v = d;
    return v;
  });
  t('simd3', () {
    var v = Float32x4.zero();
    v += d;
    return v;
  });
  t('fl', () {
    final l = Float64List(1);
    l[0] = d;
    return l;
  });
  t('fl2', () {
    final l = Float64List(1);
    l[0] = 1.5 as dynamic;
    l[0] += d;
    return l;
  });
  t('fl3', () {
    final l = Int32List(1);
    l[ds] = 1;
    return l;
  });
  t('fl4', () {
    final l = <int>[1];
    l[0] = ds;
    return l;
  });
  t('fl5', () {
    final l = Float32x4List(1);
    l[0] = d;
    return l;
  });
  t('fl6', () {
    final l = Float32x4List(1);
    return l[ds];
  });
  t('csc', () {
    b..f = d;
  });
  t('csc2', () {
    b
      ..p = ds
      ..['q'] = d;
  });
  t('thr', () {
    throw n;
  });
  t('ast', () {
    assert(d);
  });
  t('int', () => 'a${d}');
  t('spr', () => <String>[...dl]);
  t('spr2', () => <String>[...?n]);
  t('spr3', () => <String, int>{...d});
  t('nest', () {
    gs = gs = d;
  });
  t('nest2', () {
    String s = (gs = ds);
    return s;
  });
  await ta('fu', () => g.fu(d));
  await ta('fu2', () => g.fu(ds));
  await ta('fu3', () => g.fu(Future.value(1)));
  await ta('fu4', () => g.fu(Future<String>.value('k')));
  await ta('aw', () async {
    String s = await (d as dynamic);
    return s;
  });
  await ta('aw2', () async {
    String s = await (Future.value(1) as dynamic);
    return s;
  });
  await ta('yl', () async {
    Stream<String> f() async* {
      yield d;
    }

    return f().toList();
  });
  await ta('yl2', () async {
    Stream<String> f() async* {
      yield* d;
    }

    return f().toList();
  });
  await ta('awf', () async {
    await for (String s in d) {}
  });
  await ta('awf2', () async {
    await for (String s in Stream<dynamic>.value(1)) {}
  });
  await ta('awp', () async {
    var (String s, _) = await (Future.value((1, 2)) as dynamic);
    return s;
  });
  await ta('awc', () async {
    gs = await (Future.value(1) as dynamic);
  });
  await ta('awo', () async => 'a' + await (Future.value(1) as dynamic));
  await ta('awi', () async => [1][await (Future.value('a') as dynamic)]);
}
