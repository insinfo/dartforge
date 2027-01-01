// diverge-ddc: `package:js` only exists on the web; on the VM the program does not compile.
// A class of `package:js` that does not declare a member of `Object` has the one
// that `Object` gives to a JavaScript object, also to one without prototype.
@JS()
library members;

import 'package:js/js.dart';
import 'dart:js_interop' show JSObject;

@JS('Object.create')
external JSObject create(JSObject? prototype);

@JS()
@anonymous
class Plain {
  external factory Plain();
  external int get value;
}

@JS('Map')
class JsMap {
  external JsMap();
}

@JS('Date')
class JsDate {
  external JsDate(int ms);
  external int getTime();
  external String toString();
}

void check(String name, Object? Function() f) {
  try {
    print('$name ${f()}');
  } catch (e) {
    print(
      '$name ${e is NoSuchMethodError ? 'NoSuchMethodError' : e is TypeError ? 'TypeError' : 'another error'}',
    );
  }
}

void members(String name, Plain p, Object raw) {
  check('$name hashCode', () => (p.hashCode as Object) is int);
  check('$name same hashCode', () => p.hashCode == raw.hashCode);
  check('$name runtimeType', () => p.runtimeType == raw.runtimeType);
  check('$name runtimeType text',
      () => '${p.runtimeType}' == '${raw.runtimeType}');
  check('$name toString', () => p.toString() == raw.toString());
  check('$name toString tear-off', () {
    final f = p.toString;
    return f() == raw.toString();
  });
  check('$name noSuchMethod', () => p.noSuchMethod(Invocation.getter(#x)));
  check('$name noSuchMethod tear-off', () {
    final f = p.noSuchMethod;
    return f(Invocation.getter(#x));
  });
  check('$name ==', () => p == raw);
  check('$name text', () => '$p' == '$raw');
  check('$name nullable', () {
    final Plain? n = p;
    return n?.hashCode == raw.hashCode;
  });
}

void main() {
  final p = Plain();
  members('plain', p, p);
  final Object raw = create(null);
  members('no prototype', raw as Plain, raw);
  final m = JsMap();
  check('map hashCode', () => (m.hashCode as Object) is int);
  check('map runtimeType', () => m.runtimeType == (m as Object).runtimeType);
  check('map toString', () => m.toString() == (m as Object).toString());
  final d = JsDate(5);
  check('date hashCode', () => (d.hashCode as Object) is int);
  check('date toString', () => d.toString() == '$d');
}
