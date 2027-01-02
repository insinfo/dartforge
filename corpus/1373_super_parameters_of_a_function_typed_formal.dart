// `super.f` takes the whole type of a parameter written as a function.
class A {
  final Function? f;
  A(int this.f(int x));
  A.n({String this.f(int x)?});
  A.o([this.f(int x) = z]);
}

class B extends A {
  B(super.f);
  B.n({super.f}) : super.n();
  B.o([super.f]) : super.o();
}

class C {
  final Object? g;
  C(List<int> g<T>(T x)?) : g = g;
}

class D extends C {
  D(super.g);
  int h() => 1;
}

int z(int x) => x;
int id(int x) => x + 1;
void main() {
  print((B.new as Object) is B Function(int Function(int)));
  print(B(id).f!(1));
  print((B.o as Object) is B Function([dynamic Function(int)]));
  print((D.new as Object) is D Function(List<int> Function<T>(T)?));
  print(D(null).g);
}
