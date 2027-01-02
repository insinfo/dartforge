// Super parameters with a written type, through named mixin applications of
// a generic class: the associated constructor's parameter is `T` of `A0`,
// seen with the arguments of the application.

class A0<T> {
  final T x;
  A0(this.x);
}

mixin M {}

class A1 = A0<int> with M;
class A2 = A1 with M;
class A3 = A2 with M;
class A4 = A3 with M;
class A5 = A4 with M;
class A6 = A5 with M;
class A7 = A6 with M;
class A8 = A7 with M;
class A9 = A8 with M;
class A10 = A9 with M;
class A11 = A10 with M;
class A12 = A11 with M;
class A13 = A12 with M;
class A14 = A13 with M;
class A15 = A14 with M;
class A16 = A15 with M;
class A17 = A16 with M;

class B1<U> = A0<U> with M;
class B2<V> = B1<List<V>> with M;

class C extends A1 {
  C(int super.x);
}

class D extends A17 {
  D(int super.x);
}

class E extends B2<String> {
  E(List<String> super.x);
}

class F<W> extends B2<W> {
  F(List<W> super.x);
}

void main() {
  print(C(4).x);
  print(D(5).x);
  print(E(['e']).x);
  print(F<int>([6]).x);
}
