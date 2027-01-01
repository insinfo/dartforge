// The continuations of the `await`s of an activation are registered in its zone, once: one unary
// and one binary callback, whatever the number of `await`s. The root zone registers nothing.
import 'dart:async';

var _unary = 0, _binary = 0, _nullary = 0, _runs = 0, _binaryRuns = 0;

final spec = ZoneSpecification(
  registerCallback: <R>(self, parent, zone, f) {
    _nullary++;
    return parent.registerCallback(zone, f);
  },
  registerUnaryCallback: <R, T>(self, parent, zone, f) {
    _unary++;
    return parent.registerUnaryCallback<R, T>(zone, (T x) => f(x));
  },
  registerBinaryCallback: <R, A, B>(self, parent, zone, f) {
    _binary++;
    return parent.registerBinaryCallback<R, A, B>(zone, (A a, B b) => f(a, b));
  },
  runUnary: <R, T>(self, parent, zone, f, x) {
    _runs++;
    return parent.runUnary(zone, f, x);
  },
  runBinary: <R, A, B>(self, parent, zone, f, a, b) {
    _binaryRuns++;
    return parent.runBinary(zone, f, a, b);
  },
);

class Own implements Future<int> {
  final Future<int> of;
  Own(this.of);
  @override
  Future<R> then<R>(FutureOr<R> Function(int) f, {Function? onError}) => of.then(f, onError: onError);
  @override
  dynamic noSuchMethod(Invocation i) => super.noSuchMethod(i);
}

Future<void> count(String name, FutureOr<Object?> Function() body) async {
  _unary = _binary = _nullary = _runs = _binaryRuns = 0;
  Object? result;
  try {
    result = await runZoned(() async => body(), zoneSpecification: spec);
  } catch (e) {
    result = 'threw $e';
  }
  print('$name $result unary $_unary binary $_binary runs $_runs $_binaryRuns');
}

Stream<int> stream(int n) async* {
  for (var i = 0; i < n; i++) {
    yield await i + await Future.value(1);
  }
}

Future<void> main() async {
  await count('none', () async => 1);
  await count('value', () async => await 1);
  await count('three values', () async => await 1 + await 2 + await 3);
  await count('completed', () async {
    final f = Future.value(4);
    await null;
    return await f + await f;
  });
  await count('pending', () async {
    final c = Completer<int>();
    scheduleMicrotask(() => c.complete(21));
    final v = await c.future;
    return v * 2;
  });
  await count('error', () async {
    final c = Completer<int>();
    scheduleMicrotask(() => c.completeError('e'));
    try {
      return await c.future;
    } catch (e) {
      return 'caught $e';
    }
  });
  await count('uncaught', () async {
    await null;
    throw 'late';
  });
  await count('own future', () async => await Own(Future.value(7)));
  await count('async*', () async {
    var sum = 0;
    await for (final x in stream(3)) {
      sum += x;
    }
    return sum;
  });
  // Another zone at the first `await`: the one of the activation.
  final zone = Zone.current.fork(specification: spec, zoneValues: {#k: 'inner'});
  _unary = 0;
  final v = await zone.run(() async {
    await null;
    final a = Zone.current[#k];
    await Zone.root.run(() async => await null);
    return '$a ${Zone.current[#k]}';
  });
  print('$v $_unary ${Zone.current[#k]}');
}
