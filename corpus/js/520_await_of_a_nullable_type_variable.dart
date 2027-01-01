// prod-list-class: 52, 54: dart2js cannot be the reference, because a list literal of a top type is `JSArray<dynamic>` there (UP100).
// `flatten` keeps the `?` of a type variable, of its bound and of a promotion, and the
// value is awaited when it is a future of that type.
import 'dart:async';

class SubFuture implements Future<int> {
  final Future<int> real = Future<int>.value(7);
  Future<R> then<R>(FutureOr<R> Function(int) onValue, {Function? onError}) =>
      real.then<R>(onValue, onError: onError);
  Future<int> catchError(Function onError, {bool Function(Object)? test}) =>
      real.catchError(onError, test: test);
  Future<int> whenComplete(FutureOr<void> Function() action) =>
      real.whenComplete(action);
  Stream<int> asStream() => real.asStream();
  Future<int> timeout(Duration limit, {FutureOr<int> Function()? onTimeout}) =>
      real.timeout(limit, onTimeout: onTimeout);
}

extension type ExtensionFuture(Future<String> _) implements Future<String?> {}

extension type ExtensionSubFuture(SubFuture _) implements SubFuture {}

String of<T>(T x) => '$T $x';

Future<void> promoted<
    X,
    A extends Future<int>,
    B extends SubFuture,
    C extends FutureOr<Object>,
    D extends Future<int>?,
    E extends A,
    F extends A?,
    G extends FutureOr<FutureOr<int>>,
    H extends ExtensionFuture>(String label, X x) async {
  print('-- $label');
  if (x is A?) print('A? ${of(await x)}');
  if (x is A) print('A ${of(await x)}');
  if (x is B?) print('B? ${of(await x)}');
  if (x is C?) print('C? ${of(await x)}');
  if (x is C) print('C ${of(await x)}');
  if (x is D) print('D ${of(await x)}');
  if (x is D?) print('D? ${of(await x)}');
  if (x is E?) print('E? ${of(await x)}');
  if (x is F) print('F ${of(await x)}');
  if (x is G?) print('G? ${of(await x)}');
  if (x is H?) print('H? ${of(await x)}');
  if (x is Future<int>?) print('Future? ${of(await x)}');
  if (x is FutureOr<int?>) print('FutureOr ${of(await x)}');
  if (x is int?) print('int? ${of(await x)}');
}

Future<void> declared<
    A extends Future<int>,
    B extends SubFuture?,
    C extends FutureOr<Object>?,
    D extends A?,
    E extends ExtensionSubFuture?,
    F extends FutureOr<FutureOr<int>>?>(A a, B b, C c, D d, E e, F f) async {
  A? an = a as dynamic;
  D? dn;
  print(of(await a));
  print(of(await b));
  print(of(await c));
  print(of(await d));
  print(of(await e));
  print(of(await f));
  print(of(await an));
  print(of(await dn));
}

class Holder<X, A extends Future<Object>> {
  X x;
  Holder(this.x);
  Future<List<Object?>> list() async {
    final value = x;
    if (value is A?) {
      final l = [await value];
      print(l.runtimeType);
      l.add(null as dynamic);
      return l;
    }
    return [];
  }
}

// `return e` in an `async` body completes with the value of the future.
Future<int?> returned<X, A extends Future<int>>(X x) async {
  if (x is A?) return x;
  return -1;
}

void closures<A extends Future<int>, B extends A?>(A? a, B b, FutureOr<int>? c) {
  print((() async => a).runtimeType);
  print((() async => b).runtimeType);
  print((() async => c).runtimeType);
  print((() async {
    if (b != null) return b;
    return a;
  }).runtimeType);
  print((() async* {
    yield await a;
    yield await b;
  }).runtimeType);
}

Stream<Object?> yielded<X, A extends Future<int>>(X x) async* {
  if (x is A?) {
    yield await x;
    yield (await x) == null;
  }
}

Future<void> loops<X, S extends Stream<int>>(X x, S s) async {
  await for (var e in s) print(of(e));
  if (x is Stream<int?>) {
    await for (var e in x) print(of(e));
  }
}

// Only a future of the flattened type is awaited: `Future<Object?>` is a
// `FutureOr<Object>` as an object, but it is one of the futures of a `FutureOr<Object?>`.
Future<void> tested() async {
  FutureOr<Object>? nullable = Future<Object?>.value(1);
  FutureOr<Object> plain = Future<Object?>.value(2);
  Object object = Future<Object?>.value(3);
  Object future = Future<int>.value(4);
  dynamic any = Future<Object?>.value(5);
  print(await (nullable as FutureOr<Object>?));
  print((await plain) is Future<Object?>);
  print((await object) is Future<Object?>);
  print(await future);
  print(await any);
}

Future<void> main() async {
  final seven = Future<int>.value(7);
  await promoted<Object?, Future<int>, SubFuture, FutureOr<Object>, Future<int>?,
      Future<int>, Future<int>?, FutureOr<int>, ExtensionFuture>('null', null);
  await promoted<Object?, Future<int>, SubFuture, FutureOr<Object>, Future<int>?,
      Future<int>, Future<int>?, FutureOr<int>, ExtensionFuture>('Future<int>', seven);
  await promoted<Object?, Future<int>, SubFuture, FutureOr<Object>, Future<int>?,
      Future<int>, Future<int>?, FutureOr<int>, ExtensionFuture>('int', 5);
  await promoted<Object?, Future<int>, SubFuture, Object, Future<int>?,
      Future<int>, Future<int>?, FutureOr<int>, ExtensionFuture>('Future<String>',
      Future<String>.value('s'));
  await declared<Future<int>, SubFuture?, FutureOr<Object>?, Future<int>?,
      ExtensionSubFuture?, FutureOr<int>?>(seven, null, null, null, null, null);
  await declared<Future<int>, SubFuture?, FutureOr<Object>?, Future<int>?,
          ExtensionSubFuture?, FutureOr<int>?>(
      seven, SubFuture(), seven, seven, ExtensionSubFuture(SubFuture()), 8);
  print(await Holder<Object?, Future<Object>>(null).list());
  print(await Holder<Object?, Future<int>>(seven).list());
  print(await returned<Object?, Future<int>>(null));
  print(await returned<Object?, Future<int>>(seven));
  closures<Future<int>, Future<int>?>(seven, null, 1);
  print(await yielded<Object?, Future<int>>(seven).toList());
  print(await yielded<Object?, Future<int>>(null).toList());
  await loops<Object?, Stream<int>>(
      Stream<int?>.fromIterable([1, null]), Stream<int>.fromIterable([2]));
  await tested();
}
