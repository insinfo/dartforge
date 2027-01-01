// diverge-ddc: `dart:js_interop` only exists on the web; the reference is the DDC.
// A `late` variable that receives the `undefined` of JavaScript has a value,
// `null`: it is read without an error, its initializer does not run again and a
// second write of a `late final` one throws.
import 'dart:js_interop';

@JS('globalThis.nothingHere')
external JSAny? get nothing;
@JS('globalThis.nothingHere')
external String? get noText;
@JS('Array')
extension type A._(JSObject _) implements JSObject {
  external A();
  external String? get missing;
}
String look(String name, Object? Function() f) {
  try {
    return '$name ${f()}';
  } catch (e) {
    return '$name ${e.runtimeType}';
  }
}

late String? top = noText;

class K {
  static late String? s = noText;
  late String? i = noText;
  late final String? f;
  late String? w;
}

int runs = 0;
String? count() {
  runs++;
  return noText;
}

void main() {
  late String? a = noText;
  print(look('init', () => a));
  late JSAny? b;
  b = nothing;
  print(look('assigned', () => b == null));
  late String? c = count();
  c;
  c;
  print(look('once', () => c));
  print(runs);
  late final String? d;
  if (runs == 1) d = noText;
  print(look('final', () => d));
  print(look('final twice', () => d = 'x'));
  late String? m;
  m = A().missing;
  print(look('missing', () => m));
  print(look('top', () => top));
  print(look('static', () => K.s));
  final k = K();
  print(look('field', () => k.i));
  k.f = noText;
  print(look('final field', () => k.f));
  print(look('final field twice', () => k.f = 'x'));
  k.w = noText;
  print(look('plain field', () => k.w));
  late dynamic y = noText;
  print(look('dynamic', () => y));
  late String? u;
  if (runs > 5) u = 'x';
  print(look('unset', () => u));
}
