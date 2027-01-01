// diverge-ddc: `dart:js_interop` only exists on the web; the reference is the DDC.
// prod-follows-dart2js: DDC writes a property of its own in the object, which refuses it.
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

Future<void> main() async {
  for (final (name, code) in [
    ('proxy', '(new Proxy({}, {set() { throw new Error("refused"); }}))'),
    ('frozen', 'Object.freeze({})'),
    ('sealed', 'Object.seal({})'),
    ('plain', '({})'),
  ]) {
    final Object o = evaluate(code)!;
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
