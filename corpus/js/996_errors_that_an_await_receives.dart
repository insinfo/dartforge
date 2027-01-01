// An error that an `await` receives: the `catch` has the same object and the
// same trace, through each `async` function that it crosses, and an error that
// nobody catches leaves as it came.
import 'dart:async';

class Plain implements Exception {
  const Plain(this.code);
  final int code;
  @override
  String toString() => 'Plain $code';
}

class Coded extends Error {
  Coded(this.code);
  final int code;
  @override
  String toString() => 'Coded $code';
}

final given = StackTrace.fromString('the given trace');
final other = StackTrace.fromString('another trace');

Future<void> pass(Future<void> Function() f) async {
  await f();
}

Future<void> withFinally(Future<void> Function() f) async {
  try {
    await f();
  } finally {
    await null;
    print('  finally');
  }
}

Future<void> again(Future<void> Function() f) async {
  try {
    await f();
  } on Plain {
    print('  rethrow of a Plain');
    rethrow;
  } catch (e) {
    print('  rethrow of $e');
    rethrow;
  }
}

Future<void> otherTrace(Future<void> Function() f) async {
  try {
    await f();
  } catch (e) {
    Error.throwWithStackTrace(e, other);
  }
}

Stream<int> values(Future<void> Function() f) async* {
  yield 1;
  await f();
  yield 2;
}

Future<void> loop(Future<void> Function() f) async {
  await for (final value in values(f)) {
    print('  value $value');
  }
}

Future<void> two(Future<void> Function() f) async {
  for (var i = 0; i < 2; i++) {
    try {
      await f();
    } catch (e, st) {
      if (i == 1) rethrow;
      print('  first ${identical(st, given)}');
    }
  }
}

Future<void> show(String name, Object error,
    Future<void> Function(Future<void> Function()) form) async {
  print(name);
  try {
    await form(() => Future<void>.error(error, given));
    print('  no error');
  } catch (e, st) {
    print('  $e ${identical(e, error)} ${identical(st, given)} $st');
    if (e is Error) print('  its own: ${e.stackTrace}');
  }
}

Future<void> main() async {
  final forms = {
    'direct': (Future<void> Function() f) => f(),
    'pass': pass,
    'finally': withFinally,
    'rethrow': again,
    'another trace': otherTrace,
    'stream': loop,
    'twice': two,
  };
  for (final MapEntry(:key, :value) in forms.entries) {
    await show('$key, exception', const Plain(1), value);
    await show('$key, error', Coded(2), value);
    await show('$key, text', 'text', value);
    await show('$key, number', 3, value);
  }

  // The trace of the first time stays in the error.
  final coded = Coded(4);
  for (final trace in [given, other]) {
    try {
      await Future<void>.error(coded, trace);
    } catch (e, st) {
      print('${identical(st, trace)} ${coded.stackTrace}');
    }
  }
  try {
    throw coded;
  } catch (e, st) {
    print('${identical(e, coded)} ${coded.stackTrace}');
  }

  // An error that is thrown keeps its trace through the functions.
  StackTrace? thrown;
  Future<void> throwing() async {
    try {
      throw Coded(5);
    } catch (e, st) {
      thrown = st;
      rethrow;
    }
  }

  try {
    await pass(() => again(throwing));
  } catch (e, st) {
    print('$e ${'$st' == '$thrown'} ${'${(e as Error).stackTrace}' == '$st'}');
  }

  // Errors that come together.
  try {
    await Future.wait([
      Future<void>.error(const Plain(6), given),
      pass(() => Future<void>.error(const Plain(7), other)),
    ]);
  } catch (e, st) {
    print('$e ${identical(st, given)}');
  }
  try {
    await (
      Future<void>.error(const Plain(8), given),
      Future<int>.value(1),
    ).wait;
  } on ParallelWaitError<(void, int?), (AsyncError?, AsyncError?)> catch (e) {
    print('${e.errors.$1?.error} ${identical(e.errors.$1?.stackTrace, given)}'
        ' ${e.values.$2}');
  }
  final completer = Completer<void>();
  scheduleMicrotask(() => completer.completeError(const Plain(9), given));
  try {
    await completer.future.timeout(const Duration(seconds: 5));
  } catch (e, st) {
    print('$e ${identical(st, given)}');
  }

  // Zones see the same error and the same trace.
  final done = Completer<void>();
  runZonedGuarded(() async {
    await pass(() => Future<void>.error(const Plain(10), given));
  }, (e, st) {
    print('zone: $e ${identical(st, given)}');
    done.complete();
  });
  await done.future;
  await runZoned(() async {
    try {
      await pass(() => Future<void>.error(const Plain(11)));
    } catch (e, st) {
      print('$e ${identical(st, given)}');
    }
  }, zoneSpecification: ZoneSpecification(errorCallback: (_, __, ___, e, st) {
    print('callback: $e');
    return AsyncError(e, given);
  }));
}
