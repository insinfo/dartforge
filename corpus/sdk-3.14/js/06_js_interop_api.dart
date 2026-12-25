// diverge-ddc: `dart:js_interop` only exists on the web; the reference is the DDC.
// What `dart:js_interop` gained after 3.6: symbols, iterators, functions with
// any number of arguments, lists of primitives, promises.
import 'dart:async';
import 'dart:js_interop';
import 'dart:js_interop_unsafe';

@JS('Reflect.apply')
external JSAny? _apply(JSFunction f, JSAny? thisArg, JSArray<JSAny?> args);

@JS('Array.from')
external JSArray<JSNumber> _arrayFrom(JSAny iterable);

@JS('JSON.stringify')
external String _stringify(JSAny? value);

@JS('Set')
extension type Numbers._(JSObject _) implements JSObject {
  external Numbers();
  external void add(JSNumber n);
  external JSIterator<JSNumber> values();
}

Future<void> main() async {
  final symbol = JSSymbol('mine');
  print([symbol.description, symbol.key, JSSymbol.forKey('k').key]);
  print([
    JSSymbol.iterator == JSSymbol.iterator,
    jsIdentical(JSSymbol.forKey('k'), JSSymbol.forKey('k')),
    jsIdentical(JSSymbol('k'), JSSymbol('k')),
    jsIdentical('a'.toJS, 'a'.toJS),
  ]);
  print([
    JSSymbol.asyncIterator.description,
    JSSymbol.hasInstance.description,
    JSSymbol.toStringTag.description,
  ]);

  final iterable = [1, 2, 3].map((i) => (i * i).toJS).toJSIterable;
  print(_stringify(_arrayFrom(iterable)));
  print(iterable.toDartIterable.map((n) => n.toDartInt + 1).toList());
  print([for (final n in iterable.toDartIterable) n.toDartInt]);
  final numbers = Numbers()
    ..add(5.toJS)
    ..add(7.toJS)
    ..add(5.toJS);
  final values = numbers.values().toDartIterator;
  while (values.moveNext()) {
    print(values.current.toDartDouble);
  }
  final first = iterable.iterator.next();
  print([first.isDone, first.value?.toDartInt]);

  JSAny? join(JSArray<JSAny?> all) => '${all.length}:${_stringify(all)}'.toJS;
  final variadic = join.toJSVarArgs;
  final arguments = [1.toJS, null, 'x'.toJS].toJS;
  print((_apply(variadic, null, arguments) as JSString).toDart);
  print((_apply(variadic, null, <JSAny?>[].toJS) as JSString).toDart);
  JSAny? withThis(JSObject self, JSArray<JSNumber> all) =>
      '${(self['tag'] as JSString).toDart}${all.toDartIntList}'.toJS;
  final self = JSObject()..['tag'] = 'self'.toJS;
  final numeric = <JSAny?>[1.toJS, 2.toJS].toJS;
  print(
    (_apply(withThis.toJSCaptureThisVarArgs, self, numeric) as JSString).toDart,
  );
  print([variadic.length, JSObject.getPrototypeOf(self) != null]);

  print(_stringify([1, 2.5].toJS));
  print(_stringify([1, null].toJS));
  print(_stringify(['a', null].toJS));
  print(_stringify([true, false].toJS));
  final mixed = [3, 4].toJS;
  print([mixed.toDartIntList, mixed.toDartDoubleList]);
  print([1, null].toJS.toDartIntList);
  print(['p', 'q'].toJS.toDartStringList.join());
  print([null, 'q'].toJS.toDartStringList);
  print([true].toJS.toDartBoolList);
  try {
    print([1.5].toJS.toDartIntList);
  } catch (_) {
    print('not an int');
  }

  final resolved = await JSPromise.resolve(9.toJS).toDart;
  print(resolved.toDartInt);
  try {
    await JSPromise.reject('no'.toJS).toDart;
  } catch (e) {
    print('rejected');
  }
  final FutureOr<JSNumber> later = Future.value(4.toJS);
  final promise = later.toJSPromiseOrValue;
  print(promise.isA<JSPromise>());
  print(((await promise.toDartFutureOr) as JSNumber).toDartInt);
  final FutureOr<JSNumber> now = 4.toJS;
  print(now.toJSPromiseOrValue.isA<JSNumber>());
}
