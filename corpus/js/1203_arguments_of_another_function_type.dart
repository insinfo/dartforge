// Dynamic calls with a function of another type than the one that the parameter, written
// as a function, asks for: the type parameters and the `?` count.
void accept(void Function<T>() action) {}
void acceptPlain(void Function() action) {}
Object? wide<T>(Object? x) => x;

class D<E> {
  void put(covariant void use(void action<T>(E e))) {}
}

String call(dynamic Function() run) {
  try {
    run();
    return 'called';
  } on TypeError {
    return 'refused';
  }
}

void main() {
  void plain(void use(void action())) {}
  void generic(void use(void action<T>())) {}
  void nullable(void use(int f(int x)?)) {}
  void inner<E>(E callback<T>(E x)) {}
  final dynamic p = plain, g = generic, n = nullable, i = inner;
  final dynamic d = D<int>();
  print(call(() => p(accept)));
  print(call(() => g(acceptPlain)));
  print(call(() => n((int Function(int) f) {})));
  print(call(() => i<int>(wide)));
  print(call(() => d.put(accept)));
}
