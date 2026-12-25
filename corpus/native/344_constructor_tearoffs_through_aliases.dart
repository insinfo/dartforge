// A constructor torn off through a type alias. With written type arguments
// it is the tear-off of the class; without them, it is the tear-off of the class
// when the alias only renames it, and a function of the alias when it does not
// (other bounds, order, number of parameters).
class G<T> {
  final T? v;
  G([this.v]);
  G.n(this.v);
  factory G.f(T x) => G(x);
  factory G.r(T x) = G.n;
  @override
  String toString() => 'G<$T>($v)';
}

class A {
  final int i;
  A([this.i = 1]);
  A.n(this.i);
  @override
  String toString() => 'A($i)';
}

class P<K, V> {
  P();
  @override
  String toString() => 'P<$K, $V>';
}

class N<T extends num> {
  N();
  @override
  String toString() => 'N<$T>';
}

mixin M {}
class MA<T> = G<T> with M;
extension type X<T>(T v) {
  X.n(this.v);
}
typedef B1<T extends num> = G<T>;
typedef B2<T extends num> = G<T>;
typedef L1<T> = G<List<T>>;
typedef U1<T> = A;
typedef U2<T extends num> = A;
typedef V1<T, S> = G<T>;
typedef Sw<X, Y> = P<Y, X>;
typedef Ni<T extends int> = N<T>;
typedef Fi<T> = P<int, T>;
typedef MB<T extends num> = MA<T>;
typedef XB<T extends num> = X<T>;
typedef XU<T, S> = X<T>;
typedef Al = G<int>;
typedef Au = A;
bool same(Object? a, Object? b) => a == b;
void t(String n, Object? Function() f) {
  try {
    print('$n: ${f()}');
  } on NoSuchMethodError {
    print('$n: no such call');
  } catch (e) {
    print('$n: $e');
  }
}

G<T> Function() g<T>() => G.new;
G<T> Function() ge<T>() => G<T>.new;
G<T> Function() b1<T extends num>() => B1.new;
G<T> Function() b1e<T extends num>() => B1<T>.new;
G<T> Function() b2<T extends num>() => B2.new;
G<List<T>> Function() l1<T>() => L1.new;
G<List<T>> Function() l1e<T>() => L1<T>.new;
G<T> Function() v1<T>() => V1.new;
A Function() u1<T>() => U1<T>.new;
void variables() {
  print([same(g<int>(), G<int>.new), same(ge<int>(), G<int>.new), same(g<int>(), ge<int>())]);
  print([
    same(b1<int>(), G<int>.new),
    same(b1e<int>(), G<int>.new),
    same(b1<int>(), b1e<int>()),
    same(b1<int>(), b2<int>()),
    same(b1<int>(), b1<int>()),
    same(b1<int>(), B1<int>.new)
  ]);
  print([
    same(l1<int>(), G<List<int>>.new),
    same(l1e<int>(), G<List<int>>.new),
    same(l1<int>(), l1e<int>()),
    same(l1<int>(), l1<int>()),
    same(v1<int>(), G<int>.new),
    same(v1<int>(), v1<int>())
  ]);
  print([same(u1<int>(), A.new), same(u1<int>(), u1<String>()), same(U1<int>.new, U1<String>.new)]);
  G<int> Function() c = B1.new;
  G<List<int>> Function() cl = L1.new, cl2 = G.new;
  print([same(c, b1<int>()), same(b1<int>(), c), same(cl, l1<int>()), same(cl, cl2)]);
}

void main() {
  variables();
  // The type and the call of each alias, without type arguments.
  for (final (n, dynamic f) in [
    ('B1', B1.new),
    ('B1.n', B1.n),
    ('B1.f', B1.f),
    ('B1.r', B1.r),
    ('L1', L1.new),
    ('U1', U1.new),
    ('U1.n', U1.n),
    ('U2', U2.new),
    ('V1', V1.new),
    ('Sw', Sw.new),
    ('Ni', Ni.new),
    ('Fi', Fi.new),
    ('MB', MB.new),
    ('MB.n', MB.n),
    ('XB', XB.new),
    ('XB.n', XB.n),
    ('XU', XU.new),
    ('Al', Al.new),
    ('Au', Au.new)
  ]) {
    t('$n type', () => f.runtimeType);
    t('$n ()', () => f());
    t('$n (1)', () => f(1));
    t('$n <int>', () => f<int>());
    t('$n <int, String>', () => f<int, String>());
    t('$n <String>(null)', () => f<String>(null));
    t('$n text', () => '$f'.replaceAll(RegExp('@[0-9]+'), ''));
  }
  G<int> Function() b1 = B1.new, b1b = B1.new, b2 = B2.new, g = G.new;
  G<num> Function() b1n = B1.new;
  t(
      'inst',
      () => [
            same(b1, b1b),
            same(b1, b2),
            same(b1, g),
            same(g, G<int>.new),
            same(b1, B1<int>.new),
            same(b1, b1n),
            same(B1<int>.new, G<int>.new),
            same(B1<int>.new, B2<int>.new)
          ]);
  A Function() u1 = U1.new, u1b = U1.new, u2 = U2.new;
  t(
      'inst A',
      () => [
            same(u1, u1b),
            same(u1, u2),
            same(U1<int>.new, U2<int>.new),
            same(U1<int>.new, A.new),
            same(U1<int>.n, A.n)
          ]);
  G<int> Function() v1 = V1.new;
  t(
      'inst V',
      () => [
            same(v1, G<int>.new),
            same(V1<int, String>.new, G<int>.new),
            same(V1<int, String>.new, V1<int, int>.new)
          ]);
  t(
      'type of inst',
      () => [
            b1.runtimeType,
            u1.runtimeType,
            B1<int>.new.runtimeType,
            U1<int>.new.runtimeType,
            U1<int>.n.runtimeType
          ]);
  t('calls',
      () => [b1(), u1(), v1(), B1<int>.new(3), U1<int>.new(4), U1<int>.n(5), U1<String>.new()]);
  t(
      'hash',
      () => [
            b1.hashCode == b1b.hashCode,
            {b1, b1b, b2}.length,
            {B1.new, B1.new, B2.new, G.new}.length
          ]);
  t(
      'X',
      () => [
            same(XB.new, X.new),
            same(XB.new, XB.new),
            same(XB<int>.new, X<int>.new),
            same(XU<int, int>.new, X<int>.new)
          ]);
  t(
      'id',
      () => [
            same(U1.new, U1.new),
            same(U1.new, U1.n),
            same(Au.new, A.new),
            same(Al.new, G<int>.new)
          ]);
  dynamic d = U1<int>.new;
  t('U1<int> (1, 2)', () => d(1, 2));
  d = u1;
  t('u1 (1, 2)', () => d(1, 2));
}
