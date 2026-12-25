// A constant does not see the type variables in scope: `const List<T> x = []` is a
// `List<Never>`, in a local, in a default value and in a constant argument.
class C<T> {
  final Object? v;
  const C([this.v]);
  Type get t => T;
}
class D<T> {
  List<T> def([List<T> x = const [], (List<T>, int) r = const ([], 1)]) {
    print('${x.runtimeType} ${r.runtimeType}');
    return x;
  }
  void m({void Function(T)? f, C<T> c = const C()}) => print(c.runtimeType);
}
void a<T>() {
  const List<T> x = [];
  const Map<T, List<T>> y = {};
  const Set<T> z = {};
  const (List<T>, C<T>) r = ([], C());
  const C<T> c = C([1]);
  const C<void Function(T)> h = C();
  const List<List<T>> n = [[], []];
  const FutureOrList<T> al = [];
  const List<T>? q = true ? [] : null;
  const Object o = <Object>[C<Never>(), []];
  print([x.runtimeType, y.runtimeType, z.runtimeType, r.$1.runtimeType, r.$2.runtimeType, c.runtimeType,
    h.runtimeType, n.runtimeType, n[0].runtimeType, al.runtimeType, q.runtimeType, o.runtimeType]);
  print(identical(x, const <Never>[]));
  for (const List<T> k = [];;) { print(k.runtimeType); break; }
}
typedef FutureOrList<T> = List<T>;
void main() {
  a<int>();
  D<String>()..def()..m();
}
