import 'dart:js_interop';

extension type Element(JSObject _) implements JSObject {
  external set textContent(String text);
  external void append(JSAny child);
  external Element querySelector(String name);
}

@JS()
external Element get document;
@JS('document.createElement')
external Element create(String name);

void main() {
  final list = document.querySelector('#list');
  for (final text in ['one', 'two']) {
    list.append(create('li')..textContent = text);
  }
}
