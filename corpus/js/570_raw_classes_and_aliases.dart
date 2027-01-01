// prod-follows-dart2js: the class of a list is `JSArray` in its text.
// A raw generic class or alias, as a type or as a type literal, has its default types,
// also in a constant: `C` is `C<num>` with `class C<T extends num>`.
typedef Pair<T extends num, S extends T> = Map<T, S>;
class C<T extends num> {}
class D<T extends num, S extends List<T>> {}
class F<X extends F<X>> {}
typedef G<X extends List<X>> = void Function(X);
typedef H<X extends F<X>> = F<X>;
const c1 = [C, D, F, Pair, H, G];
bool same(Object? a, Object? b) => a == b;
typedef Id<T> = T;
void main() {
  Object m1 = <int, double>{1: 2.5};
  Object m2 = <int, String>{1: 'a'};
  print('${m1 is Pair} ${m2 is Pair}');
  print(c1);
  print([C, D, F, Pair, H, G]);
  print(same(C, Id<C<num>>));
  print(same(c1[0], Id<C<num>>));
  print(same(c1[1], Id<D<num, List<num>>>));
  print(same(c1[2], Id<F<F<dynamic>>>));
  print(identical(C, Id<C<num>>));
  print(<C>[].runtimeType);
  print(<D>[].runtimeType);
  print(<Pair>[].runtimeType);
  print(<H>[].runtimeType);
  print(<G>[].runtimeType);
  Object n = <List<D<num, List<dynamic>>>>[];
  print(n is List<List<D>>);
}
