// A type alias used as a value takes its parameters instantiated to bounds,
// also when a bound mentions the parameter itself or another one.
typedef Own<T extends List<T>> = List<T>;
typedef Two<A extends List<B>, B extends Map<A, B>> = (A, B);
typedef Chain<A extends B, B extends num> = Map<A, B>;
typedef After<A extends List<B>, B extends Comparable<B>> = Map<A, B>;
typedef Late<A extends Map<B, C2>, B extends List<B>, C2 extends Set<A2>, A2 extends C2> = (A, B, C2, A2);
typedef Fn<T extends Comparable<T>> = T Function(T, {List<T>? all});
typedef Generic<T extends Iterable<T>> = R Function<R extends T>(R, T);
typedef Free<T> = Set<T>;
typedef Same<T extends C<T>> = C<T>;
typedef Nullable<T extends List<T>> = T?;

class C<T extends C<T>> {}

void show(Type t) => print(t);

void main() {
  show(Own);
  show(Two);
  show(Chain);
  show(After);
  show(Late);
  show(Fn);
  show(Generic);
  show(Free);
  show(Same);
  show(C);
  show(Nullable);
  print(Own == List<List<dynamic>>);
  print(Same == C);
  print(Free == Set<dynamic>);
  print([Own, Same, Own].toSet().length);
}
