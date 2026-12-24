// `super(…)` in a subclass of a named mixin application (`class A = B with M;`)
// reaches the constructors that the application forwards, with the arguments.
class B {
  int v;
  B(this.v);
  B.n({required this.v});
}

mixin M {
  int q = 7;
}
class A = B with M;
class A2 = A with M;

class C extends A {
  C(super.v);
  C.x(int a) : super(a);
  C.y(int a) : super.n(v: a);
  C.z({required super.v}) : super.n();
}

class D extends A2 {
  D(super.v);
}

class G<T> {
  T v;
  G(this.v);
}

class GM<T> = G<List<T>> with M;

class GMS<T> extends GM<T> {
  GMS(List<T> x) : super(x);
}

void main() {
  print(GMS<String>(['a']).v);
  print(GMS<String>([]).runtimeType);
  print(C(1).v);
  print(C.x(2).v);
  print(C.y(3).v);
  print(C.z(v: 4).v);
  print(D(5).v);
  print(D(5).q);
}
