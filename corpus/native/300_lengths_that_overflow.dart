// Lengths, indexes and offsets whose size in bytes overflows, over the core
// libraries: an error or an empty range, never an object smaller than its length.
import 'dart:collection';
import 'dart:convert';
import 'dart:ffi';
import 'dart:typed_data';

const m = 0x7FFFFFFFFFFFFFFF;

/// An iterable that lies about its length.
class Liar extends Iterable<int> {
  final int claimed, real;
  Liar(this.claimed, this.real);
  int get length => claimed;
  Iterator<int> get iterator => List.filled(real, 5).iterator;
}

class LiarList extends ListBase<int> {
  final int claimed;
  LiarList(this.claimed);
  int get length => claimed;
  set length(int n) {}
  int operator [](int i) => 5;
  void operator []=(int i, int v) {}
}

class LiarEff with IterableMixin<int> implements EfficientLiar {
  final int claimed, real;
  LiarEff(this.claimed, this.real);
  int get length => claimed;
  Iterator<int> get iterator => List.filled(real, 5).iterator;
}

abstract class EfficientLiar implements Iterable<int> {}

final cases = <String, Object? Function()>{
  for (final (n, w) in [(1 << 61, '2^61'), ((1 << 61) + 1, '2^61+1'), (1 << 62, '2^62'), (m, 'max'), (-1 << 63, 'min'), (-1, '-1')]) ...{
    if (w != 'min') 'length= $w': () => (<int?>[1]..length = n).length,
    'filled $w': () => List<int>.filled(n, 1).length,
    'filled bool $w': () => List<bool>.filled(n, true).length,
    'growable $w': () => List<double>.filled(n, 1, growable: true).length,
    'generate $w': () => List<int>.generate(n, (i) => i).length,
    '* $w': () => ('abcd' * n).length,
    '* two $w': () => ('\u0100' * n).length,
    '* two 4 $w': () => ('\u0100bcd' * n).length,
    'u8 $w': () => Uint8List(n).length,
    'u16 $w': () => Uint16List(n).length,
    'i32 $w': () => Int32List(n).length,
    'i64 $w': () => Int64List(n).length,
    'x4 $w': () => Float32x4List(n).length,
    'bd $w': () => ByteData(n).lengthInBytes,
    'view $w': () => Float64List.sublistView(Uint8List(16), n).length,
    'view2 $w': () => Float64List.sublistView(Float64List(2), 0, n).length,
    'get8 $w': () => ByteData(8).getUint8(n),
    'get16 $w': () => ByteData(8).getInt16(n),
    'get32 $w': () => ByteData(8).getInt32(n),
    'get64 $w': () => ByteData(8).getInt64(n),
    'getf64 $w': () => ByteData(8).getFloat64(n),
    'set64 $w': () => ByteData(8)..setInt64(n, 1),
    'set16 $w': () => ByteData(8)..setUint16(n, 1),
    'sub $w': () => Uint8List(8).sublist(1, n).length,
    'sub start $w': () => Uint8List(8).sublist(n).length,
    'setRange $w': () => Uint8List(8)..setRange(1, n, Uint8List(8)),
    'setRange skip $w': () => Uint8List(8)..setRange(1, 3, Uint8List(8), n),
    'setRange list skip $w': () => <int>[1, 2, 3]..setRange(1, 3, <int>[1, 2, 3], n),
    'setAll $w': () => Uint8List(8)..setAll(n, [1]),
    'fillRange $w': () => Uint8List(8)..fillRange(1, n, 1),
    'getRange $w': () => <int>[1, 2, 3].getRange(1, n).length,
    'list sub $w': () => <int>[1, 2, 3].sublist(1, n).length,
    'removeRange $w': () => <int>[1, 2, 3]..removeRange(1, n),
    'substring $w': () => 'abc'.substring(1, n),
    'codeUnitAt $w': () => 'abc'.codeUnitAt(n),
    'charAt $w': () => 'abc'[n],
    'index $w': () => <int>[1, 2, 3][n],
    'fromCharCodes $w': () => String.fromCharCodes([65, 66, 67], 1, n),
    'fromCharCodes start $w': () => String.fromCharCodes([65, 66, 67], n),
    'fromCharCodes liar $w': () => String.fromCharCodes(Liar(n, 3)),
    'addAll liar $w': () { final l = [1]..addAll(Liar(n, 3)); return l; },
    'insertAll liar $w': () { final l = [1]; try { l.insertAll(0, Liar(n, 3)); } finally { print('  after ${l.length}'); } return l; },
    'of liar $w': () => List<int>.of(Liar(n, 3)),
    'from liar $w': () => List<int>.from(LiarList(n), growable: false).length,
    'toList liar $w': () => LiarList(n).toList().length,
    'u8 fromList liar $w': () => Uint8List.fromList(LiarList(n)).length,
    'utf8 $w': () => utf8.decode(Uint8List(3), allowMalformed: true).length + utf8.decoder.convert([65, 66], 0, n).length,
    'asTyped $w': () => Pointer<Double>.fromAddress(4096).asTypedList(n).length,
    'asTyped8 $w': () => Pointer<Uint8>.fromAddress(4096).asTypedList(n).length,
    'asTyped16 $w': () => Pointer<Uint16>.fromAddress(4096).asTypedList(n).length,
    'writeAll liar $w': () => (StringBuffer()..writeAll(Liar(n, 3))).toString(),
    'join liar $w': () => LiarList(n > 5 ? 3 : n).join(),
    'smi hash $w': () => (<int>{}..addAll(Liar(n, 3))).length,
  },
  'padLeft 2 max': () => 'a'.padLeft(m, 'ab').length,
  'padRight 2 max': () => 'a'.padRight(m, 'ab').length,
  'padLeft 1 max': () => 'a'.padLeft(m).length,
};

void main() {
  cases.forEach((name, f) {
    try {
      print('$name: ${f()}');
    } catch (e) {
      print('$name: ${e.runtimeType} ${'$e'.split('\n').first}');
    }
  });
}
