// diverge-ddc: `dart:js_interop` only exists on the web; the VM does not even compile the program.
// A setter or a `[]=` with a body, and the `external` getter or `[]` of the
// interop type that the extension type implements: the compound write reads the
// JavaScript object.
import 'dart:js_interop';

@JS('JSON.parse')
external JSObject parse(String text);
@JS('JSON.stringify')
external String text(JSObject o);

extension type Base(JSObject o) implements JSObject {
  external int get value;
  external int get field;
  @JS('slot')
  external int get named;
}

extension type Child(JSObject raw) implements Base {
  external int get other;
  set value(int v) => print('value $v');
  set field(int v) => print('field $v');
  void inside() {
    value += 1;
    field += 1;
    this.value++;
  }
}

// These have no `external` member of their own.
extension type Plain(Base base) implements Base {
  set value(int v) => print('plain $v');
  void inside() {
    value++;
  }
}

extension type Bare(JSObject raw) implements Base {
  set named(int v) => print('named $v');
  void inside() {
    named += 1;
    this.named--;
  }
}

@JS('Array')
extension type Slots._(JSObject o) implements JSObject {
  external Slots(int n);
  external int operator [](int i);
  external void operator []=(int i, int v);
}

extension type OwnWrite(Slots s) implements Slots {
  void operator []=(int i, int v) => s[i] = v * 2;
}

void main() {
  final c = Child(parse('{"value":4,"field":6}'));
  c.value += 1;
  c.field += 1;
  print('${c.field++} ${--c.value}');
  c.inside();
  c
    ..value += 2
    ..field -= 1;
  final p = Plain(Base(c));
  p.value += 2;
  p.inside();
  final b = Bare(parse('{"slot":8,"named":9}'));
  b.named += 1;
  print('${b.named++} ${++b.named}');
  b.inside();
  final slots = Slots(2);
  slots[0] = 1;
  slots[1] = 3;
  OwnWrite(slots)[1] += 1;
  OwnWrite(slots)[0]++;
  print(text(slots));
}
