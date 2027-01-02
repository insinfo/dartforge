// diverge-ddc: `dart:js_interop` only exists on the web; the reference is the DDC.
// prod-follows-dart2js: DDC writes a property of its own in the object, which refuses it (UP215).
// A future that ends with an object of JavaScript that takes no new property:
// the `await` gives the object and the trace, and the function goes on.
import 'dart:async';
import 'dart:js_interop';

@JS('eval')
external JSAny? evaluate(String source);

final given = StackTrace.fromString('the given trace');

Future<void> pass(Future<void> Function() f) async {
  await f();
}

/// Whether a function goes on after an `await` that fails with [o]. In the DDC it
/// does not when [o] refuses a property: the error of that is not caught, and
/// outside a zone it ends the program.
Future<bool> goesOn(Object o) {
  final done = Completer<bool>();
  runZonedGuarded(() async {
    try {
      await Future<void>.error(o, given);
    } catch (_) {
      done.complete(true);
    }
  }, (_, __) => done.complete(false));
  return done.future;
}

Future<void> main() async {
  for (final (name, code) in [
    ('proxy', '(new Proxy({}, {set() { throw new Error("refused"); }}))'),
    ('frozen', 'Object.freeze({})'),
    ('sealed', 'Object.seal({})'),
    ('plain', '({})'),
  ]) {
    final Object o = evaluate(code)!;
    if (!await goesOn(o)) {
      print('$name refused');
      continue;
    }
    Future<void> fail() => Future<void>.error(o, given);
    for (final f in [fail, () => pass(fail), () => pass(() => pass(fail))]) {
      try {
        await f();
        print('$name no error');
      } catch (e, st) {
        print('$name ${identical(e, o)} ${identical(st, given)}');
      }
    }
    await pass(fail).catchError((Object e, StackTrace st) {
      print('$name catchError ${identical(e, o)} ${identical(st, given)}');
    });
  }
  print('end');
}
