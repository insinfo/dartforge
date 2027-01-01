// The time to throw and catch: an exception of Dart, an error of JavaScript, and `rethrow`. Least time of the batches, in ns.
import 'dart:async';
import 'dart:js_interop';

@JS('eval')
external JSAny? evaluate(String source);
@JS('performance.now')
external double now();

int sink = 0;
int calls = 0;

class Plain implements Exception {
  const Plain(this.code);
  final int code;
}

@pragma('dart2js:noInline')
@pragma('vm:never-inline')
void raise(int i) {
  if (i >= 0) throw Plain(i);
  calls++;
}

@pragma('dart2js:noInline')
void raiseError(int i) {
  if (i >= 0) throw StateError('no element');
  calls++;
}

@pragma('dart2js:noInline')
void raiseText(int i) {
  if (i >= 0) throw 'text';
  calls++;
}

@pragma('dart2js:noInline')
void again(int i) {
  try {
    raise(i);
  } catch (_) {
    calls++;
    rethrow;
  }
}

@pragma('dart2js:noInline')
void nothing(int i) {
  if (i < 0) throw Plain(i);
  calls++;
}

final parse = int.parse;

void measure(String name, void Function(int) f, [int n = 2000]) {
  var best = double.infinity;
  for (var round = 0; round < 40; round++) {
    final start = now();
    for (var i = 0; i < n; i++) {
      f(i);
    }
    final time = (now() - start) * 1e6 / n;
    if (round >= 8 && time < best) best = time;
  }
  print('$name(RunTime): ${best.toStringAsFixed(1)} ns.');
}

void Function(int) javascript(String source) {
  final f = evaluate(source) as JSFunction;
  return (i) {
    try {
      f.callAsFunction();
    } catch (e) {
      if (e is Error) sink++;
    }
  };
}

Future<void> main() async {
  measure('try_without_throw', (i) {
    try {
      nothing(i);
    } catch (e) {
      sink++;
    }
  }, 200000);
  measure('dart_exception', (i) {
    try {
      raise(i);
    } catch (e) {
      sink += (e as Plain).code;
    }
  });
  measure('dart_exception_on', (i) {
    try {
      raise(i);
    } on FormatException {
      sink--;
    } on Plain catch (e) {
      sink += e.code;
    }
  });
  measure('dart_error', (i) {
    try {
      raiseError(i);
    } on StateError {
      sink++;
    }
  });
  measure('dart_text', (i) {
    try {
      raiseText(i);
    } catch (e) {
      if (e is String) sink++;
    }
  });
  measure('dart_with_trace', (i) {
    try {
      raise(i);
    } catch (e, st) {
      if (identical(e, st)) sink++;
    }
  });
  measure('int_parse', (i) {
    try {
      sink += parse('x');
    } on FormatException {
      sink++;
    }
  });
  measure('dart_rethrow', (i) {
    try {
      again(i);
    } catch (e) {
      sink += (e as Plain).code;
    }
  });
  measure('js_null_member', javascript('(() => ((o) => o.x)(null))'));
  measure('js_missing_method', javascript('(() => ((o) => o.f())({}))'));
  measure('js_type_error', javascript('(() => { throw new TypeError("t"); })'));
  measure('js_range_error', javascript('(() => { throw new RangeError("r"); })'));
  measure('js_error', javascript('(() => { throw new Error("e"); })'));
  final failing = evaluate('(() => ((o) => o.x)(null))') as JSFunction;
  measure('js_rethrow', (i) {
    try {
      try {
        failing.callAsFunction();
      } catch (e) {
        sink++;
        rethrow;
      }
    } catch (e) {
      sink++;
    }
  });
  // An `async` body that throws.
  Future<void> later(int i) async => raise(i);
  var best = double.infinity;
  for (var round = 0; round < 40; round++) {
    final start = now();
    for (var i = 0; i < 1000; i++) {
      try {
        await later(i);
      } catch (e) {
        sink++;
      }
    }
    final time = (now() - start) * 1e6 / 1000;
    if (round >= 8 && time < best) best = time;
  }
  print('async_throw(RunTime): ${best.toStringAsFixed(1)} ns.');
  print(sink > 0 ? '@@DONE' : '@@BAD');
}
