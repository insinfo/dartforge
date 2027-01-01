// A throw under a deep stack, and the parts of an `async` body that throws. Least time of the batches, in ns.
import 'dart:async';
import 'dart:js_interop';

@JS('performance.now')
external double now();

int sink = 0;

class Plain implements Exception {
  const Plain(this.code);
  final int code;
}

@pragma('dart2js:noInline')
void raise(int i) {
  if (i >= 0) throw Plain(i);
  sink++;
}

@pragma('dart2js:noInline')
void raiseError(int i) {
  if (i >= 0) throw StateError('no element');
  sink++;
}

void one(int i) {
  try {
    raise(i);
  } catch (e) {
    sink += (e as Plain).code;
  }
}

void error(int i) {
  try {
    raiseError(i);
  } on StateError {
    sink++;
  }
}

void trace(int i) {
  try {
    raise(i);
  } catch (e, st) {
    sink += st.toString().length;
  }
}

@pragma('dart2js:noInline')
int deep(int n, void Function() f) {
  if (n == 0) {
    f();
    return 0;
  }
  return deep(n - 1, f) + 1;
}

void loop(String name, void Function(int) f, int n) {
  var best = double.infinity;
  for (var round = 0; round < 30; round++) {
    final start = now();
    for (var i = 0; i < n; i++) {
      f(i);
    }
    final time = (now() - start) * 1e6 / n;
    if (round >= 6 && time < best) best = time;
  }
  print('$name(RunTime): ${best.toStringAsFixed(1)} ns.');
}

Future<void> later(String name, Future<void> Function(int) f) async {
  var best = double.infinity;
  for (var round = 0; round < 40; round++) {
    final start = now();
    for (var i = 0; i < 1000; i++) {
      await f(i);
    }
    final time = (now() - start) * 1e6 / 1000;
    if (round >= 8 && time < best) best = time;
  }
  print('$name(RunTime): ${best.toStringAsFixed(1)} ns.');
}

Future<void> nothing(int i) async {
  if (i < 0) sink++;
}

Future<void> throwing(int i) async => raise(i);

Future<void> throwingAfter(int i) async {
  await null;
  raise(i);
}

Future<void> guard(Future<void> Function(int) f, int i) async {
  try {
    await f(i);
  } catch (e) {
    sink++;
  }
}

Future<void> main() async {
  for (final depth in [0, 50, 200, 1000]) {
    deep(depth, () => loop('throw_$depth', one, depth == 1000 ? 300 : 1000));
    deep(depth, () => loop('error_$depth', error, depth == 1000 ? 300 : 1000));
    deep(depth, () => loop('trace_$depth', trace, 100));
  }
  // The scheduling alone, then the error alone, then a throw with it.
  await later('async_nothing', nothing);
  await later('async_guard_nothing', (i) => guard(nothing, i));
  await later('async_completer', (i) {
    final c = Completer<void>();
    scheduleMicrotask(c.complete);
    return c.future;
  });
  const plain = Plain(1);
  await later('async_future_error', (i) => guard((i) => Future<void>.error(plain, StackTrace.empty), i));
  await later('async_throw_caught_inside', (i) async => one(i));
  await later('async_throw', (i) => guard(throwing, i));
  await later('async_throw_after_await', (i) => guard(throwingAfter, i));
  print(sink > 0 ? '@@DONE' : '@@BAD');
}
