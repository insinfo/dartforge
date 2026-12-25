// dart:html and its relatives with every class of the list used.
import 'dart:js_interop';
import 'dart:typed_data';
import 'dart:html' as html;
import 'dart:indexed_db' as idb;
import 'dart:svg' as svg;
import 'dart:web_audio' as audio;
import 'dart:web_gl' as gl;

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
  Object o = fresh('MouseEvent');
  print(o is html.Event);
  print(o is html.EventTarget);
  print(o is html.MouseEvent);
  print(o is html.KeyboardEvent);
  print(o is html.Node);
  print(o is html.Element);
  print(o is html.HtmlElement);
  print(o is html.DivElement);
  print(o is html.Text);
  print(o is html.Document);
  print(o is html.HtmlDocument);
  print(o is html.Storage);
  print(o is html.CssStyleDeclaration);
  print(o is html.DomTokenList);
  print(o is html.NodeList);
  print(o is html.Location);
  print(o is html.Blob);
  print(o is html.File);
  print(o is html.ImageData);
  print(o is idb.Database);
  print(o is svg.SvgElement);
  print(o is audio.AudioParam);
  print(o is gl.Program);
  for (final n in ['Event', 'EventTarget', 'UIEvent', 'MouseEvent', 'KeyboardEvent', 'Node', 'Element', 'HTMLElement', 'HTMLDivElement', 'HTMLUnknownThing', 'Text', 'Document', 'HTMLDocument', 'Storage', 'CSSStyleDeclaration', 'DOMTokenList', 'NodeList', 'Location', 'Blob', 'File', 'ImageData', 'IDBDatabase', 'SVGElement', 'AudioParam', 'WebGLProgram', 'FutureNative']) {
    show(n, () => fresh(n));
  }
  show('buffer', () => Uint8List(4).buffer);
  show('data', () => ByteData(4));
}
