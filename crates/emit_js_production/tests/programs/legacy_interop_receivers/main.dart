// Who is `this` in a function of JavaScript called from Dart, with a simple
// argument and with an `await` in it. The member of an object of JavaScript is
// called on the object, also where the name alone stands for it; the function
// that a field, a list or a library of Dart holds has no `this` at all (JS215).
@JS()
library receivers;

import 'package:js/js.dart';

@JS('eval')
external dynamic eval(String code);
@JS()
external String taken();
@JS('aGlobal')
external O get global;

@JS()
@anonymous
class O {
  external Function get f;
  external String Function(int) get g;
  external dynamic get d;
  external String h(int x);
}

Future<int> later(int x) async {
  await null;
  return x;
}

extension on O {
  String own(int x) => g(x);
  Object? ownFunction(int x) => f(x);
  Object? ownDynamic(int x) => d(x);
  String ownThis(int x) => this.g(x);
  String ownMethod(int x) => h(x);
  Future<String> ownLater(int x) async => g(await later(x));
  Future<Object?> ownFunctionLater(int x) async => f(await later(x));
  Future<Object?> ownDynamicLater(int x) async => d(await later(x));
  Future<String> ownThisLater(int x) async => this.g(await later(x));
  Future<String> ownMethodLater(int x) async => h(await later(x));
}

@JS()
@staticInterop
class Static {}

extension on Static {
  external Function get f;
  external String Function(int) get g;
  Object? ownFunction(int x) => f(x);
  String own(int x) => g(x);
  Future<Object?> ownFunctionLater(int x) async => f(await later(x));
  Future<String> ownLater(int x) async => g(await later(x));
}

class Holder {
  static String Function(int)? last;
  final O o;
  final String Function(int) k;
  Function m;
  Holder(this.o)
      : k = o.g,
        m = o.h;
  String own(int x) => k(x);
  Future<String> ownLater(int x) async => k(await later(x));
  Object? ofField(int x) => o.g(x);
  Future<Object?> ofFieldLater(int x) async => o.g(await later(x));
}

class Holds {
  final Object f;
  Holds(this.f);
}

String Function(int)? top;
int made = 0;

Future<void> check(
    String label, Object? Function() now, Future<Object?> Function() after) async {
  final results = [];
  for (final body in [now, after]) {
    try {
      Object? r = body();
      if (r is Future) r = await r;
      results.add('$r [${taken()}]');
    } catch (error) {
      results.add('${error is TypeError ? 'TypeError' : 'other'} [${taken()}]');
    }
  }
  print('$label: ${results.join(' | ')}');
}

void main() async {
  final O o = eval(r'''(() => {
    'use strict';
    let notes = [];
    globalThis.taken = () => { const r = notes.join(' '); notes = []; return r; };
    const o = {};
    const f = function(x) {
      const who = this === undefined ? 'none' : this === o ? 'this' : this === globalThis ? 'global' : 'other';
      notes.push(who + x);
      return who + ' ' + x;
    };
    for (const name of ['f', 'g', 'd'])
      Object.defineProperty(o, name, {get() { notes.push('get'); return f; }});
    o.h = f;
    globalThis.aGlobal = o;
    return o;
  })()''');
  final O? maybe = o;
  final dynamic any = o;
  final Static static_ = any;
  final holder = Holder(o);
  final objects = [o];
  final functions = [o.g];
  Holder.last = top = o.g;
  O make() {
    made++;
    return o;
  }

  taken();
  await check('Function', () => o.f(1), () async => o.f(await later(1)));
  await check('typed', () => o.g(1), () async => o.g(await later(1)));
  await check('dynamic', () => o.d(1), () async => o.d(await later(1)));
  await check('method', () => o.h(1), () async => o.h(await later(1)));
  await check('dynamic receiver', () => any.g(1), () async => any.g(await later(1)));
  await check('dynamic method', () => any.h(1), () async => any.h(await later(1)));
  await check('parentheses', () => (o.f)(1), () async => (o.f)(await later(1)));
  await check('typed parentheses', () => (o.g)(1), () async => (o.g)(await later(1)));
  await check('call', () => o.g.call(1), () async => o.g.call(await later(1)));
  await check('null aware', () => maybe?.g(1), () async => maybe?.g(await later(1)));
  await check(
      'cascade',
      () => (o
            ..g(1)
            ..f(2)
            ..d(3)
            ..h(4)) ==
          o,
      () async =>
          (o
            ..g(await later(1))
            ..f(await later(2))
            ..d(await later(3))
            ..h(await later(4))) ==
          o);
  await check('of a call', () => make().g(1), () async => make().g(await later(1)));
  await check('Function of a call', () => make().f(1), () async => make().f(await later(1)));
  await check('method of a call', () => make().h(1), () async => make().h(await later(1)));
  await check('of an element', () => objects[0].g(1), () async => objects[0].g(await later(1)));
  await check('of a field', () => holder.o.g(1), () async => holder.o.g(await later(1)));
  await check('of a field of this', () => holder.ofField(1), () => holder.ofFieldLater(1));
  await check('of a global', () => global.g(1), () async => global.g(await later(1)));
  await check('Function of a global', () => global.f(1), () async => global.f(await later(1)));
  await check('of a global, parentheses', () => (global.g)(1),
      () async => (global.g)(await later(1)));
  await check('name', () => o.own(1), () => o.ownLater(1));
  await check('Function name', () => o.ownFunction(1), () => o.ownFunctionLater(1));
  await check('dynamic name', () => o.ownDynamic(1), () => o.ownDynamicLater(1));
  await check('name of a method', () => o.ownMethod(1), () => o.ownMethodLater(1));
  await check('this of an extension', () => o.ownThis(1), () => o.ownThisLater(1));
  await check('external getter of the extension', () => static_.own(1), () => static_.ownLater(1));
  await check('external Function of the extension', () => static_.ownFunction(1),
      () => static_.ownFunctionLater(1));
  await check('two', () => '${o.g(1)} ${o.g(2)}',
      () async => '${o.g(await later(1))} ${o.g(await later(2))}');

  await check('Dart field', () => holder.k(1), () async => holder.k(await later(1)));
  await check('Dart field of this', () => holder.own(1), () => holder.ownLater(1));
  await check('Dart field, Function', () => holder.m(1), () async => holder.m(await later(1)));
  await check('Dart field, parentheses', () => (holder.k)(1),
      () async => (holder.k)(await later(1)));
  await check('Dart field, dynamic', () => (holder as dynamic).k(1),
      () async => (holder as dynamic).k(await later(1)));
  await check('Dart field of a call', () => Holder(make()).k(1),
      () async => Holder(make()).k(await later(1)));
  final dynamic list = functions;
  await check('of a list, dynamic', () => list.first(1), () async => list.single(await later(1)));
  final own = eval(r"""(() => {
    const f = function(x) {
      return (this === undefined || this === globalThis ? 'none ' : 'other ') + x;
    };
    f.apply = 0;
    return f;
  })()""");
  final dynamic holdsOwn = Holds(own);
  await check('with its own apply', () => holdsOwn.f(1), () async => holdsOwn.f(await later(1)));
  await check('with its own apply, alone', () => own(1), () async => own(await later(1)));
  await check('static field', () => Holder.last!(1), () async => Holder.last!(await later(1)));
  await check('library', () => top!(1), () async => top!(await later(1)));
  await check('element', () => functions[0](1), () async => functions[0](await later(1)));
  await check('element, parentheses', () => (functions[0])(1),
      () async => (functions[0])(await later(1)));
  print(made);
}
