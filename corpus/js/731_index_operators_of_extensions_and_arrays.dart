// diverge-ddc: `dart:js_interop` only exists on the web; the reference is the DDC.
// External `[]` and `[]=` of a JavaScript array, of an extension type over it,
// and of an extension; an operator with a body next to an external one; the
// order in which receiver, index and value are evaluated.
import 'dart:js_interop';

extension type Table(JSObject _) implements JSObject {
  external int operator [](int index);
  external void operator []=(int index, int value);
}

extension type Bag(JSObject _) implements JSObject {}

extension Slots on Bag {
  external int? operator [](String key);
  external void operator []=(String key, int? value);
}

extension type Wrapped(JSArray<JSNumber> _) implements JSArray<JSNumber> {}

extension type Read(JSObject inner) implements JSObject {
  external int operator [](int i);
  void operator []=(int i, int x) { Write(inner)[i] = x + 1; }
}

extension type Write(JSObject inner) implements JSObject {
  int operator [](int i) => Read(inner)[i] + 2;
  external void operator []=(int i, int x);
}

T firstSet<T extends JSArray<JSNumber>>(T list) {
  list[0] = 8.toJS;
  return list;
}

String log = '';
Table receiver(Table t) { log += 'r'; return t; }
int index() { log += 'i'; return 0; }
int value() { log += 'v'; return 3; }

void main() {
  final a = <JSNumber>[1.toJS].toJS;
  print('list ${a[0]} ${a[0] = 2.toJS} ${Wrapped(a)[0]}');
  final b = JSArray<JSNumber>();
  b[3] = 4.toJS;
  print('sparse ${b.length} ${b[3]}');
  final copy = JSArray.from<JSNumber>(a);
  print('copy ${copy[0]}');
  final p = <JSNumber>[6.toJS].toJSProxyOrRef;
  print('proxy ${p[0]} ${p[0] = 7.toJS} ${p[0]}');
  final t = Table(JSObject());
  print('assignment ${receiver(t)[index()] = value()} $log');
  log = '';
  print('compound ${receiver(t)[index()] += value()} $log');
  print('increments ${t[0]++} ${++t[0]} ${t[0]}');
  final c = t..[0] += 1..[1] = 4;
  print('cascade ${c[0]} ${c[1]}');
  final bag = Bag(JSObject());
  log = '';
  print('absent ${bag["k"] ??= value()} $log');
  print('present ${Slots(bag)["k"] ??= value()} $log');
  bag..['k'] = 12..['other'] ??= 8;
  print('extension ${Slots(bag)["k"]} ${bag["other"]}');
  final o = JSObject();
  final read = Read(o), write = Write(o);
  write[0] = 1;
  print('mixed ${read[0]++} ${write[0] += 4} ${read[0]}');
  final list = firstSet([1.toJS, 2.toJS].toJS);
  print('type variable ${list[0]} ${list[0] = list[1]} ${list[0]}');
  Table? missing;
  print('null ${missing?[index()] = value()} $log');
}
