import 'dart:js_interop' hide JSArray;

/// Has the name of a type of `dart:js_interop`, and is another.
@JS('Map')
extension type JSArray._(JSObject _) implements JSObject {
  external JSArray();
}
