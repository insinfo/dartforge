// The type arguments that a redirecting factory infers through the constructor
// that a mixin application forwards: a parameter counts when no `this.x` or
// `super.x` without a written type comes before it or is it. Dart 3.14.5 counts
// all of them, whatever the language version.
mixin M {}

class J<T> {
  final T t;
  J(this.t);
  J.typed(T x) : t = x;
  J.both(T this.t);
  J.list(List<T> l) : t = l.first;
  J.mix(this.t, {List<T>? l});
  J.first(List<T> l, this.t);
  J.untyped(x, List<T> l) : t = l.first;
  J.names({List<T>? z, required this.t, List<T>? a});
  J.after({required this.t, List<T>? a});
}

class K<T> = J<T> with M implements Z;

class S<T> extends J<T> implements Z {
  S(super.t);
  S.f(T super.t) : super.both();
  S.s(super.x) : super.typed();
}

class D<T> implements Z {
  final T t;
  D(this.t);
}

class KS<T> = S<T> with M;

abstract class Z {
  factory Z(int i) = K;
  factory Z.typed(int i) = K.typed;
  factory Z.both(int i) = K.both;
  factory Z.list(List<int> i) = K.list;
  factory Z.mix(int i, {List<int>? l}) = K.mix;
  factory Z.first(List<int> l, int i) = K.first;
  factory Z.untyped(int i, List<int> l) = K.untyped;
  factory Z.names({List<int>? z, required int t}) = K.names;
  factory Z.after({required int t, List<int>? a}) = K.after;
  factory Z.s(int i) = S;
  factory Z.sf(int i) = S.f;
  factory Z.ss(int i) = S.s;
  factory Z.d(int i) = D;
  factory Z.ks(int i) = KS;
  factory Z.kss(int i) = KS.s;
  factory Z.ksf(int i) = KS.f;
}

void show(List<Z> all) => print(all.map((e) => e.runtimeType).toList());

void main() {
  show([
    Z(1),
    Z.typed(1),
    Z.both(1),
    Z.list([1]),
    Z.mix(1)
  ]);
  show([
    Z.first([1], 1),
    Z.untyped(1, [1]),
    Z.names(t: 1),
    Z.after(t: 1)
  ]);
  show([Z.s(1), Z.sf(1), Z.ss(1), Z.d(1), Z.ks(1), Z.kss(1), Z.ksf(1)]);
}
