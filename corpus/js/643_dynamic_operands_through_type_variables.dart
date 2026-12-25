// The operand of an operator, or the receiver of a call, whose static type is a
// type variable with a `dynamic` bound, an intersection or an extension type over
// `dynamic`: nothing compared the type of the argument, so the operator does.
class V {
  final int n;
  V(this.n);
  V operator +(V o) => V(n + o.n);
  bool operator <(V o) => n < o.n;
  V operator [](V o) => V(n * o.n);
  V add(V o) => V(n + o.n);
}

class W<T> {
  final List<T> all;
  W(this.all);
  W<T> operator +(T x) => W([...all, x]);
  bool operator <(W<T> x) => all.length < x.all.length;
}

extension type D(dynamic d) {
  Object? plus(Object? x) => d + x;
}

void t(String name, Object? Function() f) {
  try {
    final r = f();
    print('$name: ${r is V ? 'V(${r.n})' : r is W ? '${r.all}' : r}');
  } on TypeError catch (_) {
    print('$name: TypeError');
  } on NoSuchMethodError {
    print('$name: NoSuchMethodError');
  } on RangeError {
    print('$name: RangeError');
  } on ArgumentError {
    print('$name: ArgumentError');
  }
}

Object? plus<T extends dynamic>(T a, dynamic b) => (a as dynamic) + b;
Object? bounded<T extends dynamic>(T a, Object? b) => a + b;
Object? less<X extends dynamic, T extends X>(T a, Object? b) => a < b;
Object? called<T extends dynamic>(T a, Object? b) => a.add(b);
Object? indexed<T extends dynamic>(T a, Object? b) => a[b];
Object? promoted<T>(T a, Object? b) => a is V ? a + (b as dynamic) : a is int ? a + (b as dynamic) : null;
Object? number<T extends num>(T a, dynamic b) => a + b;
Object? matched<T extends dynamic>(T a) => switch (a) { < 2 => 'less', _ => 'other' };

void main() {
  for (final (name, a, b) in <(String, dynamic, dynamic)>[
    ('int text', 1, 'x'),
    ('int int', 1, 2),
    ('int double', 1, 2.5),
    ('int null', 1, null),
    ('double text', 1.5, 'x'),
    ('text int', 'a', 1),
    ('text text', 'a', 'b'),
    ('V int', V(1), 1),
    ('V V', V(1), V(2)),
    ('BigInt int', BigInt.one, 1),
    ('null int', null, 1),
  ]) {
    t('plus $name', () => plus(a, b));
    t('bounded $name', () => bounded(a, b));
    t('less $name', () => less(a, b));
    t('called $name', () => called(a, b));
    t('indexed $name', () => indexed(a, b));
    t('promoted $name', () => promoted<Object?>(a, b));
    t('extension type $name', () => D(a).plus(b));
    t('matched $name', () => matched(a));
    t('compound $name', () {
      dynamic x = a;
      x += b;
      return x;
    });
  }
  t('num text', () => number<num>(1, 'x'));
  t('int num', () => number<int>(1, 2));
  // A covariant parameter is checked although both types are known.
  final W<num> w = W<int>([1]);
  t('covariant', () => w + 2);
  t('covariant fails', () => w + 2.5);
  t('covariant less', () => w < W<int>([1, 2]));
  t('covariant less fails', () => w < W<num>([1, 2]));
  const dynamic c = 1;
  t('constant', () => c + 'x');
  t('constant shift', () => c << -1 is int);
}
