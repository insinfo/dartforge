// A `super.x` with a written type whose superclass is a mixin application: the parameter belongs to
// the class behind the application, and its type is seen through the written type arguments.
class A<T> {
  final T x;
  A(this.x);
  A.named({required this.x});
  Type get type => T;
}

mixin M {}
mixin N on A<int> {}

class C = A<int> with M;
class G<K> = A<List<K>> with M;
class Twice = C with N;

class B extends C {
  B(int super.x);
  B.written(int super.x) : super();
  B.named({required int super.x}) : super.named();
}

class H extends G<String> {
  H(List<String> super.x);
}

class I<E extends Object> extends G<E> {
  I(List<E> super.x);
}

class J extends Twice {
  J(int super.x);
}

void main() {
  print(B(42).x);
  print(B.written(1).x);
  print(B.named(x: 3).x);
  print(B(4).type);
  print(H(['a']).x);
  print(H(['b']).type);
  print(I([1.5]).type);
  print(J(5).x);
}
