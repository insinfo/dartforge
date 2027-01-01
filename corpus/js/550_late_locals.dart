// A `late` local: a read of any type is checked, a call of it initializes it, and a second write to a `late final` one fails after its value is computed.
int n = 0;
T log<T>(String s, T v) {
  print(s);
  return v;
}

void t(String name, Object? Function() f) {
  try {
    print('$name: ${f()}');
  } catch (e) {
    print('$name: threw ${e.runtimeType}');
  }
}

int Function() mk() {
  print('init');
  return () => 7;
}

class C {
  late int? a;
  late final int? b;
  late final int c = log('c', 3);
  static late int? s;
  static late final int sf;
  late int Function() fn = mk();
  late final int d;
  void setD() {
    d = log('rhs d', ++n);
  }

  void setB() {
    b = log('rhs b', null);
  }

  static void setSf() {
    sf = log('rhs sf', ++n);
  }

  int call(int x) => x;
}

late int? topN;
late final int topF;
late int Function() topFn = mk();
late final int topInit = log('topInit', 5);
void main() {
  t('call init', () {
    late int Function() f = mk();
    return f();
  });
  t('call final init', () {
    late final int Function() f = mk();
    return f() + f();
  });
  t('call unset', () {
    late int Function() f;
    if (n > 100) f = mk();
    return f();
  });
  t('call nullable-ish', () {
    late Function f;
    f = mk();
    return f();
  });
  t('call?.', () {
    late int Function()? f = mk();
    return f?.call();
  });
  t('call arg', () {
    late int Function(int) f = log('fi', (int x) => x + 1);
    return f(log('arg', 1));
  });
  t('generic call', () {
    late T Function<T>(T) f = log('gi', <T>(T x) => x);
    return f<int>(4) + f(5);
  });
  t('callable obj', () {
    late C c = log('obj', C());
    return c(9);
  });
  t('captured', () {
    late int Function() f = mk();
    int g() => f();
    return g() + g();
  });
  t('nullable read', () {
    late int? x;
    if (n > 100) x = 1;
    int? r() => x;
    return r();
  });
  t('nullable read direct if', () {
    late int? x;
    if (n > 100) x = 1;
    return (() => x)();
  });
  t('nullable set null', () {
    late int? x;
    int? r() => x;
    x = null;
    return r();
  });
  t('dynamic', () {
    late dynamic x;
    if (n > 100) x = 1;
    dynamic r() => x;
    return r();
  });
  t('var', () {
    late var x;
    if (n > 100) x = 1;
    dynamic r() => x;
    return r();
  });
  t('Object?', () {
    late Object? x;
    if (n > 100) x = 1;
    Object? r() => x;
    return r();
  });
  t('generic T', () {
    Object? f<T>() {
      late T x;
      if (n > 100) x = null as T;
      T r() => x;
      return r();
    }

    return f<int?>();
  });
  t('generic T set', () {
    Object? f<T>(T v) {
      late T x;
      T r() => x;
      x = v;
      return r();
    }

    return f<int?>(null);
  });
  t('nullable init null', () {
    late int? x = log('in', null);
    int? r() => x;
    return '${r()} ${r()}';
  });
  t('nullable final init null', () {
    late final int? x = log('in', null);
    return '$x $x';
  });
  t('nullable +=', () {
    late int? x;
    if (n > 100) x = 1;
    void s() {
      x = x! + 1;
    }

    s();
    return x;
  });
  t('nullable ??=', () {
    late int? x;
    if (n > 100) x = 1;
    int? s() => x ??= 3;
    return s();
  });
  t('nullable ??= init', () {
    late int? x = log('in', null);
    return x ??= 3;
  });
  t('++ unset', () {
    late int x;
    if (n > 100) x = 1;
    int s() => x++;
    return s();
  });
  t('++ init', () {
    late int x = log('in', 3);
    return '${x++} $x ${++x} ${x += 2}';
  });
  t('write before read init', () {
    late int x = log('never', 3);
    x = 5;
    return x;
  });
  t('final twice', () {
    late final int x;
    void w() {
      x = log('rhs', ++n);
    }

    w();
    try {
      w();
    } catch (e) {
      print('caught ${e.runtimeType}');
    }
    return x > 0;
  });
  t('final nullable twice', () {
    late final int? x;
    void w() {
      x = log('rhs', null);
    }

    w();
    w();
    return x;
  });
  t('final rhs sets it', () {
    late final int x;
    void w() {
      x = 1;
    }

    x = (() {
      w();
      return 2;
    })();
    return x;
  });
  t('final rhs throws', () {
    late final int x;
    void w(bool b) {
      x = b ? throw 'e' : 4;
    }

    try {
      w(true);
    } catch (e) {
      print(e);
    }
    w(false);
    return x;
  });
  t('final assign value', () {
    late final int x;
    int w() => x = log('rhs', 6);
    return w();
  });
  t('final destruct', () {
    late final int x;
    late int? y;
    void w() {
      (x, y) = log('rec', (1, null));
    }

    w();
    print('$x $y');
    w();
    return 0;
  });
  t('final unset read', () {
    late final int? x;
    if (n > 100) x = 1;
    int? r() => x;
    return r();
  });
  t('init throws then ok', () {
    var k = 0;
    late final int x = k++ == 0 ? throw 'first' : 8;
    try {
      x;
    } catch (e) {
      print(e);
    }
    return x;
  });
  t('init recursive', () {
    var k = 0;
    late int Function() r;
    late int y = k++ == 0 ? r() + 1 : 5;
    r = () => y;
    return '$y $y $k';
  });
  t('final init self assigned', () {
    late final int y;
    int f() {
      y = 1;
      return 2;
    }

    late final int z = f();
    return '$z $y';
  });
  t('loop fresh', () {
    var s = '';
    for (var i = 0; i < 3; i++) {
      late int x = log('L$i', i);
      int? r() => x;
      if (i != 1) s += '${r()}';
    }
    return s;
  });
  t('loop unset', () {
    var s = '';
    for (var i = 0; i < 2; i++) {
      late int? x;
      int? r() => x;
      if (i == 0) x = 1;
      s += '${r()}';
    }
    return s;
  });
  t('loop final', () {
    var s = '';
    for (var i = 0; i < 2; i++) {
      late final int x;
      void w() {
        x = i;
      }

      w();
      s += '$x';
    }
    return s;
  });
  t('while unset', () {
    var i = 0;
    while (i < 2) {
      late Object? x;
      Object? r() => x;
      if (i == 0) x = 1;
      print(r());
      i++;
    }
    return 0;
  });
  t('switch', () {
    late int x = log('sw', 2);
    switch (x) {
      case 2:
        return 'two';
      default:
        return 'other';
    }
  });
  t('is/as', () {
    late Object? x;
    if (n > 100) x = 1;
    Object? r() => x is int;
    return r();
  });
  t('interp', () {
    late Object? x;
    if (n > 100) x = 1;
    String r() => '$x';
    return r();
  });
  t('index', () {
    late List<int> l = log('li', [1, 2]);
    l[0] = 5;
    l[1] += 3;
    return l;
  });
  t('cascade', () {
    late List<int> l = log('li', []);
    return l
      ..add(1)
      ..add(2);
  });
  t('cascade unset', () {
    late List<int> l;
    if (n > 100) l = [];
    List<int> r() => l..add(1);
    return r();
  });
  t('prop', () {
    late String l = log('st', 'abc');
    return l.length;
  });
  t('nullaware', () {
    late String? l = log('st', null);
    return l?.length;
  });
  t('tearoff', () {
    late String l = log('st', 'abc');
    final f = l.toString;
    return f();
  });
  t('spread', () {
    late List<int> l = log('li', [1]);
    return [...l, ...l];
  });
  t('for in', () {
    late List<int> l = log('li', [1, 2]);
    var s = 0;
    for (final x in l) s += x;
    return s;
  });
  t('for in var', () {
    late int v;
    for (v in [1, 2]) {}
    return v;
  });
  t('throw', () {
    late Object l = log('ex', 'boom');
    try {
      throw l;
    } catch (e) {
      return e;
    }
  });
  t('field a', () => C().a);
  t('field a set', () => (C()..a = null).a);
  t('field b', () => C().b);
  t('field b twice', () {
    final c = C();
    c.setB();
    c.setB();
    return 0;
  });
  t('field c', () {
    final c = C();
    return c.c + c.c;
  });
  t('field d twice', () {
    final c = C();
    c.setD();
    try {
      c.setD();
    } catch (e) {
      print('caught');
    }
    return c.d > 0;
  });
  t('field fn', () => C().fn());
  t('static s', () => C.s);
  t('static s2', () {
    C.s = null;
    return C.s;
  });
  t('static sf', () {
    C.setSf();
    try {
      C.setSf();
    } catch (e) {
      print('caught');
    }
    return C.sf > 0;
  });
  t('topN', () => topN);
  t('topN set', () {
    topN = null;
    return topN;
  });
  t('topFn', () => topFn() + topFn());
  t('topInit', () => topInit + topInit);
  t('topF', () {
    topF = log('rhs', 1);
    topF = log('rhs2', 2);
    return 0;
  });
  t('topF v', () => topF);
}
