// The first use of a list of another realm is the text: nothing has looked at its class.
import 'dart:js_interop';

@JS()
external JSAny other(String source);

void main() {
  print(other('[1]'));
  print('${other('[2, 3]')}');
  print(other('new Uint8Array([1])').toString());
}
