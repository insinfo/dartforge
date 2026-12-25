// Two generic function types that only differ in the names of their parameters are one
// type: for the least upper bound, the inference, `==` and the constants.
import 'dart:async';
class A<T> {}
class B extends A<void Function<X>()> {}
class C extends A<void Function<Y>()> {}
class I extends A<int> {}
class S extends A<String> {}
class D extends A<T Function<T>(T)> {}
class E extends A<S Function<S>(S)> {}
extension type X(int x) {}
typedef TA = void Function<X>();
typedef TB = void Function<Y>();
const equalAliases = TA == TB;
class K {
  const K() : assert(equalAliases);
}
void f<T extends dynamic>() {}
void g<T extends Object?>() {}
void h<T>() {}
void n<T extends int>() {}
const erased = n is void Function<T extends X>();
const chosen = n is void Function<T extends X>() ? 1 : 1 ~/ 0;
void show<T>(T a, T b) => print(T);
void joined(Object x) {
  if (x is void Function<X>() || x is void Function<Y>()) {
    print([x] is List<Function>);
  }
}
void main() {
  print([B(), C()] is List<A>);
  const K();
  print(equalAliases);
  print([f, h] is List<void Function<X>()>);
  print([f, g] is List<void Function<X>()>);
  joined(h);
  print(erased);
  print(chosen);
  show(I(), S());
  FutureOr<(int,)> r = (1,);
  show((2,), r);
  FutureOr<void Function()> v = () {};
  show(() {}, v);
  show((int x) {}, ([int x = 0]) {});
  print(<A>[D(), E()] is List<A<T Function<T>(T)>>);
  print([D(), E()] is List<A<T Function<T>(T)>>);
}
