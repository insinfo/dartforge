// A mixin named through an alias takes the arguments of the alias, and a chain of mixins is
// inferred from the first class on.
mixin M<T> { Type get t => T; }
class A<T> {}
mixin MA<T> on A<T> { Type get t => T; }
typedef N0 = M<int>;
typedef N1<U> = M<List<U>>;
typedef N2<U extends num> = M<Map<U, U>>;
typedef N3 = M;
typedef N4<U> = M<U>;
typedef NA<U> = MA<U>;
typedef NB = MA<int>;
typedef NC = MA;
class C0 with N0 {}
class C1 with N1 {}
class C2 with N2 {}
class C3 with N3 {}
class C4 with N4 {}
class C5 with N1<int> {}
class C7 extends A<int> with NB {}
class D0 = Object with N0;
class D1 = Object with N1;
mixin X0<T> on A<T> {}
mixin X1<T> on X0<T> {}
mixin X2<T> on X1<T> {}
mixin X3<T> on X2<T> {}
mixin X4<T> on X3<T> {}
class E0 extends A<int> with X0 {}
class E1 extends E0 with X1 {}
class E2 extends E1 with X2 {}
class E3 extends E2 with X3 {}
class E4 extends E3 with X4 {}
mixin G<T> on A<T Function<X>(X)> { Type get t => T; }
class G1 extends A<int Function<Y>(Y)> with G {}
void main() {
  print([C0().t, C1().t, C2().t, C3().t, C4().t, C5().t]);
  print([C7().t, D0().t, D1().t]);
  print([E4() is X4<int>, G1().t]);
}
