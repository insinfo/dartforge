// A call through a getter whose arguments are not simple: who is `this`, and
// when the getter is read. An external getter of `package:js` is called on its
// object (JS187); a getter of a Dart class is read after the arguments (JS198),
// and before an `await` among them (JS205).
@JS()
library later;

import 'package:js/js.dart';

@JS()
external void eval(String code);

@JS()
class Bar {
  external Function get member;
  external dynamic get any;
  external String Function(Object?) get typed;
  external String Function(Object?)? get maybe;
  external static Function get stat;
  external static String Function(Object?) get typedStatic;
}

@JS()
external Bar get bar;

@JS()
@staticInterop
class Static {}

extension on Static {
  external Function get member;
  external String Function(Object?) get typed;
}

@JS('bar')
external Static get static_;
@JS('bar')
external dynamic get untyped;
@JS('bar.member')
external Function get top;
@JS('bar.typed')
external String Function(Object?) get typedTop;

@JS('note')
external void note(String text);
@JS('taken')
external String taken();

T arg<T>(T value) {
  note('arg');
  return value;
}

Future<T> later<T>(T value) async {
  note('await');
  return value;
}

class Callable {
  String call<T>([Object? x]) => 'callable<$T>($x)';
}

// Getters of Dart: functions of JavaScript, functions of Dart, and objects
// with a `call` method.
class Holder {
  Function get member {
    note('get');
    return bar.member;
  }

  String Function(Object?) get typed {
    note('get');
    return (x) => 'closure($x)';
  }

  Callable get callable {
    note('get');
    return Callable();
  }

  dynamic get any {
    note('get');
    return Callable();
  }
}

Future<void> check(String label, Object? Function() body) async {
  Object? result;
  try {
    result = body();
    if (result is Future) result = await result;
  } catch (error) {
    result = error is NoSuchMethodError
        ? 'NoSuchMethodError'
        : error is TypeError
            ? 'TypeError'
            : 'other';
  }
  print('$label: $result [${taken()}]');
}

void main() async {
  eval(r'''
    globalThis.bar = {};
    let notes = [];
    globalThis.note = (x) => { notes.push(x); };
    globalThis.taken = () => { const r = notes.join(' '); notes = []; return r; };
    const own = (o, names, who) => {
      for (const name of names)
        Object.defineProperty(o, name, {get() {
          notes.push('get');
          return function(...a) { return `${this === o ? who : 'lost'}(${a})`; };
        }});
    };
    own(bar, ['member', 'any', 'typed', 'maybe'], 'this');
    globalThis.Bar = function() {};
    own(Bar, ['stat', 'typedStatic'], 'Bar');
  ''');
  taken();

  await check('member', () => bar.member(arg(1)));
  await check('dynamic', () => bar.any(arg(1), arg(2)));
  await check('typed', () => bar.typed(arg(1)));
  await check('null check', () => bar.maybe!(arg(1)));
  await check('parentheses', () => (bar.member)(arg(1)));
  await check('typed parentheses', () => (bar.typed)(arg(1)));
  await check('call', () => bar.member.call(arg(1)));
  await check('typed call', () => bar.typed.call(arg(1)));
  await check('static', () => Bar.stat(arg(1)));
  await check('typed static', () => Bar.typedStatic(arg(1)));
  await check('extension', () => static_.member(arg(1)));
  await check('typed extension', () => static_.typed(arg(1)));
  await check('dynamic receiver', () => untyped.member(arg(1)));
  await check('top level', () => top(arg(1)));
  await check('typed top level', () => typedTop(arg(1)));
  await check('type argument', () => bar.member<int>(arg(1)));
  await check('null aware', () {
    Bar? n = bar;
    return n?.member(arg(1));
  });
  await check('chain', () {
    Bar? n = bar;
    return n?.typed(arg(1)).length;
  });

  await check('await member', () async => bar.member(await later(1)));
  await check('await dynamic', () async => bar.any(await later(1), arg(2)));
  await check('await typed', () async => bar.typed(await later(1)));
  await check('await null check', () async => bar.maybe!(await later(1)));
  await check('await parentheses', () async => (bar.member)(await later(1)));
  await check('await call', () async => bar.typed.call(await later(1)));
  await check('await static', () async => Bar.stat(await later(1)));
  await check('await typed static', () async => Bar.typedStatic(await later(1)));
  await check('await extension', () async => static_.typed(await later(1)));
  await check('await dynamic receiver', () async => untyped.any(await later(1)));
  await check('await top level', () async => top(await later(1)));
  await check('await typed top level', () async => typedTop(await later(1)));
  await check('await type argument', () async => bar.member<int>(await later(1)));

  final h = Holder();
  dynamic d = h;
  await check('Dart member', () => h.member(arg(1)));
  await check('Dart typed', () => h.typed(arg(1)));
  await check('Dart callable', () => h.callable<int>(arg(1)));
  await check('Dart dynamic', () => h.any<int>(arg(1)));
  await check('Dart dynamic receiver', () => d.any<int>(arg(1)));
  await check('await Dart member', () async => h.member(await later(1)));
  await check('await Dart typed', () async => h.typed(await later(1)));
  await check('await Dart callable', () async => h.callable<int>(await later(1)));
  await check('await Dart dynamic', () async => h.any<int>(await later(1)));
}
