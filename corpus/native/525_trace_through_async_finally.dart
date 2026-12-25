// The same with `await` in the body or in the `finally`: the error and its
// trace are kept across the suspensions.
import 'dart:async';

final error = Object();
final trace = StackTrace.fromString('original');
final other = StateError('second');
final second = StackTrace.fromString('second');

Future<void> check(String name, Future<void> Function() run, Object want,
    StackTrace expected) async {
  try {
    await run();
    print('$name missing error');
  } catch (e, s) {
    print('$name ${identical(e, want)} ${identical(s, expected)}');
  }
}

Future<void> nested() async {
  try {
    try {
      await Future<int>.error(error, trace);
    } finally {
      await null;
      try {
        await Future<int>.error(other, second);
      } catch (_) {}
      await Future<void>.delayed(Duration.zero);
    }
  } finally {
    await null;
  }
}

Future<int> suppressed() async {
  try {
    await nested();
  } finally {
    await null;
    return 7;
  }
}

Future<void> main() async {
  await check('direct', () => Future<void>.error(error, trace), error, trace);
  await check('sync throw', () async {
    try {
      Error.throwWithStackTrace(error, trace);
    } finally {
      await null;
    }
  }, error, trace);
  await check('nested', nested, error, trace);
  await nested().catchError((Object e, StackTrace s) {
    print('catchError ${identical(e, error)} ${identical(s, trace)}');
  });
  await check('catch rethrow', () async {
    try {
      await nested();
    } on StateError {
      throw 'wrong handler';
    } catch (_) {
      await null;
      rethrow;
    } finally {
      await null;
    }
  }, error, trace);
  await check('replace', () async {
    try {
      await nested();
    } finally {
      await Future<void>.error(other, second);
    }
  }, other, second);
  print('return ${await suppressed()}');
  await check('break', () async {
    outer:
    for (var i = 0; i < 2; i++) {
      try {
        await nested();
      } finally {
        await null;
        if (i == 0) continue outer;
        break outer;
      }
    }
    Error.throwWithStackTrace(other, second);
  }, other, second);
}
