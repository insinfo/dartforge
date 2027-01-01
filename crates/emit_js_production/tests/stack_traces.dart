// The frames of each kind of stack trace (`stack_traces.rs`).
import 'dart:async';
import 'dart:js_interop';

@JS('eval')
external JSAny? evaluate(String source);

class Plain implements Exception {}

/// The frames of a trace; above 50, where the frames around the program are
/// also in it, only `many`.
Object frames(Object? trace) {
  final n = RegExp(r'^\s+at ', multiLine: true).allMatches('$trace').length;
  return n > 50 ? 'many' : n;
}

@pragma('dart2js:noInline')
int deep(int n, void Function() f) {
  if (n == 0) {
    f();
    return 0;
  }
  return deep(n - 1, f) + 1;
}

int endless(int n) => endless(n + 1) + 1;

void show(int depth) {
  void run(String name, void Function() f) {
    try {
      deep(depth, f);
      print('$name: no error');
    } catch (e, st) {
      final own = e is Error
          ? '${frames(e.stackTrace)} ${'${e.stackTrace}' == '$st'}'
          : '';
      print('$name: ${e.runtimeType} ${frames(st)} $own');
    }
  }

  print('depth $depth, limit ${evaluate('String(Error.stackTraceLimit)')}');
  run('exception', () => throw Plain());
  run('error', () => throw StateError('e'));
  run('text', () => throw 'text');
  run('from the SDK', () => <int>[].first);
  run('parse', () => int.parse('x'));
  run('javascript', () => evaluate('throw new Error("e")'));
  run('overflow', () => endless(0));
  StackTrace? current;
  deep(depth, () => current = StackTrace.current);
  print('current: ${frames(current)}');
  StackTrace? first;
  try {
    try {
      deep(depth, () => throw StateError('again'));
    } catch (e, st) {
      first = st;
      rethrow;
    }
  } catch (e, st) {
    print('rethrow: ${frames(st)} ${'$st' == '$first'}');
  }
  for (final error in <Object>[StateError('new'), Plain(), 'text']) {
    try {
      deep(depth, () => Error.throwWithStackTrace(error, first!));
    } catch (e, st) {
      print('throwWithStackTrace: ${identical(e, error)} ${frames(st)} '
          '${'$st' == '$first'} ${e is Error ? '${e.stackTrace}' == '$first' : ''}');
    }
    try {
      deep(
          depth,
          () => Error.throwWithStackTrace(
              error, StackTrace.fromString('a text')));
    } catch (e, st) {
      print(
          '  another: $st ${e is Error ? '${e.stackTrace}' == '$first' : ''}');
    }
  }
}

Future<void> main() async {
  if (evaluate('globalThis.uncaught') != null) {
    deep(30, () => throw StateError('the last one'));
  }
  show(30);
  show(200);
  for (final limit in ['4', '0', '50', 'Infinity', '"text"', 'undefined']) {
    evaluate('Error.stackTraceLimit = $limit');
    show(100);
  }
  evaluate('delete Error.stackTraceLimit');
  show(30);
  evaluate('Error.stackTraceLimit = 7');
  Future<void> later() async {
    await null;
    deep(30, () => throw StateError('later'));
  }

  try {
    await later();
  } catch (e, st) {
    print('later: ${frames(st)}');
  }
  final done = Completer<void>();
  runZonedGuarded(() => Timer.run(() => deep(30, () => throw Plain())),
      (e, st) {
    print('zone: ${frames(st)}');
    done.complete();
  });
  await done.future;
}
