// diverge-ddc: `dart:js_interop` only exists on the web; the reference is the DDC.
// `isA<T>()` tests the JavaScript type of the representation of `T`, read
// through aliases and extension types: `typeof` for a primitive, `instanceof`
// the name of `@JS` (or of the extension type itself) for an object, and a
// nullable `T` also accepts `null`; the receiver is evaluated once.
import 'dart:js_interop';
import 'dart:js_interop' as js;

typedef Text = js.JSString;
typedef MaybeText = Text?;
typedef ArrayOf<T extends JSAny?> = js.JSArray<T>;
typedef DateAlias = Renamed;
typedef Any = JSAny?;
extension type Missing(JSObject _) implements JSObject {}
extension type Array(JSObject _) implements JSObject {}
extension type Other(Array _) implements JSObject {}
@JS('Date')
extension type Renamed._(JSObject _) implements JSObject {
  external Renamed();
}
extension type Child(Renamed _) implements Renamed {}
int calls = 0;
JSAny? once(JSAny? x) {
  calls++;
  return x;
}

void main() {
  JSAny? s = 'hi'.toJS;
  JSAny? d = Renamed();
  JSAny? a = <JSAny?>[].toJS;
  JSAny? z;
  print('text ${s.isA<Text>()} ${d.isA<Text>()} ${z.isA<Text?>()} ${z.isA<MaybeText>()}');
  print('array ${a.isA<ArrayOf<JSString>>()} ${a.isA<Array>()} ${a.isA<Other>()}');
  print('date ${d.isA<DateAlias>()} ${d.isA<Child>()} ${d.isA<Missing>()}');
  print('null ${z.isA<Any>()} ${z.isA<Missing?>()} ${z.isA<Array>()}');
  print('null-aware ${s?.isA<Text>()} ${z?.isA<Text>()}');
  print('once ${once(d).isA<DateAlias>()} ${once(z).isA<Any>()} $calls');
}
