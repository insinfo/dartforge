// Implicit casts of `dynamic` values (arguments, operands, initializers, records).
// The CFE converts them where the static type asks for another type; `null` too.
dynamic d = 1;
dynamic n;

class A {
  String f;
  A(this.f);
  A.named({required this.f});
  A.opt([this.f = 'x']);
  String operator [](String k) => 'r$k';
  void operator []=(String k, String v) {
    print('w$k$v');
  }

  String operator +(String s) => 'p$s';
  bool operator <(String s) => true;
  String operator -() => 'neg';
  bool operator ==(Object o) => true;
  int get hashCode => 1;
  static String sf = '';
  static set ss(String v) {
    print('ss$v');
  }

  String m(String s) => 'm$s';
}

class B1 extends A {
  B1() : super(d);
}

class B2 extends A {
  B2() : super(n);
}

class B3 extends A {
  B3() : super.named(f: d);
}

class B4 extends A {
  B4() : super.named(f: n);
}

class R {
  final String s;
  R(this.s);
  R.a() : this(d);
  R.b() : this(n);
}

extension X on int {
  String operator [](String k) => 'x$k';
  void operator []=(String k, String v) {
    print('xw$k$v');
  }

  String operator *(String s) => 's$s';
  String em(String s) => 'em$s';
}

extension type T(int i) {
  String operator [](String k) => 't$k';
  String operator +(String s) => 'tp$s';
  String em(String s) => 'tm$s';
  T.c(String s) : i = 0;
}
String top(String s) => 'top$s';
set tset(String v) {
  print('ts$v');
}

late String lg = d;
late String lgn = n;
final String fg = d;
String vg = n;

class F {
  late String a = d;
  late final String b = n;
  String c = d;
  static late String e = n;
  static String g = d;
}

enum E {
  x;

