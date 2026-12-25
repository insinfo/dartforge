// diverge-ddc: `dart:js_interop` only exists on the web; the reference is the DDC.
// `createStaticInteropMock<T, U>` gives an object of the `@staticInterop` type
// `T` whose properties are the exported members of the `U` object, with the
// prototype given (or `null`); both arguments are evaluated once, in order.
import 'dart:js_interop';
import 'dart:js_util' as util;

@JS() @staticInterop
class View {}

extension Methods on View {
  external String read();
}

@JSExport()
class Model<T extends int> {
  final T value;
  Model(this.value);
  String read() => 'read $value';
}

@JS() external void eval(String code);
@JS() external JSObject get proto;
@JS() external String inspect(View view);

String order = '';
Model<int> model() {
  order += 'm';
  return Model(42);
}

JSObject prototype() {
  order += 'p';
  return proto;
}

void main() {
  eval('''globalThis.proto = {key: "parent"};
    globalThis.inspect = w => [w.read(), w.key, Object.getPrototypeOf(w) === proto].join("/");''');
  final a = util.createStaticInteropMock<View, Model<int>>(model());
  print(a.read());
  print(inspect(a));
  final b = util.createStaticInteropMock<View, Model<int>>(model(), prototype());
  print(inspect(b));
  print(order);
}
