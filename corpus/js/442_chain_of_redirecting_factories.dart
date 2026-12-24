// Chains of redirecting factories: the type arguments of each target, inferred,
// written or through an alias, also in constants and tear-offs.
class A<T> {
  A._();
  factory A(T x) = B;
  factory A.n(List<T> x) = B.n;
  factory A.w(T x) = B<T>;
  const factory A.c() = K;
  const factory A.cc() = K<T>;
}

class B<U> implements A<U> {
  factory B(U x) = D;
  factory B.n(List<U> x) = D<U, String>.n;
}

class D<V, W> implements B<V> {
  D(V x);
  D.n(List<V> x);
}

class K<X> implements A<X> {
  const K();
}

typedef BA<Q> = B<Q>;

abstract class Z<T> {
  factory Z(T x) = ZB;
  factory Z.n(List<T> x) = ZB.n;
}

class ZB<T> implements Z<T> {
  factory ZB(T x) = BA2;
  factory ZB.n(List<T> x) = BA2.n;
}

class ZZ<T> implements ZB<T> {
  ZZ(T x);
  ZZ.n(List<T> l);
}

typedef BA2<Q> = ZZ<Q>;
void main() {
  print([
    A<int>(1),
    A<num>.n([1]),
    A<int>.w(1)
  ].map((e) => e.runtimeType).toList());
  print([const A<int>.c(), const A<int>.cc(), A<int>.c()]
      .map((e) => e.runtimeType)
      .toList());
  print([
    Z<int>(1),
    Z<num>.n([1])
  ].map((e) => e.runtimeType).toList());
  print(identical(const A<int>.c(), const A<int>.cc()));
  final A<int> Function(int) f = A.new;
  final g = A<num>.n;
  print('${f(1).runtimeType} ${g([1]).runtimeType}');
}
