// JS190, JS191: what an object of JavaScript is, when its properties lie. The lines
// `D first`, `D real after`, both `D mixed`, `E plain`, `F once` and `F kinds` are not the
// ones of dart2js.
import 'dart:js_interop';
import 'dart:typed_data';

@JS('eval')
external JSAny evaluate(String source);
@JS()
external JSAny other(String source);
@JS()
external JSAny alone(String source);
@JS()
external int depth(JSAny o);
@JS()
external bool samePrototype(JSAny a, JSAny b);

@pragma('dart2js:never-inline')
List<Object?> converted(dynamic value) {
  final List<Object?> result = value;
  return result;
}

@pragma('dart2js:never-inline')
Object? any(Object? value) => value;

void check(String label, Object? Function() body) {
  String text;
  try {
    text = '${body()}';
  } catch (e) {
    text = e is TypeError ? 'TypeError' : e is ConcurrentModificationError ? 'modified' : e is NoSuchMethodError ? 'missing' : 'throws';
  }
  print('$label: $text');
}

Object js(String s) => evaluate('($s)');

void main() {
  const symbols = 'get(t, k, r) { if (typeof k === "symbol") throw Error("symbol"); return Reflect.get(t, k, r); }';
  // Proxies of an array.
  check('A is List', () => js('new Proxy([1], {$symbols})') is List);
  check('A prototype throws', () => js('new Proxy([1], {getPrototypeOf() { throw Error("no"); }})') is List);
  check('A is Iterable', () => js('new Proxy([1], {$symbols})') is Iterable);
  // Proxies of a function.
  Object f() => js('new Proxy(function() {}, {get: () => 1})');
  Object g() => js('new Proxy(function() {}, {$symbols})');
  check('B', () { final a = f(), b = f(); return '${a == a} ${a == b} ${{a, b}.length}'; });
  check('B throws', () { final a = g(), b = g(); return '${a == a} ${a == b}'; });
  check('B is Function', () => '${f() is Function} ${g() is Function}');
  check('B is void Function()', () => '${f() is void Function()} ${g() is void Function()}');
  check('B is String', () => '${f() is String} ${g() is String}');
  check('B text', () => '${'${f()}' == '${js('function() {}')}'}');
  // A tag that is not true.
  check('C', () { final x = js('Object.create({[Symbol.toStringTag]: "Uint8Array"})'); return '${x is Uint8List} ${x is List} ${x is TypedData}'; });
  // One object with a wrong tag does not change the class of the others.
  check('D first', () {
    final x = other('globalThis.first = new (class Mine extends Uint8Array { get [Symbol.toStringTag]() { return "Float64Array"; } })([7])');
    return '${x is Float64List} ${x is Uint8List}';
  });
  check('D second', () { final Object x = other('new Uint8Array([8])'); return '${x is Uint8List} ${x is Float64List} $x'; });
  check('D inherits first', () { final Object x = other('Object.create(Uint16Array.prototype)'); return '${x is List} ${x is Uint16List}'; });
  check('D real after', () { final Object x = other('new Uint16Array([8])'); return '${x is List} ${x is Uint16List} $x'; });
  // The prototype is the one of another kind, which has its members already.
  check('D mixed', () {
    final Object y = other('new Int8Array([3])');
    final a = '${y is Int8List}';
    final Object x = other('Object.setPrototypeOf(new Float32Array([1.5]), Int8Array.prototype)');
    return '$a ${x is Float32List} ${x is Int8List} ${y is Int8List} ${y is Float32List} $y';
  });
  check('D mixed here', () {
    final Object y = js('new Uint32Array([3])');
    final a = '${y is Uint32List}';
    final x = converted(js('Object.setPrototypeOf(new Float32Array([1.5, 2.5]), Uint32Array.prototype)'));
    return '$a ${x is Float32List} ${x is Uint32List} ${x.sublist(1)} ${y is Uint32List} ${y is Float32List} $y';
  });
  check('D under an array', () { final Object x = js('Object.setPrototypeOf(new Float32Array([1.5]), Array.prototype)'); return '${x is List} ${x is Float32List}'; });
  check('D big', () { final Object x = js('new BigInt64Array(1)'); return '${x is List} ${x is TypedData}'; });
  // A hash code that the object does not keep.
  check('E', () {
    final x = js('(() => { let n = 0; return new Proxy({}, {get(t, k) { return typeof k === "symbol" || k.startsWith("\$") ? (n++ >> 1) : t[k]; }}); })()');
    return x.hashCode == x.hashCode;
  });
  check('E in threes', () {
    final x = js('(() => { let n = 0; return new Proxy({}, {get(t, k) { if (typeof k !== "symbol") return t[k]; ++n; return n % 3 === 0 ? undefined : Math.ceil(n / 3); }}); })()');
    return x.hashCode == x.hashCode;
  });
  check('E another each time', () {
    final x = js('(() => { let n = 0; return new Proxy({}, {get: (t, k) => typeof k === "symbol" ? ++n : t[k]}); })()');
    final first = x.hashCode, set = {x}, map = {x: 1};
    return '${[for (var i = 0; i < 9; i++) x.hashCode].every((h) => h == first)} ${set.contains(x)} ${map[x]}';
  });
  check('E plain', () { final x = js('{}'); return '${x.hashCode == x.hashCode} ${identityHashCode(x) == x.hashCode}'; });
  check('E frozen', () { final x = js('Object.freeze({})'); return x.hashCode == x.hashCode; });
  check('E kept', () {
    final keys = [js('{}'), js('Object.freeze({})'), js('Object.seal({})'), js('function() {}'), js('new Proxy({}, {get: () => () => 7})'),
      js('new Proxy({}, {set() { throw Error("no"); }})'), js('new Proxy({}, {defineProperty: () => false})'), js('Object.create(null)'), js('new (class A {})()'), other('({})'), other('[1]')];
    final set = {...keys}, map = {for (final k in keys) k: k};
    return '${set.length} ${keys.every(set.contains)} ${keys.every((k) => identical(map[k], k))} ${keys.where((k) => !identical(map[k], k)).length}';
  });
  check('E below', () {
    final x = js('(() => globalThis.above = {})()'), y = js('{}'), h = x.hashCode, below = js('Object.create(above)');
    return '${{x, y, below}.length} ${below.hashCode == below.hashCode} ${h == x.hashCode}';
  });
  // Arrays without the members of Dart.
  check('F', () => js('(() => { const a = [1, 2]; Object.defineProperty(a, 0, {configurable: true, get() { a.length = 0; return 1; }}); return Object.setPrototypeOf(a, null); })()'));
  check('F plain', () => js('Object.setPrototypeOf([1, [2]], null)'));
  check('F itself', () => js('(() => { const a = [1]; a.push(a); return Object.setPrototypeOf(a, null); })()'));
  String members(Object x) => x is List ? '${x.last} ${x.reversed.toList()} ${x.map((e) => e).length}' : 'no';
  check('F members', () => members(js('Object.setPrototypeOf([1, 2], null)')));
  check('F plain prototype', () => members(js('Object.setPrototypeOf([1, 2], {})')));
  check('F of another realm', () => members(other('Object.setPrototypeOf([1, 2], null)')));
  // What gives the members to such an array is put over its prototype once.
  check('F once', () {
    final a = evaluate('Object.setPrototypeOf([1], null)'), b = evaluate('Object.setPrototypeOf([1, 2], null)');
    final Object x = a, y = b;
    final before = depth(a);
    return '$before ${x is List} ${depth(a)} ${(y as List).last} ${samePrototype(a, b)} ${x is Iterable} ${depth(a)}';
  });
  check('F kinds', () {
    final a = evaluate('Object.setPrototypeOf(new Float32Array([1.5]), null)');
    final b = evaluate('Object.setPrototypeOf(new Int8Array([-1]), null)');
    final c = evaluate('Object.setPrototypeOf(new Float32Array([2.5]), null)');
    final Object x = a, y = b, z = c;
    return '${(x as Float32List).last} ${(y as Int8List).last} ${(z as Float32List).last} ${samePrototype(a, c)} ${samePrototype(a, b)}';
  });
  // `noSuchMethod`.
  check('G', () => (js('new Proxy({}, {get: () => () => 7})') as dynamic).noSuchMethod(Invocation.getter(#missing)));
  check('G static', () => js('new Proxy({}, {get: () => () => 7})').noSuchMethod(Invocation.getter(#missing)));
  check('G array', () => js('[1]').noSuchMethod(Invocation.getter(#missing)));
  check('G torn', () {
    final o = js('new Proxy({}, {get: () => () => 7})'), p = js('{}');
    final torn = o.noSuchMethod, equal = '${torn == o.noSuchMethod} ${torn == p.noSuchMethod}';
    try {
      return '${torn(Invocation.getter(#missing))} $equal';
    } on NoSuchMethodError {
      return 'missing $equal';
    }
  });
  check('G text', () {
    final o = js('{}'), p = js('{}');
    final torn = o.toString;
    return '${torn == o.toString} ${torn == p.toString} ${any(torn) is String Function()}';
  });
  // Lists of another realm that come in by other tests, each of a realm of its own.
  check('H Iterable', () { final Object x = alone('[1, 2]'); return x is Iterable ? '${x.first} ${x.length} ${x.map((e) => e).toList()}' : 'no'; });
  check('H List<Object?>', () { final Object x = alone('[1, 2]'); return x is List<Object?> ? '${x.first} ${x.reversed.toList()}' : 'no'; });
  check('H List<int>', () { final Object x = alone('[1, 2]'); return '${x is List<int>} ${x is List<String>}'; });
  check('H as Iterable', () => ((alone('[3, 4]') as Object) as Iterable).last);
  check('H int view', () { final Object x = alone('new Int32Array([5, 6])'); return x is Iterable<int> ? '${x.first} ${x.last}' : 'no'; });
  check('H TypedData', () { final Object x = alone('new Int16Array([5, 6])'); return x is TypedData ? '${x.lengthInBytes} ${x.elementSizeInBytes}' : 'no'; });
  check('H data view', () { final Object x = alone('new DataView(new ArrayBuffer(3))'); return x is ByteData ? '${x.lengthInBytes}' : 'no'; });
  check('H buffer', () { final Object x = alone('new ArrayBuffer(3)'); return x is ByteBuffer ? '${x.lengthInBytes}' : 'no'; });
  check('H Array.prototype', () { final x = js('Array.prototype'); return '${x is List} $x ${x == x}'; });
  check('H Array.prototype, dynamic', () { dynamic x = js('Array.prototype'); return '${x.isEmpty} ${x.length} ${x.toList()}'; });
  check('H revoked', () => js('(() => { const r = Proxy.revocable([], {}); r.revoke(); return r.proxy; })()') is List);
  check('H dynamic', () { dynamic x = alone('[7, 8]'); return '${x.length} ${x[1]} ${x.first}'; });
  check('H toDart', () { final x = (alone('new Uint8Array([9, 9, 1])') as JSUint8Array).toDart; return '${x.length} ${x.first} ${x.sublist(1)} ${x.toSet()}'; });
  // A prototype that is above itself.
  check('J its own prototype', () {
    final Object x = js('(() => { const c = new Proxy({}, {getPrototypeOf: () => c}); let n = 0; return new Proxy([7], {getPrototypeOf: () => n++ === 0 ? null : c}); })()');
    return x is List;
  });
  // A proxy that does not know the names of Dart.
  check('J unknown names', () {
    dynamic x = js('new Proxy([3, 1], {get: (t, k) => typeof k === "symbol" ? undefined : t[k]})');
    return '${x.length} ${x.isEmpty}';
  });
  check('J no length', () => js('new Proxy([], {get: (t, k) => k === "length" ? -1 : undefined})'));
  check('J frozen', () { final x = js('Object.freeze({})'); return x.hashCode; });
  // The functions of Dart.
  final fs = <Object>[main, 'a'.toString, [1].add, (int x) => x];
  check('I', () => '${fs[1] == 'a'.toString} ${fs[0] == main} ${fs[3] == fs[3]} ${fs[3] is int Function(int)} ${fs[0] is void Function()} ${{for (final f in fs) f}.length}');
}
