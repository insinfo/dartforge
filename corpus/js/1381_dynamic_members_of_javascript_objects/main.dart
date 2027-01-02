// diverge-ddc: `package:js` only exists on the web; on the VM the program does not compile.
// prod-follows-dart2js: DDC reads, writes and calls any property of a JavaScript object through `dynamic`.
// JS158: a JavaScript object that no Dart class describes has, through
// `dynamic`, the members of `Object` and the `external` instance members of
// the `package:js` classes of the program, under their Dart names, even of a
// class that nothing uses: the read of a getter, a field or a method, the
// write of a setter or of a field that is not final, the call of a method
// with a number of positional arguments that it takes, or through a getter
// or a field. Any other access is a `NoSuchMethodError`, without reading the
// property; named arguments too, and type arguments are left out. A member
// of an extension type or a static member does not count, and a Dart object
// keeps its own members.
@JS()
library members;

import 'package:js/js.dart';
import 'dart:js_interop' show JSObject;

@JS()
external void eval(String code);
@JS()
external Object get object;
@JS()
external Object get fn;
@JS()
external int get reads;

@JS()
class Declares {
  external int get size;
  external set label(String v);
  external String item(int i);
  external String opt(int a, [int b]);
  @JS('renamedProp')
  external int get renamed;
  external int field;
  external final int fixed;
  external Function get through;
  external static int get stat;
}

@JS()
class Other {
  external String item(int a, int b);
}

@JS()
@anonymous
class Anonymous {
  external factory Anonymous({int a});
  external int get a;
}

extension type Typed(JSObject _) implements JSObject {
  external int get typed;
}

class Dart {
  int get plain => 1;
  String item(int i) => 'dart $i';
}

@pragma('dart2js:noInline')
dynamic dyn(Object x) => x;

void check(String what, Object? Function() run) {
  try {
    print('$what: ${run()}');
  } catch (e) {
    print('$what: ${e is NoSuchMethodError ? 'NoSuchMethodError' : e.runtimeType}');
  }
}

void main() {
  eval('''globalThis.reads = 0;
    globalThis.object = {size: 3, label: "l", fixed: 4, field: 5, renamed: 6, renamedProp: 7,
      a: 8, typed: 9, stat: 10, plain: 11,
      item(...a) { return "item " + a.length; }, opt(...a) { return "opt " + a.length; },
      through(...a) { return "through " + a.length + " " + (this === globalThis.object); },
      get missing() { reads++; return s => s; }};
    globalThis.fn = function (a) { return "fn " + a; };''');
  check('size', () => dyn(object).size);
  check('size=', () => dyn(object).size = 1);
  check('label=', () => dyn(object).label = 'm');
  check('label', () => dyn(object).label);
  check('item(1)', () => dyn(object).item(1));
  check('item(1, 2)', () => dyn(object).item(1, 2));
  check('item()', () => dyn(object).item());
  check('item tear-off', () => dyn(object).item is Function);
  check('opt(1)', () => dyn(object).opt(1));
  check('opt(1, 2)', () => dyn(object).opt(1, 2));
  check('opt(1, 2, 3)', () => dyn(object).opt(1, 2, 3));
  check('opt(1, b: 2)', () => dyn(object).opt(1, b: 2));
  check('opt<int>(1)', () => dyn(object).opt<int>(1));
  check('renamed', () => dyn(object).renamed);
  check('renamedProp', () => dyn(object).renamedProp);
  check('field', () => dyn(object).field);
  check('field=', () => dyn(object).field = 12);
  check('fixed', () => dyn(object).fixed);
  check('fixed=', () => dyn(object).fixed = 13);
  check('through()', () => dyn(object).through());
  check('through(1, 2)', () => dyn(object).through(1, 2));
  check('through(x: 1)', () => dyn(object).through(x: 1));
  check('size()', () => dyn(object).size());
  check('a', () => dyn(object).a);
  check('a=', () => dyn(object).a = 1);
  check('typed', () => dyn(object).typed);
  check('stat', () => dyn(object).stat);
  check('plain', () => dyn(object).plain);
  check('missing', () => dyn(object).missing);
  check('missing()', () => dyn(object).missing('x'));
  check('missing=', () => dyn(object).missing = 1);
  print('reads: $reads');
  check('[0]', () => dyn(object)[0]);
  check('toString()', () => dyn(object).toString() is String);
  check('hashCode', () => dyn(object).hashCode is int);
  check('==', () => dyn(object) == object);
  check('hashCode=', () => dyn(object).hashCode = 1);
  check('toString=', () => dyn(object).toString = 1);
  check('toString(1)', () => dyn(object).toString(1));
  check('runtimeType=', () => dyn(object).runtimeType = 1);
  check('noSuchMethod()', () => dyn(object).noSuchMethod());
  check('fn(1)', () => dyn(fn)(1));
  check('fn.call(2)', () => dyn(fn).call(2));
  check('fn.call tear-off', () => (dyn(fn).call as dynamic)(3));
  check('Function.call tear-off', () => ((dyn(fn) as Function).call as dynamic)(4));
  check('fn.length', () => dyn(fn).length);
  check('fn.size', () => dyn(fn).size);
  check('Dart plain', () => dyn(Dart()).plain);
  check('Dart item', () => dyn(Dart()).item(1));
  check('Dart size', () => dyn(Dart()).size);
}
