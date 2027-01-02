# H21: conversions of dart:js_interop, each Dart value and each JavaScript value through each one
js={'num':'1','dbl':'1.5','neg0':'-0','nan':'NaN','big':'1e21','str':"'s'",'t':'true','nul':'null','und':'undefined','obj':'({a: 1})','arr':'[1, "x", null, undefined, {a: 1}]','ints':'[1, 2]','hole':'[1, , 3]','fn':'(function(a, b) { return [arguments.length, a, b]; })','arrow':'((a) => a)','sym':'Symbol("q")','bigi':'10n','date':'new Date(0)','map':'new Map([[1, 2]])','u8':'new Uint8Array([1, 2])','i8':'new Int8Array([1, 2])','f32':'new Float32Array([1, 2])','f64':'new Float64Array([1, 2])','u8c':'new Uint8ClampedArray([1, 2])','i64':'new BigInt64Array(1)','dv':'new DataView(new ArrayBuffer(2))','ab':'new ArrayBuffer(2)','prom':'Promise.resolve(1)','rej':'Promise.reject(1)','err':'new Error("e")','nop':'Object.create(null)','boxn':'new Number(1)','boxs':'new String("s")','re':'/a/g','fr':'Object.freeze([1])','px':'new Proxy([1], {})','gen':'(function*() { yield 1; })()','cls':'(class K { m() { return 1; } })','inst':'new (class K { get x() { return 3; } })()'}
types=['JSNumber','JSString','JSBoolean','JSObject','JSArray','JSFunction','JSAny','JSBigInt','JSSymbol','JSPromise','JSUint8Array','JSTypedArray','JSArrayBuffer','JSDataView','JSFloat32Array','JSExportedDartFunction','JSBoxedDartObject']
dart=['int','double','num','String','bool','List','List<int>','Map','Function','Object','Iterable','Comparable','Uint8List','Int8List','Float32List','Float64List','TypedData','ByteData','ByteBuffer','Future','DateTime','RegExp','BigInt','Symbol','Error','Exception','Record','Set','Null','Type','Enum']
p=["import 'dart:js_interop';","import 'dart:js_interop_unsafe';","import 'dart:typed_data';","@JS() external JSAny? make(String s);","""
String show(Object? v) { if (v is int) return 'int $v'; if (v is double) return 'double $v'; if (v is String) return 'String $v'; if (v is bool) return 'bool $v'; if (v == null) return 'null'; if (v is List) return 'List ${v.length} ${v.map(show).join(' ')}'; if (v is Map) return 'Map ${v.length}'; return 'object'; }
void t(String n, Object? Function() f) { String r; try { r = show(f()); } catch (e) { r = e is TypeError ? 'TypeError' : e is NoSuchMethodError ? 'NSM' : e is RangeError ? 'RangeError' : 'error'; } print('$n: $r'); }
T cast<T>(Object? v) => v as T;
bool test<T>(Object? v) => v is T;
void main() { for (final k in names) { one(k, make(k)); } }
"""]
p.append("const names = ["+', '.join(f"'{k}'" for k in js)+"];")
b=["void one(String n, JSAny? v) { final Object? o = v; dynamic d = v;"]
for x in types: b.append(f"  t('$n isA {x}', () => v.isA<{x}>()); t('$n isA {x}?', () => v.isA<{x}?>());")
for x in dart: b.append(f"  t('$n is {x}', () => o is {x}); t('$n as {x}', () => show(o as {x})); t('$n is T {x}', () => test<{x}>(o)); t('$n as T {x}', () => show(cast<{x}>(o)));")
b.append("""
  t('$n dartify', () => v.dartify()); t('$n dartify map', () { final m = v.dartify(); return m is Map ? m.keys.join(',') + m.values.map(show).join(',') : 'no'; });
  t('$n typeofEquals', () => v.typeofEquals('object')); t('$n instanceof', () => v.instanceOfString('Array')); t('$n instanceof Object', () => v.instanceOfString('Object'));
  t('$n isNull', () => v.isNull); t('$n isUndefined', () => v.isUndefined); t('$n isDefinedAndNotNull', () => v.isDefinedAndNotNull); t('$n isTruthy', () => v.isTruthy); t('$n not', () => v.not.toDart); t('$n ==', () => v == v); t('$n == null', () => v == null);
  t('$n toDartInt', () => (v as JSNumber).toDartInt); t('$n toDartDouble', () => (v as JSNumber).toDartDouble); t('$n toDart str', () => (v as JSString).toDart); t('$n toDart bool', () => (v as JSBoolean).toDart); t('$n toDart arr', () => (v as JSArray).toDart.length);
  t('$n has', () => (v as JSObject).has('a')); t('$n []', () => (v as JSObject)['a'].dartify()); t('$n []=', () { (v as JSObject)['zz'] = 5.toJS; return (v as JSObject)['zz'].dartify(); }); t('$n hasOwn', () => (v as JSObject).hasProperty('a'.toJS).toDart); t('$n delete', () => (v as JSObject).delete('a'.toJS).toDart);
  t('$n call0', () => (v as JSFunction).callAsFunction().dartify()); t('$n call1', () => (v as JSFunction).callAsFunction(null, 1.toJS).dartify()); t('$n call n', () => (v as JSFunction).callAsFunction(null, null, 2.toJS).dartify()); t('$n new', () => (v as JSFunction).callAsConstructor<JSObject>().isA<JSObject>());
  t('$n str', () => v is String || v is num || v is bool ? '$v' : '-'); t('$n hash', () => v.hashCode == v.hashCode); t('$n switch', () => switch (o) { int() => 'i', double() => 'd', String() => 's', bool() => 'b', List() => 'l', null => 'n', Function() => 'f', _ => 'o' });
  t('$n dyn length', () => d.length); t('$n dyn toString', () => d.toString() is String); t('$n dyn ==', () => d == 1); t('$n jsify', () => o.jsify().isA<JSObject>()); t('$n box', () => (o ?? 1).toJSBox.toDart == o);
}""")
open('t/H21.dart','w').write('\n'.join(p+b)+'\n')
open('t/H21.cjs','w').write("const made = {"+', '.join(f"{k}: () => {v}" for k,v in js.items())+"};\nprocess.on('unhandledRejection', () => {});\nglobalThis.make = k => made[k]();\n")
