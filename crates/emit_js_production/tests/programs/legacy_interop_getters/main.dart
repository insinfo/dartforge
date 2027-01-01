// `package:js`: a name given by any constant (JS186), and the receiver of a
// call through an external getter (JS187). dart2js calls `o.m(x)` on `o` and
// everything else on the function that the getter returned. The tear-off of an
// external method has no `this` of its own (JS215).
// ignore_for_file: argument_type_not_assignable, invocation_of_non_function
@JS()
library getters;

import 'package:js/js.dart';

import 'other.dart';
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
  external String method(int a);
  external String callOn(Object target, Function f);
  external int count(int a, [int? b, int? c]);
}

@JS()
external Bar get bar;
@JS('bar')
external Bar get same;
@JS()
external String strict(int a);

class Holder {
  static String Function(int)? last;
  final String Function(int) function;
  String Function(int)? other;
  Holder(this.function) {
    last = function;
  }
}

String Function(int)? kept;

String run(String Function(int) f, int a) => f(a);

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
    bar.method = function(a) {
      'use strict';
      return `${this === undefined ? 'none' : this === bar ? 'this' : this === globalThis ? 'global' : 'other'} ${a}`;
    };
    bar.callOn = (target, f) => f.call(target, 5);
    bar.count = function() { return arguments.length; };
    globalThis.strict = function() { 'use strict'; return `${this === globalThis} ${arguments.length}`; };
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
  check('method', () => bar.method(1));
  check('tear-off', () {
    final f = bar.method;
    return f(2);
  });
  check('tear-off as a Function', () {
    Function f = bar.method;
    return '${f(3)} ${f.call(4)}';
  });
  check('tear-off in JavaScript', () => bar.callOn(bar, bar.method));
  check('tear-off in parentheses', () => (bar.method)(5));
  check('tear-off as an argument', () => run(bar.method, 6));
  check('tear-off in map', () => [7, 8].map(bar.method).toList());
  check('tear-off in a field', () => Holder(bar.method).function(9));
  check('tear-off in a dynamic field', () => (Holder(bar.method) as dynamic).function(9));
  check('tear-off in a nullable field', () => (Holder(bar.method)..other = bar.method).other!(9));
  check('tear-off in a list', () => [bar.method][0](10));
  check('tear-off in a static field', () => Holder.last!(11));
  check('tear-off in a library', () => (kept = bar.method)(12) + kept!(13));
  check('getter of the extension', () => static_.typed.call(14));
  check('optional', () {
    final f = bar.count;
    return '${f(1)} ${f(1, 2)} ${f(1, null)} ${f(1, 2, 3)}';
  });
  check('optional in map', () => [1].map(bar.count).toList());
  check('equality', () => [
        bar.method == bar.method,
        identical(bar.method, bar.method),
        bar.method == same.method,
        bar.method == bar.count,
        {bar.method}.contains(same.method),
        bar.member == bar.member,
      ]);
  check('of the library', () {
    final f = strict;
    return '${strict(1)} ${f(1)} ${[1].map(strict).first}';
  });
  check('of two libraries', () => [
        identical(ofParse(), parse),
        ofParse() == parse,
        identical(ofLargest(), largest),
        {largest}.contains(ofLargest()),
        identical(ofStatic(), Numbers.max),
        identical(parse, parseAgain),
        identical(largest, Numbers.max),
        (ofParse() as dynamic)('12'),
      ]);
  print(calls);
}
