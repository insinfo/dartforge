// Values of JavaScript that hide what they are: each answer is the one of dart2js.
import 'dart:js_interop';
import 'dart:typed_data';

@JS('eval')
external JSAny? evaluate(String source);
@JS()
external JSAny? other(String source);

class Box {
  @override
  bool operator ==(Object other) => other is Box;
  @override
  int get hashCode => 1;
}

void answer(String name, Object? Function() f) {
  String text;
  try {
    text = '${f()}';
  } catch (e) {
    text = 'throws ${e is TypeError ? 'TypeError' : e is Error ? 'Error' : 'another'}';
  }
  print('  $name: $text');
}

/// The one case of this run: an object changes what dart2js says of the next ones.
final int only = (evaluate('globalThis.only') as JSNumber).toDartInt;
int cases = 0;

void check(String name, JSAny? Function() make) {
  if (cases++ != only) return;
  print(name);
  final Object? v;
  try {
    v = make();
  } catch (e) {
    print('  make throws');
    return;
  }
  answer('== itself', () => v == v);
  answer('== Box', () => v == Box());
  answer('Box ==', () => Box() == v);
  answer('is List', () => v is List);
  answer('is List<int>', () => v is List<int>);
  answer('is Uint8List', () => v is Uint8List);
  answer('is TypedData', () => v is TypedData);
  answer('is ByteBuffer', () => v is ByteBuffer);
  answer('is Iterable', () => v is Iterable);
  answer('is Box', () => v is Box);
  answer('is Function', () => v is Function);
  answer('is String', () => v is String);
  answer('is Comparable', () => v is Comparable);
  answer('is JSObject', () => v is JSObject);
  answer('as List', () => (v as List).length);
  answer('in a set', () => <Object?>{v}.contains(v));
  answer('in a map', () => <Object?, int>{v: 7}[v]);
  answer('in a list', () => [1, v].indexOf(v));
  answer('hashCode', () => v.hashCode == v.hashCode);
  answer('runtimeType', () => v.runtimeType == v.runtimeType);
  answer('text', () => v.toString());
  answer('interpolated', () => '$v');
  answer('dynamic length', () => (v as dynamic).length);
  answer('dynamic call', () => (v as dynamic).toString());
  answer('text as a value', () => (v.toString)());
  answer('for each', () {
    var n = 0;
    (v as List).forEach((_) => n++);
    return n;
  });
  answer('join', () => (v as Iterable).join('-'));
}

void main() {
  // dart2js builds its table of native classes at the first object, and a proxy there makes it throw.
  final Object? ordinary = evaluate('({})');
  if (ordinary is List || ordinary == only) print('no');
  const sources = {
    'plain object': '({})',
    'null prototype': 'Object.create(null)',
    'proxy of 1': 'new Proxy({}, {get: () => 1})',
    'proxy of true': 'new Proxy({}, {get: () => true})',
    'proxy of a function': 'new Proxy({}, {get: () => () => true})',
    'proxy of an array': 'new Proxy([1, 2], {})',
    'proxy of an array of 1': 'new Proxy([1, 2], {get: () => 1})',
    'proxy of bytes': 'new Proxy(new Uint8Array(2), {})',
    'callable proxy': 'new Proxy(function() {}, {})',
    'callable proxy of 1': 'new Proxy(function() {}, {get: () => 1})',
    'getPrototypeOf throws': 'new Proxy({}, {getPrototypeOf() { throw new Error("p"); }})',
    'getPrototypeOf is the one of Array': 'new Proxy({}, {getPrototypeOf: () => Array.prototype})',
    'getPrototypeOf is null': 'new Proxy({}, {getPrototypeOf: () => null})',
    'getPrototypeOf changes': '(() => { let n = 0; return new Proxy({}, {getPrototypeOf: () => n++ % 2 ? Array.prototype : null}); })()',
    'revoked proxy': '(() => { const r = Proxy.revocable({}, {}); r.revoke(); return r.proxy; })()',
    'own property in a proxy': 'new Proxy({}, {getOwnPropertyDescriptor: () => ({value: 1, configurable: true})})',
    'object over an array': 'Object.create([1, 2])',
    'object over bytes': 'Object.create(new Uint8Array(2))',
    'array without a prototype': 'Object.setPrototypeOf([1, 2], null)',
    'array of a subclass': 'new (class Mine extends Array {})(1, 2)',
    'bytes of a subclass': 'new (class Mine extends Uint8Array {})(2)',
    'bytes': 'new Uint8Array([1, 2])',
    'buffer': 'new ArrayBuffer(2)',
    'view': 'new DataView(new ArrayBuffer(2))',
    'date': 'new Date(0)',
    'frozen object': 'Object.freeze({})',
    'object of a text': 'new String("a")',
    'object of a number': 'new Number(-0)',
    'symbol': 'Symbol("a")',
    'big integer': 'BigInt(1)',
    'callable proxy of an object': 'new Proxy(function() {}, {get: () => ({})})',
    'proxy of an object of it': 'new Proxy({}, {get: (t, n, r) => r})',
    'object of a class with its text': 'new (class { toString() { return "own"; } })()',
    'prototype of Array': 'Array.prototype',
    'prototype of Uint8Array': 'Uint8Array.prototype',
  };
  for (final MapEntry(:key, :value) in sources.entries) {
    check(key, () => evaluate(value));
  }
  const foreign = {
    'array': '[1, 2]',
    'bytes': 'new Uint8Array([1, 2])',
    'clamped': 'new Uint8ClampedArray([1, 2])',
    'floats': 'new Float32Array([1, 2])',
    'big': 'new BigInt64Array(1)',
    'buffer': 'new ArrayBuffer(2)',
    'view': 'new DataView(new ArrayBuffer(2))',
    'object': '({})',
    'date': 'new Date(0)',
    'function': '(function() {})',
    'array of a subclass': 'new (class Mine extends Array {})(1, 2)',
    'array with a tag': '(() => { const a = [1, 2]; a[Symbol.toStringTag] = "Node"; return a; })()',
    'arguments': '(function() { return arguments; })(1, 2)',
  };
  for (final MapEntry(:key, :value) in foreign.entries) {
    check('foreign $key', () => other(value));
  }
  check('foreign frozen array', () => other('Object.freeze(Array.prototype); [1, 2]'));
  check('foreign frozen bytes', () => other('Object.freeze(Uint8Array.prototype); new Uint8Array([1, 2])'));
  check('foreign array with another constructor', () => other2('Array.prototype.constructor = Date; [1, 2]'));
  check('foreign array without a constructor', () => other2('delete Array.prototype.constructor; [1, 2]'));
  if (only >= cases) print('@@DONE $cases');
}

@JS()
external JSAny? other2(String source);
