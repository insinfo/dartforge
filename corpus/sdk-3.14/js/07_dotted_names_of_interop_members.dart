// diverge-ddc: `dart:js_interop` only exists on the web; the reference is the DDC.
// `@JS('a.b')` in a member of an interop type or of an extension is a path from
// the receiver, or from the type for a static one; before, only `b` was read.
import 'dart:js_interop';

@JS()
external void eval(String code);

@JS('Box')
extension type Box._(JSObject _) implements JSObject {
  external Box();
  @JS('a.value')
  external int value;
  @JS('a.count')
  external int count([int? x]);
  @JS('a.value')
  external static int total;
  @JS('a.count')
  external static int amount([int? x]);
}

extension OnBox on Box {
  @JS('a.value')
  external int other;
  @JS('a.count')
  external int number(int x);
}

void main() {
  eval('''globalThis.Box = function () {
    this.value = 100;
    this.a = {value: 1, count: function () { return this.value + arguments.length; }};
  };
  Box.value = 200;
  Box.a = {value: 10, count: function () { return this.value + arguments.length; }};''');
  final b = Box();
  print([b.value, b.value += 2, b.count(), b.count(null), b.other, b.other = 7, b.number(1)]);
  print([Box.total++, Box.total, Box.amount(), Box.amount(1)]);
}
