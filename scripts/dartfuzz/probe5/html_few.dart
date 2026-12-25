// dart:html with only one of its classes used.
import 'dart:js_interop';
import 'dart:typed_data';
import 'dart:html' as html;

@JS()
external JSObject fresh(String name);

void show(String name, Object? Function() f) {
  String r;
  try {
    final o = f();
    r = '$o | ${o.toString()} | ${[o]} | ${o.runtimeType} | ${Error.safeToString(o)}';
  } catch (e) {
    r = 'threw $e';
  }
  print('$name: $r');
}

void main() {
  print((fresh('MouseEvent') as Object) is html.MouseEvent);
  for (final n in ['Event', 'EventTarget', 'UIEvent', 'MouseEvent', 'KeyboardEvent', 'Node', 'Element', 'HTMLElement', 'HTMLDivElement', 'HTMLUnknownThing', 'Text', 'Document', 'HTMLDocument', 'Storage', 'CSSStyleDeclaration', 'DOMTokenList', 'NodeList', 'Location', 'Blob', 'File', 'ImageData', 'IDBDatabase', 'SVGElement', 'AudioParam', 'WebGLProgram', 'FutureNative']) {
    show(n, () => fresh(n));
  }
}
