// diverge-ddc: `dart:js_interop` only exists on the web; the reference is the DDC.
// `createJSInteropWrapper` and `createDartExport` give a JavaScript object
// whose properties reach the exported members of a Dart object: a method is a
// bound function (enumerable), a field or an accessor is a getter and a setter
// (not enumerable), the prototype is `null`. A class annotated with
// `@JSExport()` exports all its concrete instance members, a member annotated
// alone exports only itself, under the name of the annotation when it has one;
// the members of superclasses and mixins count, an override without an
// annotation hides the member, and the wrapper sees the type the call names.
// The properties come in the order of the SDK. Members that only JavaScript
// uses stay in the program at every level.
import 'dart:js_interop';
import 'dart:js_util' as util;

@JS()
external void eval(String code);

@JS()
external String inspect(JSObject wrapper);

@JS()
external String keys(JSObject wrapper);

@JSExport()
class Base<T> {
  final T seed;
  Base(this.seed);
  T echo(T x) => x;
  int sum(int x, [int y = 4]) => x + y;
  String hidden() => 'base';
  String label() => 'base';
  static int excluded = 3;
}

mixin Extra {
  @JSExport('from-mixin')
  String describe() => 'mixin';
}

@JSExport()
mixin Whole {
  int whole = 11;
  String wholeName() => 'whole $whole';
}

const publicName = 'new-name';

class Box<T> extends Base<T> with Extra, Whole {
  Box(super.seed);
  @override
  String hidden() => 'hidden';
  @override
  @JSExport(publicName)
  String label() => 'box';
  @JSExport('count')
  int n = 1;
  @JSExport('value')
  int get twice => n * 2;
  @JSExport('value')
  set twice(int x) => n = x ~/ 2;
  @JSExport('private')
  String _message() => 'private';
  int unused() => 42;
}

int calls = 0;
Box<String> make() {
  calls++;
  return Box<String>('seed');
}

// A field whose getter a subclass overrides: the setter stays the field's.
@JSExport()
class Cell {
  int v = 1;
  late int later = v + 100;
  final int fixed = 7;
  String named({int by = 1}) => 'by $by';
}

@JSExport()
class Doubled extends Cell {
  @override
  int get v => super.v * 2;
}

@JSExport()
enum Mode {
  on,
  off;

  String get text => 'mode $name';
  String flip() => this == on ? 'off' : 'on';
}

void main() {
  eval('''globalThis.inspect = w => {
    const sum = w.sum;
    const before = w.count;
    w.count = 5;
    const between = w.value;
    w.value = 18;
    return [Object.getPrototypeOf(w) === null, w.seed, w.echo("ok"),
      sum(3), sum(4, 5), w["new-name"](), w["from-mixin"](), w.private(),
      before, between, w.count, w.whole, w.wholeName(), "hidden" in w,
      "unused" in w, "excluded" in w, "label" in w, "n" in w,
      Object.keys(w).includes("count"), Object.keys(w).includes("echo")].join(" ");
  };
  globalThis.keys = w => Object.keys(w).join(",") + " | " +
    Object.getOwnPropertyNames(w).join(",");''');
  print(inspect(createJSInteropWrapper(make())));
  final box = make();
  print(inspect(util.createDartExport<Box<String>>(box) as JSObject));
  print('calls=$calls count=${box.n}');
  print(keys(createJSInteropWrapper(Box<int>(3))));

  // The type of the call decides: through `Base`, only its members.
  print(keys(createJSInteropWrapper<Base<String>>(Box<String>('as base'))));

  final cell = Doubled();
  final w = createJSInteropWrapper(cell);
  eval('''globalThis.cellOf = w => { const a = [w.v, w.later, w.fixed, w.named()];
    w.v = 5; w.later = 3; w.fixed = 9; return a.concat([w.v, w.later, w.fixed]).join(" "); };''');
  print(cellOf(w));
  print('${cell.v} ${cell.later} ${cell.fixed}');
  // (Only the enumerable names: DDC also shows the storage of `later`.)
  eval('globalThis.names = w => Object.keys(w).sort().join(",");');
  print(names(w));

  final mode = createJSInteropWrapper(Mode.off);
  eval('globalThis.modeOf = w => [w.text, w.flip(), "index" in w, "name" in w].join(" ");');
  print(modeOf(mode));
}

@JS()
external String cellOf(JSObject wrapper);

@JS()
external String modeOf(JSObject wrapper);

@JS()
external String names(JSObject wrapper);
