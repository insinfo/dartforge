// The native type of a field of a struct may be a static constant of an extension, as it
// may be one of a class or of a library.
import 'dart:ffi';
import 'types.dart';
import 'types.dart' as types;

class OfClass {
  static const word = Int32();
}

const ofLibrary = Uint8();

final class Mixed extends Struct {
  @OfClass.word
  external int a;
  @Types.word
  external int b;
  @types.Types.word
  external int c;
  @Types.pair
  external Array<Int8> d;
  @types.Types.pair
  external Array<Int8> e;
  @ofLibrary
  external int f;
}

final class Small extends Union {
  @Types.word
  external int a;
  @ofLibrary
  external int b;
}

@Types.packed
final class Tight extends Struct {
  @ofLibrary
  external int a;
  @OfClass.word
  external int b;
}

void main() {
  print(sizeOf<Tight>());
  print([sizeOf<Mixed>(), sizeOf<Small>()]);
  final small = Struct.create<Holder>().small;
  small.a = 0x1ff;
  print([small.a, small.b]);
  final mixed = Struct.create<Mixed>();
  mixed
    ..a = -1
    ..b = 0x18000
    ..c = 7
    ..f = 300;
  mixed.d[1] = 200;
  mixed.e[0] = 3;
  print([mixed.a, mixed.b, mixed.c, mixed.d[1], mixed.e[0], mixed.f]);
}

final class Holder extends Struct {
  external Small small;
}
