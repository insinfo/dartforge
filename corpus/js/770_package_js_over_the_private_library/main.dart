// diverge-ddc: interop JS (package:js) only exists on the web; the reference is the DDC.
// `package:js/js.dart` exports `dart:_js_annotations`, a private library that the
// compilers to JavaScript open to it, as in its versions 0.7.
@JS()
library interop;

import 'package:js/js.dart';

@JS('Math.max')
external num maximum(num a, num b);

@JS()
@anonymous
class Point {
  external factory Point({required int x});
  external int get x;
}

@JS('Date')
@staticInterop
class JsDate {
  external factory JsDate(int milliseconds);
}

extension DateMethods on JsDate {
  external int getTime();
}

@JS('Reflect.apply')
external int apply(Function callback, Object? receiver, List<int> arguments);

void main() {
  print(maximum(1, 2));
  print(Point(x: 7).x);
  print(JsDate(1234).getTime());
  print(apply(allowInterop((int x) => x + 1), null, [41]));
}
