// A `switch` expression that an async body returns, whose branches give generic functions, `null`,
// objects with a `call` method and closures, where a function `int Function(int)` is expected.
// The whole value of the `switch` is converted, after the branches gave it one type.
import 'dart:async';

typedef F = int Function(int);

X same<X>(X x) => x;
X twin<X>(X x) => x;
X? maybe<X>(X? x) => x;
int plus(int x) => x + 1;

class Callable {
  final int by;
  Callable(this.by);
  int call(int x) => x * by;
}

class Generic {
  final String name;
  Generic(this.name);
  X call<X>(X x) {
    print('$name $X');
    return x;
  }
}

String shown(F? f) => f == null ? 'null' : '${f(20)} ${f is Object Function(Object)}';

Future<F> generic(int x) async => switch (x) { 0 => same, _ => twin };
Future<F?> genericOrNull(int x) async {
  return switch (x) { 0 => same, 1 => twin, _ => null };
}

Future<F?> functionOrNull(int x) async => switch (x) { 0 => plus, 1 => (int y) => y - 1, _ => null };
Future<F> callable(int x) async => switch (x) { 0 => Callable(2), _ => Callable(3) };
Future<F> genericCallable(int x) async {
  return switch (x) { 0 => Generic('first'), 1 => throw StateError('no function'), _ => Generic('last') };
}

Future<F> nested(int x) async => switch (x) {
      0 => switch (x + 1) { 1 => same, _ => twin },
      _ => x > 1 ? twin : same,
    };

Future<F> future(int x) async => switch (x) { 0 => Future.value(plus), _ => plus };
Future<F?> onlyNull(int x) async => switch (x) { _ => null };

// The branches wait, and the scrutinee too.
Future<F?> waits(Future<int> x) async {
  try {
    return switch (await x) {
      0 => await Future.value(plus),
      1 => same<int>,
      2 when await Future.value(true) => await callable(0),
      3 => await generic(0),
      _ => null,
    };
  } finally {
    print('left');
  }
}

Future<F> dynamicBranch(dynamic x) async => switch (x) { F() => x, _ => plus };

Future<T Function(T)> ofType<T>(int x) async => switch (x) { 0 => same, _ => twin };
Future<T Function(T)?> ofTypeOrNull<T>(int x) async => switch (x) { 0 => same, _ => null };

FutureOr<F> direct(int x) => switch (x) { 0 => plus, _ => (int y) => y - 1 };
F? plain(int x) => switch (x) { 0 => same, _ => null };

Iterable<F?> iterable(int x) sync* {
  yield switch (x) { 0 => same, _ => null };
  yield switch (x) { 0 => same, _ => twin };
}

Stream<F?> stream(int x) async* {
  yield switch (await Future.value(x)) { 0 => same, _ => null };
  yield switch (x) { 0 => Callable(4), _ => Callable(5) };
  final F local = switch (x) { 0 => Generic('stream'), _ => Generic('other') };
  yield local;
}

Future<void> main() async {
  for (var x = 0; x < 3; x++) {
    print('$x ${shown(await generic(x))}');
    print('$x ${shown(await genericOrNull(x))}');
    print('$x ${shown(await functionOrNull(x))}');
    print('$x ${shown(await callable(x))}');
    try {
      print('$x ${shown(await genericCallable(x))}');
    } on StateError catch (error) {
      print('$x ${error.message}');
    }
    print('$x ${shown(await nested(x))}');
    print('$x ${shown(await future(x))}');
    print('$x ${shown(await onlyNull(x))}');
    print('$x ${shown(await direct(x))}');
    print('$x ${shown(plain(x))}');
    for (final f in iterable(x)) {
      print('$x ${shown(f)}');
    }
    await for (final f in stream(x)) {
      print('$x ${shown(f)}');
    }
    final strings = await ofType<String>(x);
    print('$x ${strings('text')}');
    print('$x ${(await ofTypeOrNull<double>(x))?.call(1.5)}');
  }
  for (var x = 0; x < 5; x++) {
    print('$x ${shown(await waits(Future.value(x)))}');
  }
  print(shown(await dynamicBranch(plus)));
  print(shown(await dynamicBranch(3)));
}
