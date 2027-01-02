// The operand of an operator, and the value that a pattern assigns to one variable, have
// the context of a function: a generic one is instantiated, and an object gives its `call`.
import 'dart:async';

T id<T>(T x) => x;
typedef F = int Function(int);
typedef Same = T Function<T>(T);

class K {
  int call(int x) => x;
}

class G {
  T call<T>(T x) => x;
}

class Base {
  Base operator +(F f) {
    print('base + ${f(1)}');
    return this;
  }

  int operator [](F f) => f(2);
  void operator []=(F f, int v) => print('base []= ${f(3)} $v');
  Base operator -(F? f) {
    print('base - ${f?.call(4)}');
    return this;
  }
}

class Sub extends Base {
  void run(Same s, K k, G g) {
    super + s;
    super + k;
    super + g;
    super - s;
    print([super[s], super[k], super[g]]);
    super[s] = 1;
    super[k] = 1;
    super[g] = 1;
    super[s] += 1;
    super[g]++;
  }
}

class S {}

extension X on S {
  S operator +(F f) {
    print('ext + ${f(5)}');
    return this;
  }

  S operator -(F? f) {
    print('ext - ${f?.call(6)}');
    return this;
  }

  int operator [](F f) => f(7);
  void operator []=(F f, int v) => print('ext []= ${f(8)} $v');
  bool operator <(F f) => f(9) == 9;
}

extension OnF on F {
  int twice() => this(this(10));
}

extension Gen<A> on List<A> {
  A operator /(A Function(A) f) => f(first);
}

extension type T1(int i) {
  T1 operator +(F f) => T1(f(i));
  int operator [](F f) => f(11);
  void operator []=(F f, int v) => print('type []= ${f(12)} $v');
  T1 operator -(F? f) => T1(f?.call(i) ?? 0);
}

class Any {
  Any operator +(Function f) {
    print('any ${f(20)} ${f is F}');
    return this;
  }

  Any operator -(FutureOr<F> f) {
    print('future ${f is F}');
    return this;
  }
}

extension on Any {
  Any operator *(Function? f) {
    print('any * ${f is F}');
    return this;
  }
}

void show(Object o) => print('${o is F} ${o is F ? o(28) : null}');

void t(String name, void Function() f) {
  try {
    f();
  } catch (e) {
    print('$name threw');
  }
}

void main() {
  final Same s = id;
  final k = K(), g = G();
  Object o = id;
  t('super', () => Sub().run(s, k, g));
  t('base', () {
    Base b = Sub();
    b += s;
    b += k;
    b += g;
    b -= s;
    b -= k;
    b - g;
    b[s] += 1;
    b[k]++;
    b[g] = 1;
  });
  t('ext', () {
    S b = S();
    b + s;
    b + k;
    b + g;
    b - s;
    b - k;
    b += s;
    b += k;
    b += g;
    b -= s;
    b[s] += 1;
    b[k]++;
    b[g] = 1;
    print([b < s, b < k, b < g]);
    X(b) + s;
    X(b) + g;
    X(b)[s] = 2;
  });
  t('generic', () {
    print([1] / s);
    print([2] / k);
    print([3] / g);
    print(['a'] / s);
  });
  t('type', () {
    T1 b = T1(13);
    b = b + s;
    b = b + k;
    b = b + g;
    b = b - s;
    b += s;
    b += k;
    b += g;
    b -= s;
    b[s] += 1;
    b[k]++;
    b[g] = 1;
    print([b.i, b[s], b[k], b[g]]);
  });
  t('any', () {
    Any a = Any();
    a + k;
    a += k;
    a - k;
    a -= k;
    a * k;
    a *= k;
  });
  t('pattern', () {
    F f, e;
    (f) = s;
    print(f(14));
    ((f)) = (id);
    print(f(15));
    (f) = k;
    print(f(16));
    (f) = g;
    print(f(17));
    (f) = true ? s : s;
    print(f(18));
    final F v = ((e) = s);
    print('${v(19)} ${identical(v, e)}');
    F? n;
    (n) = s;
    print(n(20));
    (n) = null;
    print(n);
    Function u;
    (u) = k;
    print('${u(21)} ${u is F}');
    Same w;
    (w) = id;
    print(w('w'));
    (f, e) = (s, k);
    print('${f(22)} ${e(23)}');
    (f!) = id;
    (f && e) = k;
    print('${f(26)} ${e(27)}');
    dynamic d = (int x) => x + 1;
    (f) = d;
    print(f(24));
  });
  t('promoted target', () {
    Object a = (int x) => x;
    if (a is F) {
      (a) = k;
      show(a);
    }
    if (a is F) {
      (a) = id;
      show(a);
    }
    if (a is F) {
      (a) = s;
      show(a);
    }
    FutureOr<F> b;
    (b) = k;
    show(b);
  });
  while (o is Same) {
    final Same p = o;
    t('promoted pattern', () {
      F f;
      (f) = p;
      print(f(25));
    });
    t('promoted', () {
      S() + p;
      var b = S();
      b += p;
      T1 v = T1(1);
      v += p;
      print(v.i);
    });
    break;
  }
}
