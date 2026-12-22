// diverge-ddc: `dart:js_interop` only exists on the web; the reference is the DDC.
// Inside generic code, the result of an `external` member of
// `dart:js_interop`'s kind whose type is a type parameter (`b.x` of a
// `Box<T>` in `T ler<T>(Box<T> b)`, in a method of a generic class, in an
// extension type's own member, an extension, a closure, a static method)
// is checked against the reified `T` at run time, as dart2js and the DDC
// do (docs/JS-PRODUCAO-VELOCIDADE.md §16.18).
import 'dart:js_interop';

@JS('JSON.parse')
external JSAny _parse(String s);

@JS('JSON.parse')
external T _parseT<T extends JSAny?>(String s);

extension type Box<T extends JSAny?>._(JSObject _) implements JSObject {
  external T get x;
  external T m();
  // Inside the extension type: `x` at `T` of the extension type.
  T get viaThis => x;
  List<T> both() => [x, x];
  R twice<R extends JSAny?>(Box<R> other) => other.x;
}

extension Ler<T extends JSAny?> on Box<T> {
  T get viaExtension => x;
}

T ler<T extends JSAny?>(Box<T> b) => b.x;
T chamar<T extends JSAny?>(Box<T> b) => b.m();
T parse<T extends JSAny?>(String s) => _parseT<T>(s);
T? ou<T extends JSAny>(Box<T?> b) => b.x;

class Leitor<T extends JSAny?> {
  T ler(Box<T> b) => b.x;
  T parse(String s) => _parseT<T>(s);
  static S estatico<S extends JSAny?>(Box<S> b) => b.x;
  T Function() adiado(Box<T> b) => () => b.x;
  U aninhado<U extends JSAny?>(Box<U> b) => b.x;
}

class Sub extends Leitor<JSString> {}

String kind(Object? v) {
  if (v == null) return 'null';
  final j = v as JSAny;
  return j.typeofEquals('number')
      ? 'number'
      : j.typeofEquals('string')
          ? 'string'
          : 'other';
}

void t(String label, Object? Function() f) {
  try {
    print('$label ${kind(f())}');
  } catch (e) {
    print('$label threw');
  }
}

void main() {
  final five = _parse('{"x": 5}') as JSObject;
  final empty = _parse('{}') as JSObject;
  t('ler<JSString> <- 5', () => ler<JSString>(five as Box<JSString>));
  t('ler<JSNumber> <- 5', () => ler<JSNumber>(five as Box<JSNumber>));
  t('ler<JSString> <- undefined', () => ler<JSString>(empty as Box<JSString>));
  t('chamar<JSString> <- undefined', () => chamar<JSString>(empty as Box<JSString>));
  t('parse<JSString> <- 5', () => parse<JSString>('5'));
  t('parse<JSObject> <- "s"', () => parse<JSObject>('"s"'));
  t('Leitor<JSString>.ler <- 5', () => Leitor<JSString>().ler(five as Box<JSString>));
  t('Leitor<JSString>.parse <- 5', () => Leitor<JSString>().parse('5'));
  t('Leitor<JSNumber>.parse <- 5', () => Leitor<JSNumber>().parse('5'));
  final str = _parse('{"x": "s"}') as JSObject;
  t('viaThis JSString <- 5', () => (five as Box<JSString>).viaThis);
  t('viaThis JSString <- "s"', () => (str as Box<JSString>).viaThis);
  t('both JSNumber <- "s"', () => (str as Box<JSNumber>).both().first);
  t('twice JSString <- 5', () => (str as Box<JSString>).twice<JSString>(five as Box<JSString>));
  t('extension JSString <- 5', () => (five as Box<JSString>).viaExtension);
  t('extension JSNumber <- 5', () => (five as Box<JSNumber>).viaExtension);
  t('static JSString <- 5', () => Leitor.estatico<JSString>(five as Box<JSString>));
  t('closure JSString <- 5', () => Leitor<JSString>().adiado(five as Box<JSString>)());
  t('nested JSString <- 5', () => Leitor<JSNumber>().aninhado<JSString>(five as Box<JSString>));
  t('nested JSNumber <- 5', () => Leitor<JSString>().aninhado<JSNumber>(five as Box<JSNumber>));
  t('subclass JSString <- 5', () => Sub().ler(five as Box<JSString>));
  t('subclass JSString <- "s"', () => Sub().ler(str as Box<JSString>));
  t('nullable JSString <- undefined', () => ou<JSString>(empty as Box<JSString?>));
  t('nullable JSString <- 5', () => ou<JSString>(five as Box<JSString?>));
  t('JSAny? <- 5', () => Leitor<JSAny?>().ler(five as Box<JSAny?>));
  t('parse JSBoolean <- "true"', () => _parseT<JSBoolean>('true').toDart);
}
