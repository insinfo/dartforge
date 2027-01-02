// A parameter written as a function inside another one: `void use(void action<T>())`.
// Its type parameters and its `?` are part of the type of the outer function, also when
// that is a closure or a local function.
T identity<T>(T x) => x;
void accept(void Function<T>() action) => print('generic');
void show(int Function(int) f) => print(f(42));

class C {
  void method(void use(void action<T>()), {int call(int x)?}) {}
}

class D<E> {
  D([E this.made<T>(E e, T t)?]);
  final E Function<T>(E e, T t)? made;
  void put(covariant void use(void action<T>(E e))) => print('put');
  String both<U>(String bar<V>(E e, U u, V v)?, E e, U u) =>
      bar == null ? 'none' : bar<bool>(e, u, true) + bar(e, u, 1.5);
}

String three<V, E, U>(E e, U u, V v) => '$e$u$v<$E,$U,$V>';
void receive(void use(void action<T>())) => print('received');

typedef Old(void use(void action<T extends num>(T t)?));

// The type of `callback` names the type parameter of the function around it.
void probe(dynamic f) {
  print(f is void Function<E>(E Function<T>(E)));
  print(f is void Function<E>(Object? Function<T>(Object?)));
  print(f is void Function<E>(E Function(E)));
}

// The context asks for a narrower parameter than the one that is written.
void Function<X>(void Function<T>()) contextual() =>
    <X>(void callback<T>()?) => print(callback == null);

int twice(int g(int x)?) {
  if (g != null) return g(1) + g(2);
  return 0;
}

void main() {
  final closure = (void use(void action<T>())) => use(<T>() {});
  void local(void use(void action<T>()), [int? n]) {}
  void nullable(void use(int f(int x)?)) => use(null);
  void bounded(void use(void action<T extends num>(T t))) {}
  void named({void use(void action<T>())?, required int f(int x)}) {}
  final Object method = C().method;
  final Object top = receive;
  for (final f in [closure, local, method, top, nullable, bounded, named]) {
    print([
      f is void Function(void Function(void Function<T>())),
      f is void Function(void Function(void Function())),
      f is void Function(void Function(int Function(int)?)),
      f is void Function(void Function(int Function(int))),
      f is void Function(void Function(void Function<T extends num>(T))),
      f is void Function(
          {void Function(void Function<T>())? use,
          required int Function(int) f}),
    ]);
  }
  final dynamic called = closure, second = local, third = nullable;
  called(accept);
  second(accept);
  third((int Function(int)? f) => print(f));
  void other(void Function<T>(int) a) {}
  final dynamic d = D<int>();
  d.put(other);
  void old(void use(void action<T extends num>(T t)?)) {}
  print(old is Old);

  void inner<E>(E callback<T>(E x)) {}
  probe(inner);
  probe(<E>(E callback<T>(E x)) {});
  final dynamic g = contextual();
  print(g is void Function<X>(void Function<T>()?));
  g<int>(null);
  g<int>(<T>() {});

  print([twice((x) => x * 2), twice(null)]);
  void run(void f<T>(T x)?) {
    if (f != null) f(1);
    while (f != null) {
      f('a');
      f<num>(2);
      break;
    }
  }

  run(<T>(T x) => print('$T $x'));
  void looped(void take(int Function(int) f)?) {
    while (take != null) {
      take(identity);
      break;
    }
  }

  looped(show);
  print(D<String>().both<int>(null, 'e', 1));
  print(D<String>().both<int>(<V>(e, u, v) => '$e$u$v<$V>', 'e', 1));
  print(D<int>(<T>(e, t) => e + 1).made!(4, 'x'));
  written();
}

// The same type written twice, in the results of a closure, and beside a parameter
// without a type.
typedef Result = int Function(void Function<T>(T));

void Function<X>(X, void Function<T>(X)) beside() =>
    <X>(value, void callback<T>(X x)) {};

List<T> wrap<T>(T x) => <T>[x];

// With the name of a type of `dart:core`.
void consume<Null>(Null value) {}

class F {
  final Object? f;
  F(this.f(int x)?);
  F.twice(int this.f(int x));
}

void written() {
  final Object choose = <X>(bool first) {
    if (first) return (void callback<T>(T value)) => 1;
    return (void callback<U>(U value)) => 2;
  };
  Result local<X>(bool first) {
    if (first) return (void callback<T>(T value)) => 1;
    return (void callback<U>(U value)) => 2;
  }

  final Object torn = local;
  final Object same = <X>(bool c, void a<T>(T t), void b<T>(T t)) {
    if (c) return a;
    return b;
  };
  print([choose is Result Function<X>(bool), torn is Result Function<X>(bool)]);
  print(same is void Function<T>(T) Function<X>(
      bool, void Function<T>(T), void Function<T>(T)));
  final Object f = beside();
  print([
    f is void Function<X>(Object?, void Function<T>(X)),
    f is void Function<X>(X, void Function<T>(X)),
  ]);
  void use(List<T> f<T>(T x)?) {
    if (f != null) print([f(1) is List<int>, f('a').first]);
  }

  use(wrap);
  final dynamic named = (void callback<Null>(Null value)) => callback(1);
  named(consume);
  print(named is void Function(void Function<T>(T)));
  print([
    F.new is F Function(dynamic Function(int)?),
    F.new is F Function(Object?),
    F.twice((x) => x + 1).f is int Function(int),
  ]);
}
