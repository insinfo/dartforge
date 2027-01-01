// prod-list-class: 1, 2, 3: dart2js cannot be the reference, because it names type parameters as dartdevc does.
// ddc-wrong: dartdevc 3.6.2 names the type parameters of a generic function type T1, T2, ... in its text, where the VM writes Y0, Y1, ...; nothing else differs.
// A constant does not depend on the type variables in scope, also those in the bounds of a
// generic function type.
List<void Function<X extends T>()> f<T>() => const [];
List<void Function<X>(T)> g<T>() => const [];
List<T Function()> h<T>() => const [];
Map<T, void Function<X extends List<T>>()> m<T>() => const {};
class A<T> {
  final Set<void Function<X extends T>()> s;
  const A(this.s);
  Set<void Function<X extends T>()> get k => const {};
  Object get r => const <List<void Function()>>[];
}
void main() {
  print(f<int>().runtimeType);
  print(g<int>().runtimeType);
  print(h<int>().runtimeType);
  print(f<int>() is List<Never>);
  print(m<int>() is Map<Never, Never>);
  print(A<int>(const {}).k is Set<Never>);
}
