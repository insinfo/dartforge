// Where the loop variable of a `for`-`in` is a function, each element becomes
// one: an object by its `call`, a generic function by its instantiation. No
// expression has the element, in a declaration, in the write of a local, a
// field, a setter or a top-level variable, in a literal and in `await for`.
import 'dart:async';

typedef F = int Function(int);
typedef Generic = T Function<T>(T);

T id<T>(T x) => x;
T other<T>(T x) => x;

class Callable {
  final int n;
  const Callable(this.n);
  int call(int x) => x + n;
}

class GenericCallable {
  const GenericCallable();
  X call<X>(X x) {
    print('call<$X>');
    return x;
  }
}

class Optional {
  int call(int x, [int y = 2]) => x + y;
}

extension type E(int n) {
  int call(int x) => x * n;
}

extension type Box<S>(S value) {
  (S, X) call<X>(X x) => (value, x);
}

extension type OfObject(Callable c) implements Callable {}

late F top;
set written(F f) => print('setter ${f is Generic} ${f(1)}');

class Holder {
  F field = id;
  set accessor(F f) => print('accessor ${f is Generic} ${f(2)}');

  void run() {
    for (field in <Generic>[id, other]) print('${field is Generic} ${field(3)}');
    for (accessor in <Generic>[id]) {}
  }
}

void bound<X extends Callable>(List<X> list) {
  for (F f in list) print(f(20));
}

void boundOfList<L extends List<Callable>>(L list) {
  for (F f in list) print(f(30));
}

void boxes<S>(S value) {
  for ((S, int) Function(int) f in <Box<S>>[Box(value)]) print(f(1));
}

void parameter(F f) {
  for (f in <Callable>[Callable(3)]) print(f(1));
}

Future<void> main() async {
  final generic = <Generic>[id, other];
  final objects = <Callable>[Callable(1), Callable(2)];

  for (F f in objects) print('${f is Callable} ${f(10)}');
  for (final F f in generic) print('${f is Generic} ${f(10)}');
  for (F f in <GenericCallable>[GenericCallable()]) print(f(10));
  for (F f in <Optional>[Optional()]) print(f(10));
  for (F f in <E>[E(2), E(3)]) print(f(10));
  for (F f in <OfObject>[OfObject(Callable(4))]) print(f(10));
  for (F f in const <Callable>[Callable(5)]) print(f(10));
  for (F f in {Callable(6)}) print(f(10));
  for (F f in objects.where((c) => c.n == 2)) print(f(10));
  boxes('s');
  bound(objects);
  boundOfList(objects);
  parameter(id);

  for (F? f in objects) print(f!(1));
  for (F? f in <Generic?>[id, null]) print(f?.call(1));
  for (Function f in objects) print(f is Callable);
  for (Function f in generic) print(f is Generic);
  for (FutureOr<F> f in objects) print(f is Callable);
  for (Generic f in <GenericCallable>[GenericCallable()]) print(f('g'));

  // Nothing is converted.
  for (Object o in objects) print(o is Callable);
  for (dynamic o in generic) print(o is Generic);
  for (var o in objects) print(o.n);

  F local;
  for (local in objects) print(local(10));
  for (local in generic) print('${local is Generic} ${local(10)}');
  for (top in generic) print('${top is Generic} ${top(10)}');
  for (written in generic) {}
  Holder().run();

  print([for (F f in objects) f(1)]);
  print({for (local in objects) local(1)});
  print({for (F f in <E>[E(5)]) f(1): f(2)});
  print([for (F f in objects) f].map((f) => f is Callable).toList());

  await for (F f in Stream.fromIterable(objects).where((c) => true)) {
    print(f(1));
  }
  Stream<Generic> generics() => Stream.fromIterable(generic);
  await for (local in generics()) print('${local is Generic} ${local(1)}');
  await for (top in generics()) print('${top is Generic} ${top(1)}');
  Stream<E> extensions() async* {
    yield E(6);
  }

  print([await for (F f in extensions()) f(1)]);

  // Each closure keeps the function of its own turn.
  final kept = <F>[];
  for (F f in objects) kept.add((x) => f(x));
  print(kept.map((f) => f(0)).toList());

  // The body writes the variable.
  for (F f in objects) {
    print(f(1));
    f = (x) => x * 100;
    print(f(1));
  }

  // A `dynamic` element is cast, and is not converted.
  for (F f in <dynamic>[id<int>]) print(f(1));
}
