// A view past the end of its buffer is a RangeError, also when its size in bytes overflows.
import 'dart:typed_data';

void t(String name, int Function() f) {
  try {
    print('$name ${f()}');
  } on RangeError {
    print('$name RangeError');
  } on ArgumentError {
    print('$name ArgumentError');
  }
}

void main() {
  final bytes = Uint8List(32)..[8] = 7;
  final b = bytes.buffer;
  const min = -1 << 63;
  const max = 0x7FFFFFFFFFFFFFFF;
  for (final n in [1 << 59, 1 << 60, 1 << 61, (1 << 61) + 1, 1 << 62, (1 << 62) + 1, max - 7, max, min, min + 1, -1, 1000, 0, 1]) {
    print(n);
    t('Int8List', () => b.asInt8List(8, n).length);
    t('Uint8List', () => b.asUint8List(8, n).length);
    t('Uint8ClampedList', () => b.asUint8ClampedList(8, n).length);
    t('Int16List', () => b.asInt16List(8, n).length);
    t('Uint16List', () => b.asUint16List(8, n).length);
    t('Int32List', () => b.asInt32List(8, n).length);
    t('Uint32List', () => b.asUint32List(8, n).length);
    t('Int64List', () => b.asInt64List(8, n).length);
    t('Uint64List', () => b.asUint64List(8, n).length);
    t('Float32List', () => b.asFloat32List(8, n).length);
    t('Float64List', () => b.asFloat64List(8, n).length);
    t('Float32x4List', () => b.asFloat32x4List(0, n).length);
    t('Int32x4List', () => b.asInt32x4List(0, n).length);
    t('Float64x2List', () => b.asFloat64x2List(0, n).length);
    t('ByteData', () => b.asByteData(8, n).lengthInBytes);
    t('unmodifiable', () => bytes.asUnmodifiableView().buffer.asFloat64List(8, n).length);
    t('offset', () => b.asUint8List(n, 1).length);
    t('offset 64', () => b.asFloat64List(n, 1).length);
    t('offset ByteData', () => b.asByteData(n, 8).lengthInBytes);
    // Over a view that does not start at 0, whose own offset adds up.
    t('of a view', () => Float64List.view(Uint8List.view(b, 8).buffer, 8, n).length);
    t('sublistView', () => Float64List.sublistView(Uint8List.view(b, 8), 0, n).length);
  }
  print(b.asUint8List(8, 1)[0]);
  print(b.asUint8List(32, 0).length);
  print(b.asFloat64List(0, 4).length);
}
