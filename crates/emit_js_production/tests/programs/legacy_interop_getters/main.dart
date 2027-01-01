// `package:js`: a name given by any constant (JS186), and the receiver of a
// call through an external getter (JS187). dart2js calls `o.m(x)` on `o` and
// everything else on the function that the getter returned.
// ignore_for_file: argument_type_not_assignable, invocation_of_non_function
@JS()
library getters;

import 'package:js/js.dart';
import 'keys.dart' as k;
import 'keys.dart' show Names;

const text = '${k.base}.stringify';
const joined = k.base + '.' + 'parse';
const local = text;

@JS()
external void eval(String code);
@JS(text)
external String interpolated(Object? o);
@JS(joined)
external dynamic concatenated(String s);
@JS(k.Names.max)
external num withPrefix(num x, num y);
@JS(Names.max)
external num shown(num x, num y);
@JS(local)
external String alias(Object? o);
@JS('Math' '.' 'min')
external num adjacent(num x, num y);

@JS(k.base)
class Json {
  external static String stringify(Object? o);
}

@JS()
class Bar {
  external Function get member;
  external dynamic get any;
  external String Function(int) get typed;
  external Function? get maybe;
  external Function get none;
  external dynamic get number;
  external Function get nil;
  external Function field;
  external static Function get stat;
  external static String Function() get typedStatic;
}

@JS()
external Bar get bar;

@JS()
@staticInterop
class Static {}

extension on Static {
  external Function get member;
  external String Function(int) get typed;
}

@JS('bar')
external Static get static_;
@JS('bar')
external dynamic get untyped;
@JS('bar.member')
external Function get top;
@JS('bar.typed')
external String Function(int) get typedTop;

int calls = 0;
int next() => ++calls;

void check(String label, Object? Function() body) {
  try {
    print('$label: ${body()}');
  } catch (error) {
    print(
        '$label: ${error is NoSuchMethodError ? 'NoSuchMethodError' : error is TypeError ? 'TypeError' : 'other'}');
  }
}

void main() {
  eval(r'''
    globalThis.bar = {number: 3, nil() { return null; }};
    const text = (x) => typeof x == 'object' ? JSON.stringify(x) : typeof x == 'function' ? 'function' : x;
    for (const name of ['member', 'any', 'typed', 'maybe', 'field'])
      bar[name] = function(...a) { return `${this === bar ? 'this' : 'lost'}(${a.map(text)})`; };
    globalThis.Bar = function() {};
    Bar.stat = Bar.typedStatic = function() { return this === Bar ? 'Bar' : 'lost'; };
  ''');
  check('interpolated', () => interpolated('q'));
  check('concatenated', () => concatenated('[1]'));
  check('prefix', () => withPrefix(1, 2));
  check('shown', () => shown(3, 2));
  check('alias', () => alias(1));
  check('adjacent', () => adjacent(1, 2));
  check('class', () => Json.stringify('z'));

  check('member', () => bar.member(1));
  check('dynamic member', () => bar.any(1, 2));
  check('typed member', () => bar.typed(3));
  check('field', () => bar.field());
  check('null check', () => bar.maybe!(1));
  check('parentheses', () => (bar.member)(1));
  check('call', () => bar.member.call(1));
  check('null aware', () {
    Bar? n = bar;
    return n?.member(1);
  });
  check('apply', () => Function.apply(bar.member, [1]));
  check('static', () => Bar.stat());
  check('typed static', () => Bar.typedStatic());
  check('extension', () => static_.member(1));
  check('typed extension', () => static_.typed(1));
  check('dynamic receiver', () => untyped.member(1));
  check('top level', () => top(1));
  check('typed top level', () => typedTop(1));
  check(
      'cascade',
      () => '${(bar
        ..member(1)
        ..typed(2)) == bar}');
  check('type argument', () => bar.member<int>(1));
  check('missing', () => bar.none());
  check('missing with an argument', () => bar.none(next()));
  check('not a function', () => bar.number(1));
  check('null result', () => bar.nil());
  check('order', () => bar.member(next(), next()));
  print(calls);
}
