// diverge-ddc: `dart:js_interop` only exists on the web; the reference is the DDC.
// `toDart` of a `JSExportedDartFunction` gives back the very Dart function that
// `toJS` or `toJSCaptureThis` wrapped, also a closure, through a cast, an
// explicit extension and `?.`; the receiver is evaluated once.
import 'dart:js_interop';

String greeting([String who = 'world']) => 'hello $who';
String withThis(JSObject? receiver, String s) => s;
int calls = 0;
JSExportedDartFunction wrap() {
  calls++;
  return greeting.toJS;
}

void main() {
  final js = wrap();
  final back = js.toDart as String Function([String]);
  print('${identical(back, greeting)} ${back()} ${back("dart")} $calls');
  final captured = withThis.toJSCaptureThis;
  print(identical(captured.toDart, withThis));
  print(JSExportedDartFunctionToFunction(captured).toDart(null, 'this'));
  final prefix = 'local';
  String local(String s) => '$prefix $s';
  print(local.toJS.toDart('ok'));
  print(identical((wrap() as JSExportedDartFunction).toDart, greeting));
  print(calls);
  JSExportedDartFunction? absent;
  print(absent?.toDart == null);
  print('abc'.toJS.toDart);
}
