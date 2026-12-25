// diverge-ddc: interop JS (package:js) only exists on the web; the reference is the DDC.
// Members of an `@JS` class whose names a Dart class escapes or JavaScript
// reserves (`constructor`, `prototype`, `delete`) are the properties of the
// object; a Dart class with the same names keeps its own members.
@JS()
library reserved;

import 'package:js/js.dart';

@JS()
external void eval(String code);

@JS('space.inner.K')
class K {
  external K();
  external Object? get constructor;
  external int prototype;
  external int get delete;
  external int get arguments;
  external int get name;
  external int length;
  external int apply(int a, [int? b]);
  external static int get base;
  external static int count([int? a]);
}

class D {
  int constructor = 1;
  int prototype = 2;
  int length = 3;
  int apply(int a, [int? b]) => a + (b ?? 0);
}

void main() {
  eval('''globalThis.space = {inner: {K: function () {
    this.prototype = 3; this.delete = 4; this.arguments = 5; this.name = 6; this.length = 7;
    this.apply = function () { return this.length + arguments.length; };
  }}};
  space.inner.K.base = 20;
  space.inner.K.count = function () { return this.base + arguments.length; };''');
  final k = K();
  print([k.constructor != null, k.prototype, k.delete, k.arguments, k.name, k.length]);
  print([k.prototype++, ++k.prototype, k.prototype = 9, k.prototype, k.length += 1]);
  print([k.apply(1), k.apply(1, null), K.base, K.count(), K.count(null)]);
  k
    ..prototype = 1
    ..length = 0;
  print([k.prototype, k.length]);
  final d = D();
  d.prototype++;
  final dynamic e = d;
  print([d.constructor, d.prototype, e.constructor, e.prototype, e.apply(1, 2)]);
  e.prototype = 8;
  e.constructor = 7;
  print([d.constructor, d.prototype, d.length]);
}
