// diverge-ddc: `dart:js_interop` only exists on the web; the reference is the DDC.
// An `external` field with `@JS('name')` reads and writes that property, in an
// extension as in the extension type itself.
import 'dart:js_interop';

@JS()
external void eval(String code);

@JS('Box763')
extension type Box._(JSObject _) implements JSObject {
  external Box();
  @JS('field')
  external String own;
  @JS('field')
  external final String ownFinal;
}

extension OnBox on Box {
  @JS('field')
  external String text;
  @JS('field')
  external final String finalText;
  @JS('count')
  external int number;
  @JS('count')
  external int? maybe;
  @JS('field')
  external String get getter;
  @JS('field')
  external set setter(String value);
  @JS('greet')
  external String hello(String name);
  external String plain;
}

@JS('Box763')
@staticInterop
class Old {
  external factory Old();
}

extension OnOld on Old {
  @JS('field')
  external String text;
  @JS('count')
  external int number;
}

extension Generic<T extends JSAny?> on JSArray<T> {
  @JS('length')
  external int size;
  @JS('0')
  external T head;
}

void main() {
  eval('''globalThis.Box763 = function () {
    this.field = "f"; this.count = 1; this.plain = "p";
    this.greet = function (name) { return this.field + name; };
  };''');
  final b = Box();
  print([b.text, b.finalText, b.number, b.maybe, b.getter, b.plain, b.hello('!')]);
  b.text = 'w';
  print([b.own, b.ownFinal, b.text, b.getter]);
  b.own = 'v';
  print([b.text, b.finalText]);
  b.setter = 's';
  b.number += 4;
  b.number++;
  b.maybe = null;
  print([b.text, b.maybe, b.maybe ??= 7, b.number]);
  b
    ..text = 'c'
    ..plain = 'q'
    ..number = 3;
  print([b.own, b.plain, b.number, (b.text = 'last'), b.own]);
  final old = Old();
  old.text += 'g';
  old.number--;
  print([old.text, old.number]);
  final list = [1.toJS, 2.toJS, 3.toJS].toJS;
  list.size = 2;
  list.head = 9.toJS;
  print([list.length, list.size, list.head.toDartInt, list.toDart.first.toDartInt]);
}
