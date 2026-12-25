// diverge-ddc: `dart:js_interop` only exists on the web; the reference is the DDC.
// `o.call(x)` with a dynamic `o` that is a JavaScript object is `o(x)`: a
// `NoSuchMethodError`, without reading the property `call`. A JavaScript
// function is called, and a Dart object keeps its method `call`.
import 'dart:js_interop';

@JS() external void eval(String code);
@JS() external Foreign get object;
@JS() external JSFunction get fn;
@JS() external int get reads;
extension type Foreign(JSObject _) implements JSObject {
  external String call(String s);
}
class Callable {
  String call(String s) => 'method $s';
}
class Generic {
  T call<T>(T x) => x;
}
@pragma('dart2js:noInline')
dynamic dyn(Object x) => x;
void check(Object? Function() run) {
  try {
    print(run());
  } on NoSuchMethodError {
    print('NSM');
  }
}
void main() {
  eval('''globalThis.reads = 0;
    globalThis.object = {get call() { reads++; return s => "foreign " + s; }};
    globalThis.fn = s => "function " + s;''');
  check(() => dyn(object).call('x'));
  check(() => dyn(object)('x'));
  check(() => dyn(object)?.call('x'));
  check(() => dyn(object).call<String>('x'));
  print(reads);
  check(() => object.call('x'));
  check(() => object('x'));
  check(() => dyn(fn).call('x'));
  check(() => dyn(Callable()).call('x'));
  check(() => dyn(Generic()).call<String>('generic'));
}
