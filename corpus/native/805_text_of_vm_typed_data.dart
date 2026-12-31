// Distinguish Dart list contents from VM class text for every typed element kind,
// SIMD values and lists, views, unmodifiable views, ByteData and its buffer.
import 'dart:typed_data';

void main() {
  final data = ByteData(16);
  final bytes = data.buffer;
  for (final x in <Object>[
    data, data.asUnmodifiableView(), bytes, Int8List(1), Uint8List(1),
    Uint8ClampedList(1), Int16List(1), Uint16List(1), Int32List(1),
    Uint32List(1), Int64List(1), Uint64List(1), Float32List(1), Float64List(1),
    Float32x4List(1), Int32x4List(1), Float64x2List(1),
    bytes.asUint8List(), bytes.asInt16List().asUnmodifiableView(),
    bytes.asFloat64x2List(), bytes.asFloat32x4List().asUnmodifiableView(),
    bytes.asInt32x4List().asUnmodifiableView(),
    Float32x4(1, 2, 3, 4), Float64x2(1, 2), Int32x4(-1, 0, 1, 2),
  ]) {
    print('$x | ${Error.safeToString(x)}');
  }
  print(ArgumentError.value(Uint8List(1)));
}
