// The controller of an `async*` function: a cancelled subscription ends the body
// at its next `yield`, a paused one stops it there, and an error of the body
// reaches the subscription, or the future of `cancel` after a cancellation.
import 'dart:async';

final log = <String>[];

Stream<int> numbers(String name, int n) async* {
  log.add('$name starts');
  try {
    for (var i = 0; i < n; i++) {
      log.add('$name yields $i');
      yield i;
    }
    log.add('$name reaches its end');
  } finally {
    log.add('$name finally');
  }
}

Stream<int> cleanup(String name, {bool fail = false}) async* {
  try {
    yield 1;
    yield 2;
  } finally {
    log.add('$name cleans');
    await null;
    log.add('$name cleaned');
    if (fail) throw StateError('$name in finally');
  }
}

Stream<int> fails(String name, int after) async* {
  for (var i = 0; i < after; i++) {
    yield i;
  }
  throw ArgumentError('$name fails');
}

Stream<int> nested(String name) async* {
  yield 10;
  yield* numbers('$name inner', 3);
  yield 20;
}

Stream<int> recovers(String name) async* {
  try {
    yield* fails(name, 1);
  } catch (e) {
    log.add('$name never catches');
  }
  yield 99;
}

Stream<int> waiting(String name, Future<void> gate) async* {
  try {
    yield 1;
    log.add('$name waits');
    await gate;
    log.add('$name after the wait');
    yield 2;
    log.add('$name never here');
  } finally {
    log.add('$name finally');
  }
}

Future<void> turns([int n = 20]) async {
  for (var i = 0; i < n; i++) {
    await null;
  }
}

Future<void> section(String title, Future<void> Function() body) async {
  log.clear();
  await body();
  print('== $title');
  log.forEach(print);
}

StreamSubscription<int> listen(Stream<int> s, String name) => s.listen(
      (e) => log.add('$name got $e'),
      onError: (Object e, StackTrace _) => log.add('$name error ${e.runtimeType}: $e'),
      onDone: () => log.add('$name done'),
    );

Future<void> main() async {
  await section('not listened', () async {
    numbers('a', 1);
    await turns();
  });

  await section('cancelled by the listener', () async {
    late StreamSubscription<int> sub;
    sub = numbers('a', 5).listen((e) {
      log.add('got $e');
      if (e == 1) sub.cancel().then((_) => log.add('cancelled'));
    }, onDone: () => log.add('done'));
    await turns();
  });

  await section('cancelled at once', () async {
    final sub = listen(numbers('a', 2), 'a');
    await sub.cancel();
    log.add('cancelled');
    await turns();
  });

  await section('cancelled after the end', () async {
    final sub = listen(numbers('a', 1), 'a');
    await turns();
    await sub.cancel();
    log.add('cancelled');
  });

  await section('first and take', () async {
    log.add('first ${await numbers('a', 3).first}');
    log.add('take ${await numbers('b', 3).take(2).toList()}');
    log.add('none ${await numbers('c', 3).take(0).toList()}');
  });

  await section('break and return in await for', () async {
    await for (final e in numbers('a', 3)) {
      log.add('got $e');
      if (e == 1) break;
    }
    Future<int> find() async {
      await for (final e in numbers('b', 3)) {
        if (e == 1) return e * 10;
      }
      return -1;
    }

    log.add('found ${await find()}');
  });

  await section('cancel waits for the finally', () async {
    final sub = listen(cleanup('a'), 'a');
    await turns(3);
    await sub.cancel();
    log.add('cancelled');
  });

  await section('error in the finally of a cancelled body', () async {
    final sub = listen(cleanup('a', fail: true), 'a');
    await turns(3);
    try {
      await sub.cancel();
      log.add('no error');
    } on StateError catch (e) {
      log.add('cancel: ${e.message}');
    }
    await turns();
  });

  await section('error in the finally at the end', () async {
    listen(cleanup('a', fail: true), 'a');
    await turns(40);
  });

  await section('paused', () async {
    final sub = listen(numbers('a', 4), 'a');
    await turns(3);
    sub.pause();
    log.add('pause');
    await turns();
    sub.pause();
    sub.resume();
    log.add('still paused ${sub.isPaused}');
    await turns();
    sub.resume();
    log.add('resume');
    await turns();
  });

  await section('paused until a future', () async {
    final gate = Completer<void>();
    final sub = numbers('a', 2).listen(null);
    sub.onData((e) {
      log.add('got $e');
      if (e == 0) sub.pause(gate.future);
    });
    sub.onDone(() => log.add('done'));
    await turns();
    log.add('open');
    gate.complete();
    await turns();
  });

  await section('cancelled while paused', () async {
    final sub = listen(numbers('a', 6), 'a');
    await turns(3);
    sub.pause();
    await turns();
    await sub.cancel();
    log.add('cancelled');
    await turns();
  });

  await section('errors', () async {
    listen(fails('a', 2), 'a');
    await turns();
    listen(fails('b', 0), 'b');
    await turns();
    try {
      await for (final e in fails('c', 1)) {
        log.add('got $e');
      }
    } on ArgumentError catch (e) {
      log.add('caught ${e.message}');
    }
    fails('d', 1).listen((e) => log.add('d got $e'),
        onError: (Object e) => log.add('d error'),
        onDone: () => log.add('d done'),
        cancelOnError: true);
    await turns();
  });

  await section('yield* of a generator', () async {
    listen(nested('a'), 'a');
    await turns(40);
    log.add('take ${await nested('b').take(2).toList()}');
    await turns();
    listen(recovers('c'), 'c');
    await turns();
  });

  await section('yield* paused', () async {
    final sub = listen(nested('a'), 'a');
    await turns(3);
    sub.pause();
    log.add('pause');
    await turns();
    sub.resume();
    log.add('resume');
    await turns(40);
  });

  await section('cancelled in an await', () async {
    final gate = Completer<void>();
    final sub = listen(waiting('a', gate.future), 'a');
    await turns();
    final cancelled = sub.cancel().then((_) => log.add('cancelled'));
    await turns();
    log.add('open');
    gate.complete();
    await cancelled;
  });
}
