// Library functions newer than ES2017, reached by a program's own interop.
import 'dart:js_interop';
import 'dart:js_interop_unsafe';

@JS('Object.fromEntries')
external JSObject fromEntries(JSArray<JSAny?> entries);

@JS()
external void queueMicrotask(JSFunction f);

extension type Items._(JSObject _) implements JSObject {
  external JSAny? at(int index);
  external JSArray<JSAny?> flat([int depth]);
}

extension type Text._(JSString _) implements JSString {
  external JSString at(int index);
}

/// Members of the program with the same names.
class Shape {
  int at(int i) => i + 1;
  String flat() => 'flat';
  String trimStart() => 'start';
}

Future<void> main() async {
  final nested = [
    1.toJS,
    [2.toJS, <JSAny?>[3.toJS].toJS].toJS
  ].toJS;
  final items = nested as Items;
  print([items.at(0).dartify(), items.at(-1).dartify(), items.at(9).dartify()]);
  print([items.flat().toDart.length, items.flat(2).dartify()]);
  final keep = ((JSAny? x) => [x, 'k'.toJS].toJS).toJS;
  print(nested.callMethodVarArgs<JSAny?>('flatMap'.toJS, [keep]).dartify());
  print(fromEntries([
    ['a'.toJS, 1.toJS].toJS,
    ['b'.toJS, true.toJS].toJS
  ].toJS).dartify());
  print(('abc'.toJS as Text).at(-1).toDart);
  final math = globalContext['Math'] as JSObject;
  print(math.callMethod<JSNumber>('round'.toJS, 0.49999999999999994.toJS).toDartDouble == 0);
  final turns = <String>[];
  queueMicrotask((() => turns.add('micro')).toJS);
  final promise = Future.value('done'.toJS).toJS;
  final last = promise.callMethod<JSPromise<JSString>>('finally'.toJS, (() => turns.add('finally')).toJS);
  turns.add((await last.toDart).toDart);
  print(turns);
  final shape = Shape();
  print([shape.at(1), shape.flat(), shape.trimStart()]);
}
