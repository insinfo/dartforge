// diverge-ddc: `dart:js_interop` only exists on the web; the VM does not even compile the program.
// Extension types over JS types in a library without `@JS()`: an `external`
// member of an extension type is always interop (the annotation is only needed
// to rename), and the members with a body are plain Dart on the
// representation. Also a generic one, one that implements another, and the
// constructors of the SDK's own `JSObject`.
import 'dart:js_interop';
import 'dart:js_interop_unsafe';

extension type Shape._(JSObject _) implements JSObject {
  external factory Shape({int width, int height});
  Shape.square(int side) : _ = JSObject() {
    width = side;
    height = side;
  }
  external int width;
  external int get height;
  external set height(int v);
  @JS('width')
  external int renamed;
  external bool hasOwnProperty(String name);

  int get area => width * height;
  set both(int v) {
    width = v;
    height = v;
  }

  int scaled(int by) => area * by;
  static int created = 0;
  static Shape make(int w) {
    created++;
    return Shape(width: w, height: 1);
  }
}

extension type Named(JSObject _) implements Shape {
  external String? name;
  String get label => '${name ?? 'none'}:$area';
}

extension type Wrapper<T extends JSAny?>._(JSObject _) implements JSObject {
  Wrapper(T value) : _ = JSObject() {
    this.value = value;
  }
  external T value;
  T read() => value;
}

extension type Plain(JSObject o) {
  int get keys => (o['count'] as JSNumber).toDartInt;
}

void main() {
  final s = Shape(width: 2, height: 3);
  print([s.width, s.height, s.renamed, s.area, s.scaled(2)]);
  s.height = 5;
  s.width += 2;
  print([s.width, s.area]);
  s.both = 7;
  print(s.area);
  print([s.hasOwnProperty('width'), s.hasOwnProperty('depth')]);
  print(Shape.square(4).area);
  print([Shape.make(6).area, Shape.created]);

  final n = Named(s);
  print(n.label);
  n.name = 'seven';
  print([n.label, n.width, n.scaled(1)]);

  print(Wrapper<JSString>('w'.toJS).read().toDart);
  print(Wrapper<JSNumber>(3.toJS).value.toDartInt);

  final empty = JSObject();
  empty['count'] = 12.toJS;
  print(Plain(empty).keys);
  print(JSObject.fromInteropObject(empty).getProperty<JSNumber>('count'.toJS).toDartInt);
  final make = JSObject.new;
  print(make().has('count'));
  print(empty.has('count'));
  final f = s.scaled;
  print(f(3));
}
