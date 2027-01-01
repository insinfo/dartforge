// A generic function instantiated with a generic function type: the type variables of the argument
// stay bound to it, not to the function types around it.
typedef Id = U Function<U>(U);

S Function<S>(T, S) make<T>(T x) => <S>(T a, S b) => b;
List<S Function<S>(T, List<S>)> list<T>() => [];
(T, S Function<S>(T)) Function<S>(S)? record<T>() => null;

void main() {
  final Object f = make<Id>;
  print(f is S Function<S>(Id, S) Function(Id));
  print(f is S Function<S>(S Function<U>(S), S) Function(Id));
  final Object g = make<Id>(<U>(U u) => u);
  print(g is S Function<S>(Id, S));
  print(g is S Function<S>(S Function<U>(S), S));
  final Object l = list<Id>;
  print(l is List<S Function<S>(Id, List<S>)> Function());
  print(l is List<S Function<S>(S Function<U>(U), List<S>)> Function());
  print(f.runtimeType == (make<U Function<U>(U)>).runtimeType);
  final Object n = make<int>;
  print(n is S Function<S>(int, S) Function(int));
}
