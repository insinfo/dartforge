// diverge-ddc: `dart:js_interop` only exists on the web; the reference is the DDC.
// The `external` members of the extension types that `dart:js_interop` itself
// declares: a static method, constructors, a property and the operators.
import 'dart:js_interop';

void main() {
  final numbers = [1.toJS, 2.toJS, 3.toJS].toJS;
  final copy = JSArray.from<JSNumber>(numbers);
  copy[0] = 10.toJS;
  copy.length = 2;
  print([copy.length, copy[0].toDartInt, copy[1].toDartInt]);
  print([numbers.length, numbers[0].toDartInt]);
  final sized = JSArray<JSString>.withLength(3);
  sized[1] = 'x'.toJS;
  print([sized.length, sized[1].toDart, JSArray<JSString>().length]);
  print(JSUint8Array.withLength(4).toDart);
}
