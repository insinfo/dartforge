// The same through `await for`, `async*`, `yield*` and the cancellation of a
// subscription, which run a `finally` of their own.
import 'dart:async';

final error = Object();
final trace = StackTrace.fromString('original');
final other = StateError('cancel');
final second = StackTrace.fromString('second');

Stream<int> failing() async* {
  yield 1;
  try {
    await Future<int>.error(error, trace);
  } finally {
    await null;
    yield 2;
  }
}

Stream<int> delegated() async* {
  yield* Stream<int>.error(error, trace);
}

Stream<int> cleanupStream() async* {
  try {
    Error.throwWithStackTrace(error, trace);
  } finally {
    yield* Stream<int>.value(1);
    await null;
  }
}

Stream<int> relay() async* {
  await for (final x in failing()) {
    yield x;
  }
}

Stream<int> cancelFails() async* {
  try {
    yield 1;
    yield 2;
  } finally {
    try {
      Error.throwWithStackTrace(other, second);
    } finally {
      await null;
    }
  }
}

Future<void> drain(Stream<int> stream) async {
  await for (final x in stream) {
    if (x < 0) throw 'unexpected';
  }
}

Future<void> check(String name, Future<void> Function() run, Object want,
    StackTrace expected) async {
  try {
    await run();
    print('$name missing error');
  } catch (e, s) {
    print('$name ${identical(e, want)} ${identical(s, expected)}');
  }
}

Future<void> main() async {
  await check(
      'stream', () => drain(Stream<int>.error(error, trace)), error, trace);
  await check('async*', () => drain(failing()), error, trace);
  await check('yield*', () => drain(delegated()), error, trace);
  await check('yield* cleanup', () => drain(cleanupStream()), error, trace);
  await check('relay', () => drain(relay()), error, trace);
  await check('collection', () async {
    final values = [await for (final x in failing()) x];
    print(values);
  }, error, trace);
  await drain(failing()).catchError((Object e, StackTrace s) {
    print('catchError ${identical(e, error)} ${identical(s, trace)}');
  });
  await check('body', () async {
    final controller = StreamController<int>(onCancel: () async {
      await null;
      try {
        Error.throwWithStackTrace(other, second);
      } catch (_) {}
    });
    controller.add(1);
    await for (final x in controller.stream) {
      Error.throwWithStackTrace(error, trace);
    }
  }, error, trace);
  await check('cancel pending', () async {
    await for (final x in failing()) {
      if (x == 2) break;
    }
    Error.throwWithStackTrace(other, second);
  }, other, second);
  await check('cancel break', () async {
    await for (final x in cancelFails()) {
      break;
    }
  }, other, second);
  await check('cancel return', () async {
    await for (final x in cancelFails()) {
      return;
    }
  }, other, second);
  await check('cancel replaces', () async {
    await for (final x in cancelFails()) {
      Error.throwWithStackTrace(error, trace);
    }
  }, other, second);
  await check('subscription', () async {
    final ready = Completer<void>();
    final sub = cancelFails().listen((x) {
      if (x == 1) ready.complete();
    });
    await ready.future;
    await sub.cancel();
  }, other, second);
}
