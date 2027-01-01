// diverge-ddc: `dart:js_interop` only exists on the web; the VM does not even compile the program.
// The `external` members that an extension type without any of its own takes from
// the one it implements.
import 'dart:js_interop';

@JS('JSON.parse')
external JSObject parse(String text);
@JS('JSON.stringify')
external String text(JSObject? o);

// Declared before the type it implements.
extension type Early(JSObject o) implements Base {
  int read() => value - 1;
}

extension type Base(JSObject raw) implements JSObject {
  @JS('slot')
  external int value;
  @JS('spot')
  external int get other;
  @JS('spot')
  external set other(int v);
  @JS('hasOwnProperty')
  external bool owns(String name);
}

typedef Alias = Base;

extension type Child(JSObject object) implements Alias {
  int twice() => value * 2;
  int thrice() => this.value * 3;
  void put(int v) {
    value = v;
    other = v + 1;
  }

  void more() {
    value += 1;
    this.other += 2;
    other++;
  }

  bool ask() => owns('slot') && this.owns('spot');
}

extension type Grand(Child c) implements Child {}

extension type OverBase(Base base) implements Base {
  void more() {
    value++;
    this.other--;
  }
}

extension type Generic<T extends JSAny?>(JSObject o) implements JSObject {
  @JS('item')
  external T held;
}

extension type Kept<T extends JSAny?>(JSObject o) implements Generic<T> {
  T get copy => held;
}

extension type Two(JSObject o) implements Child, Kept<JSNumber> {
  int sum() => value + copy.toDartInt + held.toDartInt;
}

extension Outside on Child {
  int sum() => value + other;
}

class Holder<T> {
  T value;
  Holder(this.value);
}

T through<T extends Child>(T t) {
  t.value += 10;
  return t;
}

Future<Two> soon(Two t) async => t;

Future<void> main() async {
  final object = parse(
    '{"slot":8,"value":900,"spot":1,"other":700,"item":4,"held":600}',
  );
  final child = Child(object);
  print('${child.value} ${child.other} ${child.owns('slot')}');
  print('${child.twice()} ${child.thrice()} ${child.ask()}');
  child.value = 5;
  child.other = 6;
  print(text(object));
  child.value += 1;
  child.other++;
  print(text(object));
  child.put(20);
  child.more();
  print(text(object));
  print(child.sum());
  final grand = Grand(child);
  grand.value++;
  grand.other = grand.value;
  print('${grand.value} ${grand.owns('other')}');
  OverBase(Base(object)).more();
  print(text(object));
  final Child? maybe = DateTime.now().year > 1 ? child : null;
  print(maybe?.value);
  maybe?.value = 3;
  maybe?..value += 1;
  print(text(object));
  print(through(child).value);
  final two = Two(object);
  print('${two.sum()} ${two.held.toDartInt} ${two.copy.toDartInt}');
  two.held = 5.toJS;
  final Object any = object;
  final back = any as Two;
  print('${back.value} ${any is Two} ${('a' as Object) is Two}');
  final list = <Two>[two, back];
  list.first.value = 3;
  print('${list.last.value} ${list is List<JSObject>}');
  final holder = Holder<Two>(two);
  holder.value.value += 1;
  print('${holder.value.value} ${holder is Holder<JSObject>}');
  switch (any) {
    case final Two t:
      print('two ${t.value}');
  }
  final f = two.sum;
  print('${f()} ${identical(two, back)} ${(await soon(two)).value}');
  print(text(two));
  final early = Early(object);
  print('${early.read()} ${early.value} ${early.owns('slot')}');
}
