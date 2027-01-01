// The traces that Dart sees, through 0, 1, 2 and 5 `async` functions, and the errors that cross to JavaScript and back.
import 'dart:async';
import 'dart:js_interop';

@JS('eval')
external JSAny? evaluate(String source);
@JS('describe')
external String describe(JSAny? error);

class Plain implements Exception {
  @override
  String toString() => 'Plain';
}

class Coded extends Error {
  @override
  String toString() => 'Coded';
}

final given = StackTrace.fromString('the given trace');
Object kinds(int k) => switch (k) { 0 => Plain(), 1 => Coded(), _ => 'text' };
const names = ['exception', 'error', 'text'];

@pragma('dart2js:noInline')
Never thrower(Object o) => throw o;

Future<void> pass(int n, Future<void> Function() f) async {
  if (n == 1) {
    await f();
  } else {
    await pass(n - 1, f);
  }
}

String trace(Object? st) {
  if (st == null) return 'none';
  final text = '$st';
  if (text == 'the given trace') return 'given';
  if (text.isEmpty) return 'empty';
  return text.contains('thrower') ? 'of the throw' : 'other';
}

String own(Object e) => e is Error ? ' own ${trace(e.stackTrace)}' : '';

final sources = <String, Future<void> Function(Object)>{
  'sync throw in async': (o) async => thrower(o),
  'throw after await': (o) async {
    await null;
    thrower(o);
  },
  'Future(() => throw)': (o) => Future<void>(() => thrower(o)),
  'Future.sync': (o) => Future<void>.sync(() => thrower(o)),
  'then': (o) => Future<void>.value().then((_) => thrower(o)),
  'Future.error': (o) => Future<void>.error(o),
  'Future.error given': (o) => Future<void>.error(o, given),
  'completeError': (o) {
    final c = Completer<void>();
    Timer.run(() => c.completeError(o));
    return c.future;
  },
  'completeError given': (o) {
    final c = Completer<void>.sync();
    Timer.run(() => c.completeError(o, given));
    return c.future;
  },
  'completeError caught': (o) {
    final c = Completer<void>();
    try {
      thrower(o);
    } catch (e, st) {
      c.completeError(e, st);
    }
    return c.future;
  },
  'thrown, completeError': (o) {
    final c = Completer<void>();
    try {
      thrower(o);
    } catch (e) {
      c.completeError(e);
    }
    return c.future;
  },
  'throwWithStackTrace': (o) async => Error.throwWithStackTrace(o, given),
  'stream': (o) => Stream<void>.error(o, given).drain<void>(),
  'stream throw': (o) => (() async* {
        yield 1;
        thrower(o);
      })()
          .drain<void>(),
  'rethrow': (o) async {
    try {
      thrower(o);
    } catch (e) {
      await null;
      rethrow;
    }
  },
  'new trace': (o) async {
    try {
      await Future<void>.error(o);
    } catch (e) {
      Error.throwWithStackTrace(e, given);
    }
  },
  'throw again': (o) async {
    try {
      await Future<void>.error(o, given);
    } catch (e) {
      thrower(e);
    }
  },
};

Future<void> main() async {
  evaluate(
      '''globalThis.describe = (e) => [e instanceof Error, typeof e, Object.prototype.toString.call(e), e && e.message, typeof (e && e.stack), /thrower/.test(e && e.stack) ? 'of the throw' : /the given trace/.test(e && e.stack) ? 'given' : e && e.stack === '' ? 'empty' : 'other'].join(' | ')''');
  for (final MapEntry(key: name, value: source) in sources.entries) {
    for (var k = 0; k < 3; k++) {
      for (final n in [0, 1, 2, 5]) {
        final o = kinds(k);
        Future<void> run() => n == 0 ? source(o) : pass(n, () => source(o));
        final line = '$name, ${names[k]}, $n:';
        try {
          await run();
        } catch (e, st) {
          print('$line catch ${identical(e, o)} ${trace(st)}${own(e)}');
        }
        final p = kinds(k);
        Future<void> again() => n == 0 ? source(p) : pass(n, () => source(p));
        await again().catchError((Object e, StackTrace st) {
          print('$line catchError ${identical(e, p)} ${trace(st)}${own(e)}');
        });
        final q = kinds(k);
        final done = Completer<void>();
        runZonedGuarded(() {
          n == 0 ? source(q) : pass(n, () => source(q));
        }, (e, st) {
          print('$line zone ${identical(e, q)} ${trace(st)}${own(e)}');
          done.complete();
        });
        await done.future;
        if (n == 0 || n == 2) {
          final r = kinds(k);
          final promise = (n == 0 ? source(r) : pass(n, () => source(r))).toJS;
          final reasons = evaluate(
                  '((p) => p.then(() => 0, (e) => { globalThis.reason = e; return describe(e); }))')
              as JSFunction;
          final text = await (reasons.callAsFunction(null, promise)
                  as JSPromise<JSString>)
              .toDart;
          print('$line promise ${text.toDart}');
          try {
            await promise.toDart;
          } catch (e, st) {
            print(
                '$line back ${identical(e, r)} ${e is JSObject ? describe(e as JSAny) : e.runtimeType == r.runtimeType} ${trace(st)}');
          }
        }
      }
    }
  }
  // Errors of JavaScript.
  final made = {
    'Error':
        "globalThis.last = (function thrower() { return new Error('js'); })()",
    'TypeError':
        "globalThis.last = (function thrower() { return new TypeError('js type'); })()",
    'object': 'globalThis.last = {message: "plain object", thrower: 1}',
    'text': 'globalThis.last = "js text"',
  };
  for (final MapEntry(key: name, value: code) in made.entries) {
    for (final n in [0, 1, 2, 5]) {
      for (final (kind, source) in [
        (
          'throw',
          () async {
            evaluate('(() => { throw $code; })()');
          }
        ),
        (
          'rejection',
          () async {
            await (evaluate('Promise.reject($code)') as JSPromise).toDart;
          }
        ),
      ]) {
        try {
          await (n == 0 ? source() : pass(n, source));
        } catch (e, st) {
          final same = evaluate('((e) => e === globalThis.last)') as JSFunction;
          final type = e is Error ? 'Error of Dart' : 'not';
          String js = '';
          try {
            js =
                '${(same.callAsFunction(null, e as JSAny) as JSBoolean).toDart} ${describe(e as JSAny)}';
          } catch (_) {
            js = 'not js';
          }
          print('js $name $kind $n: $type $e $js ${trace(st)}${own(e)}');
        }
        final done = Completer<void>();
        runZonedGuarded(() {
          n == 0 ? source() : pass(n, source);
        }, (e, st) {
          final same = evaluate('((e) => e === globalThis.last)') as JSFunction;
          var js = 'not js';
          try {
            js =
                '${(same.callAsFunction(null, e as JSAny) as JSBoolean).toDart}';
          } catch (_) {}
          print('js $name $kind $n: zone $e $js ${trace(st)}${own(e)}');
          done.complete();
        });
        await done.future;
      }
    }
  }
  // Objects of JavaScript that refuse a new property.
  for (final code in [
    '(new Proxy({}, {set() { throw new Error("refused"); }}))',
    'Object.freeze({})',
  ]) {
    for (final n in [1, 2]) {
      final Object o = evaluate(code)!;
      try {
        await pass(n, () => Future<void>.error(o, given));
      } catch (e, st) {
        print('refuses, $n: ${identical(e, o)} ${trace(st)}');
      }
    }
  }
}
