// No constructor call creates a `Struct` or a `Union`: the runtime does, from
// the type. Its members are called through an interface and `dynamic` too.
import 'dart:ffi';

abstract interface class Sized {
  int get width;
  set width(int value);
  int area();
}

final class Box extends Struct implements Sized {
  @Int32()
  external int width;

  @Int32()
  external int height;

  @override
  int area() => width * height;

  int get half => width ~/ 2;

  int twice() => area() * 2;

  @override
  String toString() => 'Box($width, $height)';
}

final class Number extends Union {
  @Uint32()
  external int whole;

  @Uint8()
  external int low;

  int onlyDynamic() => whole + low;
}

final class Pair extends Struct {
  external Box first;
  external Number second;
}

int measure(Sized s) {
  s.width += 1;
  return s.area();
}

typedef TakesBox = Int32 Function(Box);

int fromC(Box box) {
  final dynamic d = box;
  return d.half as int;
}

void main() {
  final pair = Struct.create<Pair>();
  pair.first
    ..width = 4
    ..height = 5;
  print(measure(pair.first));
  final dynamic box = pair.first;
  box.height = 7;
  print([box.width, box.height, box.half, box.twice(), box.area()]);
  print('$box ${pair.first}');
  final dynamic number = pair.second;
  number.whole = 0x0102;
  print([number.low, number.onlyDynamic(), number.whole]);
  final Object object = pair;
  print((object as dynamic).first.width);
  final callback = NativeCallable<TakesBox>.isolateLocal(fromC, exceptionalReturn: 0);
  print(callback.nativeFunction.asFunction<int Function(Box)>()(pair.first));
  callback.close();
}
