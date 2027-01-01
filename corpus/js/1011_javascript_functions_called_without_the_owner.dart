// diverge-ddc: the DDC gives the owner of the field to the function as `this`, and the VM has no `dart:js_interop`.
// prod-follows-dart2js: the official tools differ in who is `this`.
// JS211: a function of JavaScript that a field, a list, a record or a library
// of Dart holds is called without an owner: its `this` is undefined, whatever
// the form of the call, and after the inlining of the code around it.
@JS()
library owner;

import 'dart:js_interop';

@JS('Function')
external JSFunction make(String parameters, String body);

const who = '"use strict"; return this === undefined ? "none" : "owner";';
final Object raw = make('a', who);
final f0 = raw as String Function();
final f1 = raw as String Function(int);

class H {
  final String Function() f;
  final String Function(int) g;
  String Function()? maybe;
  final Function any;
  final dynamic free;
  late final String Function() later = f0;
  H(this.f, this.g, this.any, this.free) : maybe = f;

  String Function() get read => f;
  String Function() get virtual => f;
  String bare() => f();
  String twice() => f() + f();
  String withThis() => this.f();
  String called() => f.call();
  String calledInParentheses() => (this.f).call();
  String inParentheses() => (f)();
  String argument() => g(1);
  Future<String> awaited() async => g(await later_(1));
  Future<String> awaitedOwner() async => (await ready(this)).f();
  Future<String> awaitedBoth() async => (await ready(this)).g(await later_(1));
  Future<String> awaitedParentheses() async => ((await ready(this)).f)();
  String picked() => pick(f)();
}

class K extends H {
  K(super.f, super.g, super.any, super.free);
  @override
  String Function() get virtual => super.virtual;
}

class U {
  static String stored(H h) {
    final v = h.f;
    return v();
  }

  static String Function() of(H h) => h.f;
  static String call_(String Function() f) => f();
  static String Function()? last;
}

String Function()? top;

@pragma('dart2js:prefer-inline')
F pick<F>(F x) => (x);

Future<int> later_(int x) async => x;
Future<H> ready(H h) async => h;

Future<void> check(String label, Object? Function() body) async {
  Object? result;
  try {
    result = body();
    if (result is Future) result = await result;
  } catch (e) {
    result = 'throws';
  }
  print('$label: $result');
}

Future<void> main() async {
  for (final h in [H(f0, f1, f0, f0), K(f0, f1, f1, f1)]) {
    await check('field', () => h.f());
    await check('field with an argument', () => h.g(1));
    await check('parentheses', () => (h.f)());
    await check('two parentheses', () => ((h.g))(1));
    await check('call', () => h.f.call());
    await check('parentheses and call', () => (h.f).call());
    await check('nullable', () => h.maybe!());
    await check('null aware', () => h.maybe?.call());
    await check('Function', () => h is K ? h.any(1) : h.any());
    await check('dynamic', () => h is K ? h.free(1) : h.free());
    await check('dynamic owner', () => (h as dynamic).f());
    await check('late', () => h.later());
    await check('getter', () => h.read());
    await check('virtual getter', () => h.virtual());
    await check('bare', h.bare);
    await check('twice', h.twice);
    await check('this', h.withThis);
    await check('this, call', h.called);
    await check('this, parentheses and call', h.calledInParentheses);
    await check('this, parentheses', h.inParentheses);
    await check('this, argument', h.argument);
    await check('await', h.awaited);
    await check('await in the owner', h.awaitedOwner);
    await check('await in both', h.awaitedBoth);
    await check('await in parentheses', h.awaitedParentheses);
    await check('picked', h.picked);
    await check('stored', () => U.stored(h));
    await check('result', () => U.of(h)());
    await check('parameter', () => U.call_(h.f));
    await check('conditional', () => (h is K ? h.f : h.read)());
    await check('list', () => [h.f][0]());
    await check('map', () => {'a': h.f}['a']!());
    await check('record', () => (1, f: h.f).f());
    await check('positional record', () => (h.f, 1).$1());
    U.last = top = h.f;
    await check('static', () => U.last!());
    await check('library', () => top!());
    await check('iterable', () => [1].map(h.g).first);
    await check('cascade', () => (h..f()).f());
  }
}
