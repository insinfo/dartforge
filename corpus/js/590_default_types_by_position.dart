// The default types of the parameters (raw names, dynamic calls): `Never` in a contravariant
// position, and only the parameters of a cycle replaced by `dynamic` in its bounds.
typedef G<X extends List<X>> = void Function(X);
typedef H<X extends List<X>> = X Function(X);
typedef I<X extends List<X>> = List<X>;
typedef J<X extends List<Y>, Y extends List<X>> = void Function(X, Y);
typedef K<X extends List<X>> = void Function(void Function(X));
typedef M<X extends void Function(X)> = void Function(X);
typedef P<X extends List<X>, Y> = void Function(Y);
class RC<X extends List<X>> {}
class RD<X extends void Function(X)> {}
class RE<X extends List<Y>, Y extends List<X>> {}
typedef Inv<X> = X Function(X);
typedef Con<X> = void Function(X);
typedef S<A, B extends List<A>, C extends List<B>> = C Function(B);
typedef U<C, B extends List<C>, A extends List<B>> = A Function(B, C);
typedef V<A extends Con<B>, B extends num> = A Function(B);
class RG<A extends List<B>, B extends List<B>> {}
class RH<A extends List<B>, B extends List<C>, C extends List<B>> {}
Type t<T>() => T;
class D<X extends void Function(X)?> {
  Type m<Y extends void Function(Y)>() => Y;
  Type n<Y extends void Function(X)>() => Y;
  static Type s<Y extends void Function(Y)>() => Y;
}
class D2 extends D<Null> {}
Type f<Y extends void Function(Y)>() => Y;
Type g<Y extends void Function(Z), Z extends num>() => Y;
Type i<Y extends List<Z>, Z extends num>(List<void Function(Y)> x) => Y;
Type h<Y extends List<Z>, Z extends List<Z>>() => Y;
void show(Object? Function() f) {
  try {
    print(f());
  } on TypeError {
    print('TypeError');
  }
}

void main() {
  print(t<G>());
  print(t<H>());
  print(t<I>());
  print(t<J>());
  print(t<K>());
  print(t<M>());
  print(t<P>());
  print(t<RC>());
  print(t<RD>());
  print(t<RE>());
  print([G, H, I, J, K, M, P, RC, RD, RE]);
  print([S, U, V]);
  print([t<S>(), t<U>(), t<V>()]);
  print([RG, RH, t<RG>(), t<RH>()]);
  dynamic a = f;
  show(() => a());
  a = g;
  show(() => a());
  a = i;
  show(() => a(<Never>[]));
  a = h;
  show(() => a());
  a = D<Null>();
  show(() => a.m());
  show(() => a.n());
  a = D2();
  show(() => a.m());
  show(() => a.n());
  a = D.s;
  show(() => a());
  Type loc<Y extends void Function(Y)>() => Y;
  a = loc;
  show(() => a());
  a = <Y extends void Function(Y)>() => Y;
  show(() => a());
  Type inner<Q>() {
    Type k<Y extends Map<Q, Y>>() => Y;
    dynamic b = k;
    return b();
  }
  show(() => inner<int>());
  a = D<Null>().m;
  show(() => a());
  a = D.new;
  show(() => a().runtimeType);
}
