// A function of JavaScript made in another page (another global object), torn
// off an interop object: called by its type, as a `Function`, by `dynamic`, and
// out of a field, a record and a list (JS215).
// The program of `dart2js` cannot call a function of another page once it is torn
// off (UP158); here it works.
@JS()
library realm;

import 'dart:js_util' as js_util;

import 'package:js/js.dart';

@JS('eval')
external dynamic eval(String code);

@JS()
class Box {
  external int inc(int x);
}

@JS()
@anonymous
class Called {
  external int caller();
}

class Holder {
  final Function f;
  final int Function(int) typed;
  Holder(this.f, this.typed);
}

void attempt(String what, Object? Function() f) {
  try {
    print('$what ${f()}');
  } catch (e) {
    print('$what ${e is NoSuchMethodError} ${e is TypeError}');
  }
}

void main() {
  for (final code in [
    '({inc(x) { return x + 1; }})',
    "({inc: require('vm').runInNewContext('(function(x) { return x + 1; })')})",
  ]) {
    final b = eval(code) as Box;
    attempt('direct', () => b.inc(41));
    attempt('Function', () {
      Function f = b.inc;
      return f(41);
    });
    attempt('typed', () {
      final f = b.inc;
      return f(41);
    });
    attempt('dynamic', () {
      dynamic f = b.inc;
      return f(41);
    });
    attempt('field', () => Holder(b.inc, b.inc).f(41));
    attempt('typed field', () => Holder(b.inc, b.inc).typed(41));
    attempt('dynamic field', () => (Holder(b.inc, b.inc) as dynamic).f(41));
    attempt('map', () => [41].map(b.inc).toList());
    final inc = js_util.getProperty<dynamic>(b, 'inc');
    attempt('read', () => inc(41));
    // The value of a field of a record is not a name of JavaScript (JS216).
    final dynamic r = (callback: inc, valueOf: 1);
    attempt('record', () => '${identical(r.callback, inc)} ${r.callback(41)}');
    attempt('record read', () => r.valueOf);
  }
  // The function that JavaScript gives to every object is the value of a field
  // like any other, and a function of JavaScript keeps its own members (JS216).
  final valueOf = js_util.getProperty<dynamic>(
      js_util.getProperty<Object>(
          js_util.getProperty<Object>(js_util.globalThis, 'Object'), 'prototype'),
      'valueOf');
  final dynamic same = (valueOf: valueOf, other: 1);
  attempt('same function in a record', () => identical(same.valueOf, valueOf));
  final dynamic caller = eval('Object.defineProperty(() => 0, "caller", {value: () => 42})');
  attempt('own caller', () => '${caller.caller()} ${caller.caller != null}');
  // A member that no class of `package:js` declares is none of it (JS158).
  final dynamic arguments =
      eval('Object.defineProperty(() => 0, "arguments", {value: () => 42})');
  attempt('own arguments', () => arguments.arguments());
  attempt('own arguments read', () => arguments.arguments);
}
