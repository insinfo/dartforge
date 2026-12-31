// A list, a typed list or a string of a length no heap has room for throws
// `OutOfMemoryError`, which the program can catch; a negative one, `RangeError`.
import 'dart:typed_data';

void t(String name, Object? Function() f) {
  try {
    print('$name ${f()}');
  } on OutOfMemoryError catch (e) {
    print('$name $e');
  } on RangeError catch (e) {
    print('$name $e');
  }
}

void main() {
  const huge = [
    1 << 50,
    (1 << 60) - 1,
    1 << 60,
    0x1FFFFFFFFFFFFFFF,
    0x3FFFFFFF00000000,
    0x3FFFFFFFFFFFFFFF,
    0x4000000000000000,
    0x4000000000000001,
    0x7FFFFFFFFFFFFFFF,
    -1,
    0,
  ];
  for (final n in huge) {
    print(n);
    t('filled', () => List<dynamic>.filled(n, null).length);
    t('growable', () => List<int>.filled(n, 7, growable: true).length);
    t('generate', () => List<int>.generate(n, (i) => i).length);
    t('one byte', () => ('a' * n).length);
    t('one byte, two units', () => ('ab' * n).length);
    t('two bytes', () => ('\u0100' * n).length);
    t('two bytes, two units', () => ('\u0100b' * n).length);
    t('padLeft', () => 'a'.padLeft(n).length);
    t('padRight', () => 'a'.padRight(n, 'xy').length);
    t('Uint8List', () => Uint8List(n).length);
    t('Uint8ClampedList', () => Uint8ClampedList(n).length);
    t('Int16List', () => Int16List(n).length);
    t('Uint32List', () => Uint32List(n).length);
    t('Float32List', () => Float32List(n).length);
    t('Float64List', () => Float64List(n).length);
    t('Float32x4List', () => Float32x4List(n).length);
    t('Float64x2List', () => Float64x2List(n).length);
    t('ByteData', () => ByteData(n).lengthInBytes);
    t('length', () => (<int?>[1]..length = n).length);
  }
  // The program goes on, with the objects it had.
  final kept = List.generate(1000, (i) => 'item $i');
  for (var i = 0; i < 100; i++) {
    try {
      kept.addAll(List.filled(1 << 50, '$i'));
    } on OutOfMemoryError {
      kept.add('$i');
    }
  }
  print('${kept.length} ${kept[10]} ${kept.last}');
  try {
    Uint8List(1 << 60);
  } catch (e) {
    print(e is Error);
    print((e as Error).stackTrace);
    print(identical(e, const OutOfMemoryError()));
  }
  // Large requests that fit.
  print(('ab' * 100000).length);
  print(List.filled(100000, 1).length);
  print(Float64List(100000).length);
}
