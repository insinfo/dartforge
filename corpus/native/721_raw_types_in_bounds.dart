// A raw class or alias in the bound of a type parameter takes the bounds of its
// own parameters, wherever it is declared: before or after, alias of an alias,
// inside another raw type (FE69).
class A1<X extends B1> {}

class A2<X extends L1> {}

class A3<X extends List<B1>> {}

class A4<X extends List<L1>> {}

class A5<X extends F1> {}

class A6<X extends B1, Y extends X> {}

class A7<X extends L2> {}

class A8<X extends L3> {}

class A9<X extends B2> {}

typedef T1<X extends B1> = List<X>;
typedef T2<X extends L1> = List<X>;
typedef L0<T extends num> = List<T>;

class A10<X extends L0> {}

class B1<T extends num> {}

class B2<T extends B1> {}

class B3<T extends num, U extends List<T>> {}

typedef L1<T extends num> = List<T>;
typedef L2<T extends L1> = List<T>;
typedef L3<T extends B1> = Map<T, B1>;
typedef F1<T extends num> = void Function(T);
extension type E1<T extends num>(T x) {}

class A12<X extends E1> {}

mixin M<X extends B1> {}

class A13 extends B3 {}

class A14 extends Base<B1> {}

class Base<Q> {
  Type get q => Q;
}

class A15 with M {}

B1? field;
L1? alias;
B1 f() => B1();
L1 g() => [];
void h<X extends B1, Y extends L1>() => print([X, Y]);

class D<X extends C> {}

typedef C<T extends K> = List<T>;

class K<X extends N> {}

typedef N<T extends num> = Map<T, E>;

class E<X extends num> {}

typedef F<T extends A> = void Function(T);

class A<X extends num> {}

class G<X extends List<F>, Y extends I> {}

class I<X extends F> {}

extension type Et<T extends L1>(List<T> v) {}

class H<X extends Et> {}

mixin M1<X extends H> {}

enum En<X extends M1> { a<Never>() }

class O<X extends P> {}

typedef P<T extends num> = Q<T>;
typedef Q<T extends num> = Map<T, R>;
typedef R<T extends Object> = List<T>;

class S<X extends List<Q>, Y extends Map<X, P>> {}

class Of<T> {
  @override
  String toString() => '$T';
}

void main() {
  print([A1, A2, A3, A4, A5]);
  print([A6, A7, A8, A9, A10, A12]);
  print([T1, T2, L2, L3, B2, B3]);
  print([A13() is B3<num, List<num>>, A14().q, A15() is M<B1<num>>]);
  print([f.runtimeType, g.runtimeType, (<X extends L1>() => X).runtimeType]);
  h();
  dynamic d = h;
  d();
  print([A1().runtimeType, A2().runtimeType]);
  print([Of<D>(), Of<C>(), Of<K>(), Of<N>()]);
  print([Of<G>(), Of<I>(), Of<Et>(), Of<H>(), Of<M1>(), Of<En>()]);
  print([Of<O>(), Of<P>(), Of<Q>(), Of<S>()]);
  final Object a = A2();
  print([a is A2<List<num>>, a is A2<List<int>>, A2<List<num>>() is A2]);
  try {
    print(<Object>[A2<List<num>>()] as List<A2>);
  } on TypeError {
    print('another list');
  }
}
