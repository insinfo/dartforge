// An annotation of the SDK that is not of `dart:ffi` says nothing about the layout,
// even when it is a constant of the type `Object`, as `override` is.
import 'dart:ffi';

abstract interface class Position {
  int get x;
  Array<Uint8> get rest;
}

const Object same = override;
const list = [override];

final class Point extends Struct implements Position {
  @override
  @Int32()
  external int x;

  @Array(4)
  @same
  @override
  external Array<Uint8> rest;

  @Object()
  @Deprecated('later')
  @Int16()
  external int y;
}

@override
@Native<Int32 Function(Int32)>(symbol: 'abs')
external int absolute(int x);

class Numbers {
  @override
  @same
  @Native<Int32 Function(Int32)>(symbol: 'abs')
  external static int absolute(int x);
}

void main() {
  print([sizeOf<Point>(), list.length]);
  print([absolute(-3), Numbers.absolute(-4)]);
}
