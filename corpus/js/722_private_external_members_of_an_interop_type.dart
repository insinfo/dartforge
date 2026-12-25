// diverge-ddc: `dart:js_interop` only exists on the web; the reference is the DDC.
// A private `external` member of an interop extension type is a property of
// the JavaScript object: the name of its `@JS('x')`, or its own.
import 'dart:js_interop';
import 'dart:js_interop_unsafe';

extension type Box._(JSObject _) implements JSObject {
  external int _count;
  @JS('return')
  external String? _result;
  @JS('size')
  external int get _size;
  @JS('size')
  external set _size(int v);
  external JSString _join(JSString other);
  @JS('concat')
  external JSString _add(JSString other);

  int get next => _count + 1;
  String get result => _result ?? 'none';
  set size(int v) => _size = v;
  void grow() => _size += 10;
  String both(String s) => _join(s.toJS).toDart + _add(s.toJS).toDart;
}

@JS('Math')
extension type MathObject._(JSObject _) implements JSObject {
  @JS('max')
  external static int _max(int a, int b);
  external static double get PI;
  static int biggest(int a, int b) => _max(a, b);
}

@JS('Math.min')
external int _least(int a, int b);

void main() {
  final o = JSObject();
  o['_count'] = 4.toJS;
  o['size'] = 2.toJS;
  JSString join(JSString s) => 'join ${s.toDart} '.toJS;
  JSString concat(JSString s) => 'concat ${s.toDart}'.toJS;
  o['_join'] = join.toJS;
  o['concat'] = concat.toJS;
  final box = o as Box;
  print([box.next, box._count, box.result, box._size]);
  box._count += 2;
  box._result = 'done';
  box.size = 5;
  box.grow();
  print([box.next, box.result, box._size]);
  print([
    (o['_count'] as JSNumber).toDartInt,
    (o['return'] as JSString).toDart,
    (o['size'] as JSNumber).toDartInt,
  ]);
  print(box.both('x'));
  print([MathObject.biggest(3, 7), MathObject._max(9, 1), _least(3, 7)]);
  print(MathObject.PI > 3.14);
}
