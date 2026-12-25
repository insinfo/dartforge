// A list that claims a length no list can have leaves the receiver of insertAll as it was.
import 'dart:collection';

class Liar extends ListBase<int> {
  final int claimed;
  Liar(this.claimed);
  int get length => claimed;
  set length(int n) {}
  int operator [](int i) => 5;
  void operator []=(int i, int v) {}
}

void main() {
  for (final n in [-3, -9, -1 << 62, -1 << 63]) {
    final l = [1, 2];
    try {
      l.insertAll(1, Liar(n));
    } on RangeError {
      print('RangeError');
    }
    print('$l ${l.length}');
    try {
      print(l[1 << 20]);
    } on RangeError {
      print('RangeError');
    }
  }
  final l = [1, 2];
  try {
    l.insertAll(1, Liar(0x7FFFFFFFFFFFFFFF));
  } on OutOfMemoryError {
    print('OutOfMemoryError');
  }
  print('$l ${l.length}');
}
