// The target of a redirecting factory: its type arguments are inferred when
// they are not written, an alias hands the written ones to the class, and a
// mixin application forwards the constructor.
mixin M {
  String get tag => 'M of $runtimeType';
}

class A<T> {
  A._();
  factory A(T x) = B;
  factory A.n(T x) = B.n;
  factory A.list(List<T> x) = S;
  factory A.nested(List<T> l) = E;
  factory A.optional([T? x]) = F;
  factory A.named({required T x}) = G;
  factory A.own() = A._;
}

class B<T> extends A<T> {
  final T t;
  B(this.t) : super._();
  B.n(this.t) : super._();
}

class S<U> extends A<U> {
  S(List<U> l) : super._();
}

class E<U, V extends Iterable<U>> extends A<U> {
  E(V v) : super._();
}

class F<U> extends A<U> {
  F([U? x]) : super._();
}

class G<U> extends A<U> {
  G({U? x}) : super._();
}

abstract class H {
  factory H(int x) = K;
  factory H.d(int x) = K<int>;
  factory H.alias(int x) = KN;
  factory H.swap(int x) = Swap<int, String>;
  factory H.swapRaw(int x) = Swap;
  factory H.same(int x) = Same<num>;
  factory H.sameNew(int x) = Same<num>.new;
  factory H.sameRaw(int x) = Same;
  factory H.list(int x) = L;
}

class K<T extends num> implements H {
  K(T x);
}

class W<X, Y> implements H {
  W(Object a);
}

class L<X extends List<Object>> implements H {
  L(Object a);
}

typedef KN = K<num>;
typedef Swap<X, Y> = W<Y, X>;
typedef Same<X extends num> = K<X>;

abstract class I {
  int get n;
  String get tag;
  factory I(int v) = Q;
  factory I.k(int v) = Q.k;
  factory I.d({int z}) = Q.named;
  factory I.alias(int v) = QA.k;
}

class P {
  final int n;
  P(this.n);
  P.k(int v) : n = v + 100;
  P.named({int z = 9}) : n = z;
}

class Q = P with M implements I;
typedef QA = Q;

abstract class Z<S> {
  factory Z(S i) = ZK;
  factory Z.l(List<S> i) = ZK.l;
  factory Z.alias(S i) = ZA;
  factory Z.aliasL(List<S> i) = ZA.l;
  factory Z.written(S i) = ZA<S>;
  factory Z.writtenL(List<S> i) = ZA<S>.l;
}

class J<T> {
  final T t;
  J(this.t);
  J.l(List<T> l) : t = l.first;
}

class ZK<T> = J<T> with M implements Z<T>;
typedef ZA<X> = ZK<X>;

abstract class N<S extends num> {
  factory N(S i) = NN;
  factory N.x(List<S> i) = NN.x;
}

class NN<X extends num> implements N<X> {
  NN(X a);
  factory NN.x(List<X> l) = NN.z;
  NN.z(List<X> a);
}

class C implements CI {
  final int v;
  const C(this.v);
  const C.k(int x) : v = x * 2;
}

typedef CA = C;

abstract class CI {
  const factory CI(int v) = CA;
  const factory CI.k(int v) = CA.k;
}

void types(List<Object> all) => print(all.map((e) => e.runtimeType).toList());

void main() {
  types([A<int>(1), A<num>.n(1), A<int>.list([]), A(2), A<int>.own()]);
  types([A<int>.nested([1]), A<int>.optional(), A<num>.named(x: 1)]);
  types([H(1), H.d(1), H.alias(1), H.swap(1), H.swapRaw(1)]);
  types([H.same(1), H.sameNew(1), H.sameRaw(1), H.list(1)]);
  for (final i in [I(1), I.k(2), I.d(), I.d(z: 4), I.alias(5)]) {
    print('${i.n} ${i.tag}');
  }
  types([Z<int>(1), Z<num>.l([1]), Z(2), Z<num>.alias(1)]);
  types([Z<num>.aliasL([1]), Z<num>.written(1), Z<num>.writtenL([1])]);
  types([N<int>(1), N(1.5), N<num>.x([1])]);
  const c = CI(3);
  const k = CI.k(4);
  print('${(c as C).v} ${(k as C).v} ${identical(c, const C(3))}');
  final f = I.k;
  print('${f(3).n} ${f.runtimeType}');
  final A<num> Function(num) g = A.new;
  print(g(1).runtimeType);
}
