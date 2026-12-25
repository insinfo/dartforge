// diverge-ddc: `dart:js_interop` only exists on the web; the reference is the DDC.
// `external operator []` and `[]=` of an extension type over a JavaScript type
// read and write the property: every form of the access, the key that is not an
// integer, a member with a body next to them, and the check of what is read.
import 'dart:js_interop';
import 'dart:js_interop_unsafe';

extension type Cells<T extends JSAny?>._(JSObject _) implements JSObject {
  external T operator [](int i);
  external void operator []=(int i, T value);
  external int get length;
  T get first => this[0];
  void swap(int a, int b) {
    final before = this[a];
    this[a] = this[b];
    this[b] = before;
  }
}

extension type Counters(JSObject _) implements JSObject {
  external int? operator [](String name);
  external void operator []=(String name, int? value);
}

extension type Narrow(Counters _) implements Counters {
  int get both => this['a']! + this['b']!;
}

int calls = 0;
T count<T>(T value) {
  calls++;
  return value;
}

String attempt(Object? Function() body) {
  try {
    return '${body()}';
  } on TypeError {
    return 'TypeError';
  }
}

void main() {
  final cells = [1.toJS, 2.toJS, 3.toJS].toJS as Cells<JSNumber>;
  cells.swap(0, 2);
  print([cells.first.toDartInt, cells[1].toDartInt, cells[2].toDartInt]);
  final JSNumber written = cells[3] = 9.toJS;
  print([written.toDartInt, cells.length]);
  cells
    ..[0] = 7.toJS
    ..[4] = 8.toJS;
  print([for (var i = 0; i < cells.length; i++) cells[i].toDartInt]);
  Cells<JSNumber>? none = calls > 0 ? cells : null;
  print([none?[count(0)], calls]);
  none?[count(0)] = 1.toJS;
  print(calls);

  final counters = Counters(JSObject());
  counters['a'] = 1;
  counters['a'] = counters['a']! + 1;
  print([counters['b'] ??= count(5), counters['b'] ??= count(6), calls]);
  final Counters? some = calls > 0 ? counters : null;
  print([some?['a'], some?['missing'], Narrow(counters).both]);
  print((counters as JSObject).getProperty<JSNumber>('b'.toJS).toDartInt);

  final names = ['x'.toJS, 'y'.toJS].toJS;
  print(names[1].toDart);
  names[1] = 'z'.toJS;
  print(names.toDart.map((n) => n.toDart).join());
  print(attempt(() => (names as Cells<JSNumber>)[0].toDartInt));
  print(attempt(() => cells[99]));
  print(attempt(() => (cells as Cells<JSNumber?>)[99]));
}
