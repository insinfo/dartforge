// A library of the program can have the name `dart.ffi`, and a class the name of an
// annotation of `dart:ffi`: only the library `dart:ffi` itself gives a meaning to
// `@Native`, `@Array` and `@AbiSpecificIntegerMapping`.
library dart.ffi;

import 'dart:ffi' as f;
import 'dart:ffi' show Int8;

class AbiSpecificIntegerMapping {
  const AbiSpecificIntegerMapping(Object value);
}

@AbiSpecificIntegerMapping({
  f.Abi.macosArm64: Int8(),
  f.Abi.macosX64: Int8(),
  f.Abi.linuxX64: Int8(),
  f.Abi.windowsX64: Int8(),
})
@f.AbiSpecificIntegerMapping({
  f.Abi.macosArm64: f.Int32(),
  f.Abi.macosX64: f.Int32(),
  f.Abi.linuxX64: f.Int32(),
  f.Abi.linuxArm64: f.Int32(),
  f.Abi.windowsX64: f.Int32(),
  f.Abi.windowsArm64: f.Int32(),
})
final class Word extends f.AbiSpecificInteger {
  const Word();
}

@f.Native<f.Int32 Function(f.Int32)>(symbol: 'abs')
external int magnitude(int x);

final class Bytes extends f.Struct {
  @f.Array(4)
  external f.Array<f.Uint8> values;
  @Word()
  external int after;
}

void main() {
  print(f.sizeOf<Word>());
  print(magnitude(-7));
  print(f.sizeOf<Bytes>());
}