  String m(String s) => 'e$s';
}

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
  final a = A('f');
  List<int> li = [1, 2];
  Map<String, int> m = {};
  String loc = '';
  t('super', () => B1().f);
  t('supern', () => B2().f);
  t('supernamed', () => B3().f);
  t('supernamedn', () => B4().f);
  t('redir', () => R.a().s);
  t('redirn', () => R.b().s);
  t('late', () {
    late String s = d;
    return s;
  });
  t('laten', () {
    late final String s = n;
    return s;
  });
  t('late2', () {
    late String s;
    s = d;
    return s;
  });
  t('late2n', () {
    late String s;
    s = n;
    return s;
  });
  t('idx', () => a[d]);
  t('idxn', () => a[n]);
  t('idxw', () {
    a[d] = 'v';
  });
  t('idxwn', () {
    a[n] = 'v';
  });
  t('idxv', () {
    a['k'] = d;
  });
  t('idxvn', () {
    a['k'] = n;
  });
  t('idxc', () {
    a[d] += 'v';
  });
  t('idxcn', () {
    a[n] += 'v';
  });
  t('idxcv', () {
    a['k'] += d;
  });
  t('idxnn', () {
    a[n] ??= 'v';
  });
  t('op', () => a + d);
  t('opn', () => a + n);
  t('lt', () => a < d);
  t('ltn', () => a < n);
  t('eqn', () => a == n);
  t('opc', () {
    dynamic z = 1;
    String s = 'a';
    s += d;
    return s;
  });
  t('opcn', () {
    String s = 'a';
    s += n;
    return s;
  });
  t('str+', () => 'a' + d);
  t('str+n', () => 'a' + n);
  t('int+n', () => 1 + (n as dynamic));
  t('int+s', () => 1 + ('a' as dynamic));
  t('dbl', () => 1.5 * n);
  t('list', () => li[n]);
  t('lists', () => li['a' as dynamic]);
  t('listw', () {
    li[n] = 1;
  });
  t('listv', () {
    li[0] = n;
  });
  t('listvs', () {
    li[0] = 'a' as dynamic;
    return li;
  });
  t('map', () => m[d]);
  t('mapw', () {
    m[d] = 1;
  });
  t('mapv', () {
    m['a'] = n;
  });
  t('mapwn', () {
    m[n] = 1;
  });
  t('xidx', () => 5[d]);
  t('xidxn', () => 5[n]);
  t('xidxw', () {
    5[d] = 'a';
  });
  t('xidxv', () {
    5['a'] = n;
  });
  t('xop', () => X(5) * d);
  t('xopn', () => X(5) * n);
  t('xm', () => 5.em(d));
  t('xmn', () => 5.em(n));
  t('tidx', () => T(1)[d]);
  t('tidxn', () => T(1)[n]);
  t('top', () => T(1) + d);
  t('topn', () => T(1) + n);
  t('tm', () => T(1).em(d));
  t('tmn', () => T(1).em(n));
  t('tc', () => T.c(d));
  t('tcn', () => T.c(n));
  t('tnew', () => T('a' as dynamic));
  t('tnewn', () => T(n));
  t('fn', () => top(d));
  t('fnn', () => top(n));
  t('m', () => a.m(d));
  t('mn', () => a.m(n));
  t('em', () => E.x.m(d));
  t('emn', () => E.x.m(n));
  t('clo', () {
    String c(String s) => s;
    return c(d);
  });
  t('clon', () {
    String c(String s) => s;
    return c(n);
  });
  t('fv', () {
    String Function(String) c = top;
    return c(d);
  });
  t('fvn', () {
    String Function(String) c = top;
    return c(n);
  });
  t('set', () {
    tset = d;
  });
  t('setn', () {
    tset = n;
  });
  t('sf', () {
    A.sf = d;
  });
  t('sfn', () {
    A.sf = n;
    return A.sf;
  });
  t('ss', () {
    A.ss = d;
  });
  t('ssn', () {
    A.ss = n;
  });
  t('f', () {
    a.f = d;
  });
  t('fn2', () {
    a.f = n;
  });
  t('loc', () {
    loc = d;
  });
  t('locn', () {
    loc = n;
    return loc;
  });
  t('lg', () => lg);
  t('lgn', () => lgn);
  t('fg', () => fg);
  t('vg', () => vg);
  t('Fe', () => F.e);
  t('Fg', () => F.g);
  t('F', () => F());
  t('cond', () => d ? 1 : 2);
  t('condn', () => n ? 1 : 2);
  t('not', () => !n);
  t('and', () => true && n);
  t('or', () => false || d);
  t('if', () {
    if (n) {}
  });
  t('while', () {
    while (n) {}
  });
  t('assert', () {
    assert(n);
  });
  t('spread', () => [...d]);
  t('spreadn', () => [...n]);
  t('spreadnn', () => [...?n]);
  t('forin', () {
    for (final x in d) {}
  });
  t('forinn', () {
    for (final x in n) {}
  });
  t('forint', () {
    for (String x in <dynamic>[1]) {}
  });
  t('forintn', () {
    for (String x in <dynamic>[n]) {}
  });
  t('lit', () => <String>[d]);
  t('litn', () => <String>[n]);
  t('mlit', () => <String, int>{d: 1});
  t('mlitn', () => <String, int>{'a': n});
  t('slitn', () => <int>{n});
  t('rec', () {
    (String, int) r = (d, 1);
    return r;
  });
  t('recn', () {
    (String, int) r = ('', n);
    return r;
  });
  t('ternary', () {
    String s = true ? d : '';
    return s;
  });
  t('ifnull', () {
    String s = n ?? d;
    return s;
  });
  t('switchx', () {
    String s = switch (1) { _ => n };
    return s;
  });
  t('casc', () {
    String s = d..toString();
    return s;
  });
  t('throw', () => throw n);
  t('inter', () => '$n');
  t('yield', () {
    Iterable<String> g() sync* {
      yield d;
    }

    return g().toList();
  });
  t('yieldn', () {
    Iterable<String> g() sync* {
      yield n;
    }

    return g().toList();
  });
  t('yields', () {
    Iterable<String> g() sync* {
      yield* d;
    }

    return g().toList();
  });
  t('neg', () => -(n as dynamic));
  t('inc', () {
    int i = 0;
    i = n;
    return i;
  });
  t('apply', () => Function.apply(top, [d]));
}
