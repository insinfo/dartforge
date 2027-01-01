// diverge-ddc: `dart:js_interop` only exists on the web; the reference is the DDC.
// prod-follows-dart2js: DDC reads its own members in an object of JavaScript,
// and a `Proxy` answers any value for them.
// What is an object, a list and a function of JavaScript, asked in every way:
// a `Proxy` that invents members or its prototype, and lists whose prototype is
// frozen, changed or only inherited.
//
// diverge, on purpose, so they are not here but in `native_classes.rs`
// (`bytes_that_dart2js_answers_otherwise`): a `Proxy` of bytes is no list, and
// in dart2js it is one only after the program used other bytes; bytes of
// another window with a frozen prototype are a list, and in dart2js each use of
// them throws.
import 'dart:collection';
import 'dart:js_interop';
import 'dart:typed_data';

@JS('eval')
external JSAny? evaluate(String source);

class Box {
  @override
  bool operator ==(Object other) => other is Box;
  @override
  int get hashCode => 1;
  @override
  String toString() => 'Box';
}

// dart2js keeps what it learns of a prototype: an object that only inherits from
// bytes, asked first, would take the bytes after it out of the lists.
const sources = {
  'plain object': '({})',
  'without a prototype': 'Object.create(null)',
  'bytes': 'new Uint8Array([1, 2])',
  'floats': 'new Float64Array([1.5, 2])',
  'bytes of a subclass': 'new (class Mine extends Uint8Array {})(2)',
  'proxy': 'new Proxy({}, {})',
  'proxy of 1': 'new Proxy({}, {get: () => 1})',
  'proxy of true': 'new Proxy({}, {get: () => true})',
  'proxy of a function': 'new Proxy({}, {get: () => () => true})',
  'proxy of an array': 'new Proxy([1, 2], {})',
  'callable proxy': 'new Proxy(function() {}, {})',
  'callable proxy of 1': 'new Proxy(function() {}, {get: () => 1})',
  'callable proxy of an object': 'new Proxy(function() {}, {get: () => ({})})',
  'its prototype throws':
      'new Proxy({}, {getPrototypeOf() { throw new Error("p"); }})',
  'its prototype is the one of Array':
      'new Proxy({}, {getPrototypeOf: () => Array.prototype})',
  'its prototype is null': 'new Proxy({}, {getPrototypeOf: () => null})',
  'its prototype changes':
      '(() => { let n = 0; return new Proxy({}, {getPrototypeOf: () => n++ % 2 ? Array.prototype : null}); })()',
  'its own members are invented':
      'new Proxy({}, {getOwnPropertyDescriptor: () => ({value: 1, configurable: true})})',
  'object over an array': 'Object.create([1, 2])',
  'object over bytes': 'Object.create(new Uint8Array(2))',
  'array of a subclass': 'new (class Mine extends Array {})(1, 2)',
  'array of a frozen class':
      '(() => { class Mine extends Array {} Object.freeze(Mine.prototype); return new Mine(1, 2); })()',
  'function': '(function() {})',
  'prototype of Array': 'Array.prototype',
};

void answer(String name, Object? Function() f) {
  String text;
  try {
    text = '${f()}';
  } catch (e) {
    text = 'throws ${e is TypeError ? 'a TypeError' : 'another error'}';
  }
  print('  $name: $text');
}

void show(Object v) {
  answer(
      'kinds',
      () => [
            v is List, v is List<int>, v is Uint8List, v is TypedData, //
            v is ByteBuffer, v is Iterable, v is Map, v is Box, v is Function,
            v is String, v is num, v is Comparable, v is JSObject,
          ].map((b) => b ? 1 : 0).join());
  answer('==', () => '${v == v} ${v == Box()} ${Box() == v} ${v == 1}');
  answer('as List', () => (v as List).length);
  answer('in a set', () => {v}.contains(v));
  answer('in a map', () => <Object?, int>{v: 7, Box(): 8}[v]);
  answer('in a hash map', () => (HashMap<Object?, int>()..[v] = 7)[v]);
  answer('in a list', () => <Object?>[1, v].indexOf(v));
  answer('hashCode', () => v.hashCode == v.hashCode);
  answer('runtimeType', () => v.runtimeType == v.runtimeType);
  answer('its text', () => v is List ? 'a list' : v.runtimeType);
  answer('toString', () => v.toString());
  answer('interpolated', () => '$v');
  answer('dynamic', () => (v as dynamic).toString());
  answer('tear-off', () => (v.toString)());
  answer('elements', () => [for (final Object? e in v as List) e]);
  answer('mapped', () => (v as List).map((e) => '<$e>').join('-'));
}

void main() {
  sources.forEach((name, source) {
    print(name);
    show(evaluate(source)!);
  });
  // The same questions to objects of Dart, in a program that has the others.
  print('objects of Dart');
  show(Box());
  show(<int>[1, 2]);
  show(Uint8List.fromList([1, 2]));
  show('text');
  // A list of JavaScript that Dart makes, reads and writes.
  answer('from Dart', () {
    final list = [1.toJS, 2.toJS].toJS.toDart;
    list[0] = 3.toJS;
    return '$list ${list.length} ${list.contains(3.toJS)}';
  });
  // The text of an array that has not the members of Dart, or invents them.
  for (final source in [
    'new Proxy([1, 2], {get: () => 1})',
    'Object.setPrototypeOf([1, null, "a", undefined], null)',
    '(() => { const a = [1, [2]]; a.push(a); return a; })()',
    '(() => { const a = [1]; a.push(a); return Object.setPrototypeOf(a, null); })()',
  ]) {
    final Object v = evaluate(source)!;
    answer('array', () => '$v ${v.toString()} ${(v.toString)()} ${v == v}');
    answer('is a list', () => v is List);
  }
}
