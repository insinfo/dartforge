// The stack trace beside a `finally`: jumps out of nested ones, an error of the
// `finally` itself, `Future.whenComplete`, zones, `sync*` and `yield*`.
import 'dart:async';

final error = StateError('x');
final other = ArgumentError('y');
final trace = StackTrace.fromString('trace');
final second = StackTrace.fromString('second');

Never fail([Object? e, StackTrace? s]) =>
    Error.throwWithStackTrace(e ?? error, s ?? trace);

void show(String name, Object e, StackTrace s) {
  final value = identical(e, error) ? 'error' : (identical(e, other) ? 'other' : '$e');
  final from = identical(s, trace) ? 'trace' : (identical(s, second) ? 'second' : 'none');
  print('$name $value $from');
}

void check(String name, void Function() run) {
  try {
    run();
    print('$name no error');
  } catch (e, s) {
    show(name, e, s);
  }
}

Future<void> wait(String name, FutureOr<void> Function() run) async {
  try {
    await run();
    print('$name no error');
  } catch (e, s) {
    show(name, e, s);
  }
}

int jumps(int n) {
  var total = 0;
  outer:
  for (var i = 0; i < 4; i++) {
    try {
      try {
        if (i == n) fail();
        if (i == 1) continue;
        total += i;
      } finally {
        total += 10;
        if (n == 9 && i == 2) break outer;
      }
    } on StateError {
      total += 100;
      continue outer;
    } finally {
      total += 1000;
    }
  }
  return total;
}

int returns(bool raise) {
  try {
    try {
      if (raise) fail();
      return 1;
    } finally {
      try {
        fail(other, second);
      } on ArgumentError {
        // The pending `return` or error goes on.
      }
    }
  } finally {
    [for (var i = 0; i < 1000; i++) Object()].length;
  }
}

double number(bool raise) {
  try {
    if (raise) throw 1.5;
    return 2.5;
  } finally {
    if (!raise) print('number');
  }
}

Iterable<int> numbers() sync* {
  try {
    yield 1;
    fail();
  } finally {
    yield 2;
  }
}

Iterable<int> delegates() sync* {
  try {
    yield* numbers();
  } finally {
    yield* [3];
  }
}

Stream<int> source() async* {
  yield 1;
  fail();
}

Stream<int> cleans() async* {
  try {
    yield* source();
  } finally {
    await null;
  }
}

class Resource {
  Resource(bool raise) {
    try {
      if (raise) fail();
    } finally {
      closed++;
    }
  }
  static int closed = 0;
}

Future<void> main() async {
  print([jumps(0), jumps(1), jumps(3), jumps(9)]);
  print(returns(false));
  check('return', () => returns(true));
  print(number(false));
  check('number', () => number(true));
  check('finally throws', () {
    try {
      fail();
    } finally {
      fail(other, second);
    }
  });
  check('catch throws', () {
    try {
      fail();
    } catch (_) {
      fail(other, second);
    } finally {
      [Object()].length;
    }
  });
  check('constructor', () => Resource(true));
  Resource(false);
  print(Resource.closed);
  final seen = <int>[];
  check('sync*', () => delegates().forEach(seen.add));
  print(seen);
  await wait('yield*', () => cleans().drain<void>());
  await wait('whenComplete', () => Future<void>.error(error, trace).whenComplete(() {}));
  await wait('whenComplete waits',
      () => Future<void>.error(error, trace).whenComplete(() => Future.value()));
  await wait('whenComplete throws',
      () => Future<void>.error(error, trace).whenComplete(() => fail(other, second)));
  await wait('finally of a future', () async {
    try {
      await Future<void>.delayed(Duration.zero, () => fail());
    } finally {
      await Future<void>.delayed(Duration.zero);
    }
  });
  final done = Completer<void>();
  runZonedGuarded(() async {
    try {
      await Future<void>.error(error, trace);
    } finally {
      await null;
    }
  }, (e, s) {
    show('zone', e, s);
    done.complete();
  });
  await done.future;
  await runZoned(() => wait('zone callback', () async {
    try {
      fail();
    } finally {
      scheduleMicrotask(() {});
      await null;
    }
  }), zoneSpecification: ZoneSpecification(errorCallback: (self, parent, zone, e, s) {
    show('errorCallback', e, s ?? StackTrace.empty);
    return null;
  }));
}
