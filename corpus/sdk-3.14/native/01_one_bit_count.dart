import 'dart:typed_data';

class BitArray {
  BitArray(this.length) : _words = Uint32List((length + 31) >> 5);
  final int length;
  final Uint32List _words;
  bool operator [](int i) => _words[i >> 5] & (1 << (i & 31)) != 0;
  void operator []=(int i, bool v) {
    if (v) {
      _words[i >> 5] |= 1 << (i & 31);
    } else {
      _words[i >> 5] &= ~(1 << (i & 31));
    }
  }

  int get count {
    var n = 0;
    for (final w in _words) {
      n += w.oneBitCount;
    }
    return n;
  }
}

void main() {
  final bits = BitArray(1000);
  for (var i = 0; i < 1000; i += 7) {
    bits[i] = true;
  }
  bits[14] = false;
  print('${bits.count} ${bits[7]} ${bits[14]}');
  print(
    [
      0,
      1,
      13,
      255,
      0x7fffffff,
      0xffffffff,
      1 << 40,
    ].map((i) => i.oneBitCount).toList(),
  );
  print(
    [
      -1,
      -2,
      0x7fffffffffffffff,
      -0x8000000000000000,
    ].map((i) => i.oneBitCount).toList(),
  );
}
