// The text of native objects without dart:html.
import 'dart:js_interop';
import 'dart:typed_data';

@JS()
external JSObject fresh(String name);
@JS('eval')
external JSAny? evaluate(String s);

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
  show('buffer', () => Uint8List(4).buffer);
  show('data', () => ByteData(4));
  show('data view', () => ByteData.view(Uint8List(8).buffer, 2));
  show('unmodifiable data', () => ByteData(4).asUnmodifiableView());
  show('unmodifiable list', () => Uint8List(2).asUnmodifiableView());
  show('list', () => Uint8List(2));
  show('int32x4 list', () => Int32x4List(1));
  show('js buffer', () => evaluate('new ArrayBuffer(3)'));
  show('js data view', () => evaluate('new DataView(new ArrayBuffer(3))'));
  show('js bytes', () => evaluate('new Uint8Array(3)'));
  show('js shared', () => evaluate('new SharedArrayBuffer(3)'));
  show('js big list', () => evaluate('new BigInt64Array(1)'));
  show('js object', () => evaluate('({a: 1})'));
  show('js object with text', () => evaluate('({toString() { return "mine"; }})'));
  show('js array', () => evaluate('[1, 2]'));
  show('js function', () => evaluate('(function f() {})') is JSFunction);
  show('js map', () => evaluate('new Map()'));
  show('js set', () => evaluate('new Set()'));
  show('js date', () => evaluate('new Date(0).constructor === Date'));
  show('js promise', () => evaluate('Promise.resolve(1)'));
  show('js regexp', () => evaluate('/a/g'));
  show('js symbol', () => evaluate('Symbol("s")'));
  show('js bigint', () => evaluate('10n'));
  show('js error', () => evaluate('new Error("e")'));
  show('js class', () => evaluate('new (class Mine {})()'));
  show('js no prototype', () => evaluate('Object.create({})'));
  for (final n in ['Event', 'EventTarget', 'MouseEvent', 'HTMLDivElement', 'Text', 'Document', 'Storage', 'CSSStyleDeclaration', 'NodeList', 'Blob', 'FutureNative', 'null-prototype']) {
    show('dom $n', () => fresh(n));
  }
}
