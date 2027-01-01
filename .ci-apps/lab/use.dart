import 'dart:js_interop';

@JS('console.log')
external void log(JSAny? text);

void main() {
  log('hello'.toJS);
}
