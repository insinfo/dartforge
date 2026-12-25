// An object with a generic `call`, where a function that is not generic is
// expected, gives the tear-off of `call` with the type arguments of the context.
class P<T> {
  final T value;
  P(this.value);
}

class Callable {
  P<T> call<T>(T value) => P<T>(value);
}

class Two<E> {
  final E first;
  Two(this.first);
  Map<E, S> call<S extends num>(E e, S s) => {first: s, e: s};
}

class Plain {
  int call(int x) => x + 1;
}

P<num> through(P<num> Function(int) f) => f(5);
P<S> within<S>(Callable c, S s) {
  final P<S> Function(S) f = c;
  return f(s);
}

void main() {
  final object = Callable();
  final P<num> Function(int) a = Callable();
  print(a(1).runtimeType);
  final P<num> Function(int) b = object;
  print(b(1).runtimeType);
  print(through(object).runtimeType);
  print(through(Callable()).runtimeType);
  print(within<String>(object, 'x').runtimeType);
  print(within<num>(object, 1).runtimeType);
  final Map<Object, num> Function(String, int) c = Two<String>('k');
  print(c('a', 2).runtimeType);
  print(c('a', 2));
  final int Function(int) d = Plain();
  print(d(3));
  final Function e = object;
  print(e<num>(1).runtimeType);
  print(e(1).runtimeType);
  final P<T> Function<T>(T) g = object;
  print(g(1).runtimeType);
  print(a.runtimeType);
}
