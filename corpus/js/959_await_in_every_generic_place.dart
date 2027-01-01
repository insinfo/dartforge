// The value of an `await` is tested against the future of its type, `Future<T>`, where the
// static type is not a future. Every place that declares the type variable of that test.
import 'dart:async';

final log = <String>[];
void say(String where, Object? value) => log.add('$where ${value is Future ? 'a future' : value}');

Future<void> top<T>(T x) async => say('top', await x);

Future<void> bounded<T extends Object>(T x) async => say('bounded', await x);

Future<void> list<T>(List<T> xs) async => say('list', await xs.first);

Stream<Object?> stars<T>(T x) async* {
  final y = await x;
  yield y is Future ? 'a future' : y;
}

Future<void> functionType<T>(T x) async {
  // The type has a variable of its own besides the one in scope.
  FutureOr<S Function<S>(S, T)> f = <S>(S s, T t) => s;
  say('function type', (await f)<int>(1, x));
  final FutureOr<(T, {S Function<S>(S) id})> r = (x, id: <S>(S s) => s);
  say('record', (await r).id<int>(2));
}

class C<T> {
  final T value;
  late final Future<void> field = (() async => say('late field', await value))();
  final Future<void> Function() closure;
  final Future<void> Function() inBody;

  C(this.value)
      : closure = (() async => say('initializer', await value)),
        inBody = (<S>(S s) => () async => say('generic in initializer', await s))(value);

  factory C.factory(T x) {
    void run() async => say('factory', await x);
    run();
    return C(x);
  }

  Future<void> method() async => say('method', await value);

  Future<void> generic<S>(S s) async {
    Future<void> inner<R>(R r) async {
      say('inner R', await r);
      say('inner S', await s);
      say('inner T', await value);
      final pair = (r, s, value);
      say('pair', (await pair).$1);
    }

    await inner<S>(s);
  }

  static Future<void> still<S>(S s) async => say('static', await s);

  Future<void> operator <<(T x) async => say('operator', await x);

  set setter(T x) => () async {
        say('setter', await x);
      }();
}

class D<A, B> extends C<B> {
  D(super.value);

  Future<void> again() async => say('inherited', await value);
}

mixin M<T> {
  T get held;
  Future<void> mixed() async => say('mixin', await held);
}

class N extends Object with M<Object> {
  final Object held;
  N(this.held);
}

extension E<T> on List<T> {
  Future<void> extended() async => say('extension', await first);
  Future<void> extendedGeneric<S>(S s) async => say('extension S', await s);
}

extension type X<T>(T it) {
  Future<void> wrapped() async => say('extension type', await it);
  static Future<void> still<S>(S s) async => say('extension type static', await s);
}

enum G<T> {
  one<Object>();

  Future<void> of(T x) async => say('enum', await x);
}

typedef Call = Future<void> Function<S>(S);

Future<void> each<T>(T x, String kind) async {
  log.add('== $kind');
  await top<T>(x);
  if (x is Object) await bounded<Object>(x);
  await list<T>([x]);
  await stars<T>(x).forEach((v) => say('async*', v));
  await functionType<T>(x);
  final c = C<T>(x);
  await c.field;
  await c.closure();
  await c.inBody();
  C<T>.factory(x);
  await c.method();
  await c.generic<T>(x);
  await C.still<T>(x);
  await (c << x);
  c.setter = x;
  await D<int, T>(x).again();
  if (x is Object) await N(x).mixed();
  await [x].extended();
  await [0].extendedGeneric<T>(x);
  await X<T>(x).wrapped();
  await X.still<T>(x);
  if (x is Object) await G.one.of(x);
  final Call call = <S>(S s) async => say('expression', await s);
  await call<T>(x);
  Future<void> local<S extends T>(S s) async => say('local', await s);
  await local<T>(x);
  for (final e in [x]) {
    say('loop', await e);
  }
  switch (x) {
    case final y:
      say('pattern', await y);
  }
  if (x is FutureOr<int>) say('promoted', await x);
  await Future<void>.delayed(Duration.zero);
}

Future<void> main() async {
  await each<int>(1, 'int');
  await each<Object>(Future<int>.value(2), 'Object, a future of int');
  await each<Object>(Future<Object?>.value(3), 'Object, a future of Object?');
  await each<Object?>(Future<Object?>.value(4), 'Object?, a future of Object?');
  await each<Object>(Future<Never>.delayed(Duration.zero, () => throw 'no'), 'Object, a future of Never')
      .catchError((Object e) => log.add('caught $e'));
  await each<Future<int>>(Future<int>.value(5), 'Future<int>');
  await each<FutureOr<int>>(Future<int>.value(6), 'FutureOr<int>, a future');
  await each<FutureOr<int>?>(null, 'FutureOr<int>?, null');
  await each<dynamic>(Future<String>.value('7'), 'dynamic');
  log.forEach(print);
}
