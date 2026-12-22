// diverge-ddc: `dart:js_interop` only exists on the web; the reference is the DDC.
// The result of an `external` member of `dart:js_interop`'s kind whose
// declared type has type parameters (`external T get x` of a generic
// extension type, `external T f<T extends JSAny?>()`) is checked at the
// boundary against the instantiated type, as dart2js and the DDC do: a
// JavaScript value of another type throws; one of the type passes
// (docs/JS-PRODUCAO-VELOCIDADE.md §16.18).
import 'dart:js_interop';

@JS('JSON.parse')
external JSAny _parse(String s);

@JS('JSON.parse')
external T _parseT<T extends JSAny?>(String s);

extension type Box<T extends JSAny?>._(JSObject _) implements JSObject {
  external T get x;
  external T m();
}

extension type Holder<T extends JSAny?>._(JSObject _) implements JSObject {
  external T get value;
}

void t(String label, Object? Function() f) {
  try {
    print('$label ${f()}');
  } catch (e) {
    print('$label threw');
  }
}

void main() {
  final five = _parse('{"x": 5, "value": "s", "m": null}') as JSObject;
  final empty = _parse('{}') as JSObject;
  final str = five as Box<JSString>;
  final number = five as Box<JSNumber>;
  final opt = empty as Box<JSString?>;
  t('getter JSString <- 5', () => str.x.isA<JSString>());
  t('getter JSNumber <- 5', () => number.x.toDartDouble);
  t('getter JSString? <- undefined', () => opt.x == null);
  t('getter JSString <- undefined', () => (empty as Box<JSString>).x.toDart);
  t('holder JSString <- "s"', () => (five as Holder<JSString>).value.toDart);
  t('holder JSNumber <- "s"', () => (five as Holder<JSNumber>).value.toDartDouble);
  t('fn JSString <- 5', () => _parseT<JSString>('5').toDart);
  t('fn JSNumber <- "x"', () => _parseT<JSNumber>('"x"').toDartDouble);
  t('fn JSNumber <- 5', () => _parseT<JSNumber>('5').toDartDouble);
  t('fn JSObject <- 5', () => _parseT<JSObject>('5').isA<JSObject>());
  t('fn JSObject <- {}', () => _parseT<JSObject>('{}').isA<JSObject>());
  t('fn JSAny? <- null', () => _parseT<JSAny?>('null') == null);
  t('inferred JSString <- 5', () {
    final JSString v = _parseT('5');
    return v.toDart;
  });
}
