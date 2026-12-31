// The text of native objects whose class has no `toString` of its own: the ones
// of dart:typed_data, the ones of dart:html and its relatives, and the ones that
// no class of the program describes, which keep the JavaScript text.
// ignore_for_file: deprecated_member_use, unnecessary_type_check
import 'dart:html' as html;
import 'dart:indexed_db' as idb;
import 'dart:js_interop';
import 'dart:typed_data';
import 'dart:web_audio' as audio;
import 'dart:web_gl' as gl;

/// An object of the browser class `name` (`native_object_text.cjs`).
@JS()
external JSObject fresh(String name);

@JS('eval')
external JSAny? evaluate(String source);

class Plain {}

void show(String name, Object? object) {
  final dynamic untyped = object;
  print('$name: $object | ${object.toString()} | ${untyped.toString()} | ${[object]}');
}

void main() {
  show('buffer', Uint8List(4).buffer);
  show('data', ByteData(4));
  show('data view', ByteData.view(Uint8List(8).buffer, 2));
  final readOnly = ByteData(4).asUnmodifiableView();
  show('read-only data', readOnly);
  for (final view in <TypedData>[readOnly, Uint8List(4).asUnmodifiableView()]) {
    show('read-only buffer', view.buffer);
    print('${view.buffer.runtimeType} ${Error.safeToString(view.buffer)}');
    print('${view.buffer.asByteData()} ${view.buffer.asUint8List()}');
  }
  for (final object in [ByteData(4), Uint8List(4).buffer]) {
    print(Error.safeToString(object));
  }
  print('${readOnly.runtimeType} ${ByteData(1).runtimeType} ${Uint8List(1).buffer.runtimeType}');
  final lists = <TypedData>[
    Int8List(1).asUnmodifiableView(),
    Uint8List(1).asUnmodifiableView(),
    Uint8ClampedList(1).asUnmodifiableView(),
    Int16List(1).asUnmodifiableView(),
    Uint16List(1).asUnmodifiableView(),
    Int32List(1).asUnmodifiableView(),
    Uint32List(1).asUnmodifiableView(),
    Float32List(1).asUnmodifiableView(),
    Float64List(1).asUnmodifiableView(),
    Int32x4List(1).asUnmodifiableView(),
    Float32x4List(1).asUnmodifiableView(),
    Float64x2List(1).asUnmodifiableView(),
  ];
  for (final list in lists) {
    print('${list.runtimeType} $list');
  }
  // The list of tear-offs, as a value.
  print([for (final object in <Object>[ByteData(1), Uint8List(1).buffer]) object.toString].map((f) => f()).toList());

  final Object event = fresh('MouseEvent');
  print([
    event is html.Event,
    event is html.EventTarget,
    event is html.UIEvent,
    event is html.MouseEvent,
    event is html.KeyboardEvent,
    event is html.Node,
    event is html.Element,
    event is html.DivElement,
    event is html.Text,
    event is html.HtmlDocument,
    event is html.CssStyleDeclaration,
    event is html.DomTokenList,
    event is html.Location,
    event is html.Blob,
    event is html.ImageData,
    event is idb.Database,
    event is audio.AudioParam,
    event is gl.Program,
  ]);
  for (final name in [
    'Event', 'EventTarget', 'UIEvent', 'MouseEvent', 'KeyboardEvent', 'Node',
    'Text', 'HTMLDocument', 'CSSStyleDeclaration', 'DOMTokenList', 'Blob',
    'ImageData', 'IDBDatabase', 'AudioParam', 'WebGLProgram',
  ]) {
    show(name, fresh(name));
  }
  // Classes with a `toString` of their own.
  for (final name in ['HTMLDivElement', 'Location']) {
    final Object object = fresh(name);
    print('$name: $object | ${object.toString()} | ${[object]}');
  }
  // Objects that no class describes.
  for (final source in [
    '({a: 1})',
    '({toString() { return "mine"; }})',
    'new Map()',
    'Promise.resolve(1)',
    '/a/g',
    'new (class Mine {})()',
  ]) {
    final Object? object = evaluate(source);
    print('$source: $object | ${object.toString()} | ${[object]}');
  }
  final Object unknown = fresh('NoClassOfDart');
  print('$unknown ${Plain()} ${<int, Object>{1: unknown}}');
}
