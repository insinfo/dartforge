// The stack trace given to `Error.throwWithStackTrace` goes through `finally`:
// nested ones, `rethrow`, an error that replaces another, `return` and `break`
// that discard it, and `sync*`. Each line: same error, same trace object.
final error = StateError('first');
final other = Object();
final original = StackTrace.fromString('same text');
final replacement = StackTrace.fromString('same text');

void check(String name, void Function() run, Object want, StackTrace trace) {
  try {
    run();
    print('$name missing error');
  } catch (e, s) {
    print('$name ${identical(e, want)} ${identical(s, trace)}');
  }
}

void nested() {
  try {
    try {
      Error.throwWithStackTrace(error, original);
    } on ArgumentError {
      throw 'wrong handler';
    } finally {
      try {
        Error.throwWithStackTrace(other, replacement);
      } catch (_) {}
    }
  } finally {
    final objects = List<Object>.generate(5000, (i) => Object());
    if (objects.isEmpty) throw 'empty';
  }
}

int suppressed() {
  try {
    Error.throwWithStackTrace(error, original);
  } finally {
    return 42;
  }
}

Iterable<int> inner() sync* {
  yield 1;
  Error.throwWithStackTrace(other, original);
}

Iterable<int> outer() sync* {
  try {
    yield* inner();
  } finally {
    yield 2;
  }
}

void main() {
  check('nested', nested, error, original);
  check('rethrow', () {
    try {
      Error.throwWithStackTrace(other, original);
    } catch (_) {
      rethrow;
    } finally {}
  }, other, original);
  check('replace', () {
    try {
      nested();
    } finally {
      Error.throwWithStackTrace(other, replacement);
    }
  }, other, replacement);
  check('same error', () {
    try {
      nested();
    } finally {
      Error.throwWithStackTrace(error, replacement);
    }
  }, error, replacement);
  print('return ${suppressed()}');
  check('break', () {
    while (true) {
      try {
        nested();
      } finally {
        break;
      }
    }
    Error.throwWithStackTrace(42, replacement);
  }, 42, replacement);
  check('sync* yield*', () {
    outer().toList();
  }, other, original);
}
