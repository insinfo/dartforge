// A getter or a `[]` with a body, and the `external` setter, field or `[]=` of the
// interop type that the extension type implements: the compound write goes to the
// JavaScript object. And a setter with a body, with the `external` field: it is
// read there. The front end of Dart 3.6.2 stops on them.
import 'dart:js_interop';

@JS('JSON.parse')
external JSObject parse(String text);
@JS('JSON.stringify')
external String text(JSObject o);

extension type Base(JSObject o) implements JSObject {
  @JS('slot')
  external int value;
  @JS('spot')
  external int get other;
  @JS('spot')
  external set other(int v);
}

// It has no `external` member of its own.
extension type Child(JSObject object) implements Base {
  int get value => 40;
  int get other => 50;
  void inside() {
    value += 1;
    value = 7;
    this.other += 2;
    other++;
    other = 9;
  }
}

extension type Mixed(JSObject object) implements Base {
  external int get more;
  int get value => 60;
  void inside() {
    value--;
  }
}

extension type Writes(JSObject object) implements Base {
  set value(int v) => print('value $v');
  void inside() {
    value += 1;
    this.value--;
  }
}

@JS('Array')
extension type Slots._(JSObject o) implements JSObject {
  external Slots(int n);
  external int operator [](int i);
  external void operator []=(int i, int v);
}

extension type OwnRead(Slots s) implements Slots {
  int operator [](int i) => 30 + i;
}

void main() {
  final object = parse('{"slot":8,"value":9,"spot":1}');
  final child = Child(object);
  child.value += 1;
  print(text(object));
  child.other++;
  print(text(object));
  child.value = 5;
  child
    ..value += 2
    ..other += 3;
  print(text(object));
  child.inside();
  print(text(object));
  final mixed = Mixed(object);
  mixed.value += 1;
  print('${Base(object).value} ${mixed.value++} ${Base(object).value}');
  mixed.inside();
  print(text(object));
  final writes = Writes(object);
  writes.value += 1;
  print('${writes.value++} ${++writes.value}');
  writes.inside();
  print(text(object));
  final slots = Slots(2);
  slots[0] = 1;
  slots[1] = 2;
  OwnRead(slots)[1] += 1;
  OwnRead(slots)[0]--;
  print(text(slots));
}
