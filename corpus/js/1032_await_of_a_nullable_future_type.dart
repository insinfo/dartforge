// The type of `await x` keeps the `?` of a future type: `Object?` for a
// `FutureOr<Object>?`, which waits for a `Future<Object?>`, and `int?` for a
// `Future<int>?`, whose value may be `null`.
import 'dart:async';

Future<void> object(FutureOr<Object>? x) async {
  final r = await x;
  print('${r is Future} $r');
}

Future<void> numbers(Future<int>? a, FutureOr<int>? b) async {
  print('${await a} ${await b}');
  print('${(await a) ?? 5} ${(await b) ?? 6}');
  print('${(await a)?.isEven} ${(await b)?.isEven}');
  print(switch (await a) { null => 'none', _ => 'some' });
  try {
    print((await a)! + 1);
  } catch (_) {
    print('no value');
  }
  try {
    print((await b)! + 1);
  } catch (_) {
    print('no value');
  }
}

Future<void> texts(
    Future<String>? s, Future<bool>? t, Future<List<int>>? l) async {
  print('${await s} ${(await s)?.length} ${await t} ${(await l)?.length}');
  final x = await s;
  print(x == null ? 'none' : x + x);
}

Future<void>
    variables<X extends Future<int>?, Y extends FutureOr<Object>?, Z extends Y>(
        X x, Y y, Z z) async {
  final a = await x, b = await y, c = await z;
  print('$a ${a == null} ${b is Future} $b ${c is Future} $c');
}

Future<void> variable<X extends FutureOr<Object>>(X? x) async {
  final a = await x;
  print('${a is Future} $a');
}

class Both implements Future<Object> {
  final Future<Object> inner;
  Both(this.inner);
  @override
  dynamic noSuchMethod(Invocation i) => super.noSuchMethod(i);
  @override
  Future<R> then<R>(FutureOr<R> Function(Object) onValue,
          {Function? onError}) =>
      inner.then(onValue, onError: onError);
}

class Kind {}

class BothOfKind extends Both implements Kind {
  BothOfKind(super.inner);
}

// The promotion is no future type: the type of the value is that of the bound.
Future<void> promoted<X extends FutureOr<Object>>(X x) async {
  if (x is Kind) {
    final a = await x;
    print('${a is Future} ${a is Kind} ${a is Kind ? '' : a}');
  }
}

class Whole implements Future<int> {
  @override
  dynamic noSuchMethod(Invocation i) => super.noSuchMethod(i);
  @override
  Future<R> then<R>(FutureOr<R> Function(int) onValue, {Function? onError}) =>
      Future.value(12).then(onValue, onError: onError);
}

Future<void> bounded<X extends Whole?>(X x) async {
  try {
    print((await x)! + 1);
  } catch (_) {
    print('no value');
  }
}

Future<void> nested(FutureOr<FutureOr<Object>?> x, FutureOr<Object?> y) async {
  final a = await x, b = await y;
  print('${a is Future} ${b is Future}');
}

Future<void> main() async {
  await object(Future<Object?>.value(1));
  await object(Future<Object?>.value(null));
  await object(Future<Object>.value(2));
  await object(Future<int?>.value(3));
  await object(Both(Future.value(4)));
  await object(null);
  await object(5);
  await numbers(null, null);
  await numbers(Future.value(1), Future.value(2));
  await numbers(Future.value(1), 3);
  await texts(null, null, null);
  await texts(Future.value('a'), Future.value(true), Future.value([1]));
  await variables<Future<int>?, FutureOr<Object>?, Future<Object?>?>(
      null, null, Future<Object?>.value(6));
  await variables<Future<int>, FutureOr<Object>?, FutureOr<Object>>(
      Future.value(7), Future<Object?>.value(8), Future<Object>.value(9));
  await variable<FutureOr<Object>>(Future<Object>.value(10));
  await variable<Object>(null);
  await promoted<FutureOr<Object>>(BothOfKind(Future.value(11)));
  await promoted<BothOfKind>(BothOfKind(Future.value(11)));
  await promoted<Object>(Kind());
  await bounded<Whole?>(null);
  await bounded<Whole>(Whole());
  await nested(Future<Object?>.value(1), Future<Object?>.value(1));
}
