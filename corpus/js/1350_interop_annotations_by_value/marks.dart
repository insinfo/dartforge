import 'dart:js_interop';
import 'dart:js_interop' as js;

const floor = JS('Math.floor');
const pi = js.JS('Math.PI');
const array = JS('Array');
const isArray = JS('isArray');
const push = JS('push');
const date = JS('Date');
const getTime = JS('getTime');
const math = JS('Math');
const browserClass = staticInterop;
const Object literal = anonymous;
typedef Written = JS;

class OfConstants {
  static const ceil = JS('Math.ceil');
}

extension OnInt on int {
  static const round = JS('Math.round');
}
