import 'dart:typed_data';

// The condition of a loop over a typed list reads the `length` of the static
// type: that of the extension type when it declares one.
extension type Short(Uint8List list) implements List<int> {
  int get length => 2;
}

extension type Half(Float64List list) implements List<double> {
  int get length => list.length ~/ 2;
}

// The `length` of the list is its own: the loop is the same as over the list.
extension type Named(Uint8List list) implements List<int> {
  int get count => 1;
}

// The type declares neither: an extension does.
extension type Box(Uint8List bytes) {}

extension on Box {
  int get length => 2;
  int operator [](int i) => 7 + i;
}

int bounded(Box b, Uint8List other) {
  var s = 0;
  for (var i = 0; i < b.length; i++) {
    s += other[i];
  }
  return s;
}

int read(Box b, Uint8List other) {
  var s = 0;
  for (var i = 0; i < other.length; i++) {
    s += b[i];
  }
  return s;
}

int short(Short l) {
  var s = 0;
  for (var i = 0; i < l.length; i++) {
    s += l[i];
  }
  return s;
}

double half(Half l) {
  var s = 0.0;
  for (var i = 0; i < l.length; i++) {
    s += l[i];
  }
  return s;
}

int named(Named l) {
  var s = 0;
  for (var i = 0; i < l.length; i++) {
    s += l[i];
  }
  return s;
}

int plain(Uint8List l) {
  var s = 0;
  for (var i = 0; i < l.length; i++) {
    s += l[i];
  }
  return s;
}

int inherited(List<int> l) {
  var s = 0;
  for (var i = 0; i < l.length; i++) {
    s += l[i];
  }
  return s;
}

void main() {
  final bytes = Uint8List.fromList([1, 2, 3, 4]);
  final doubles = Float64List.fromList([0.5, 1.25, 2.5, 3.75]);
  for (var round = 0; round < 3; round++) {
    print([short(Short(bytes)), named(Named(bytes)), plain(bytes)]);
    print(half(Half(doubles)));
    print([bounded(Box(bytes), bytes), read(Box(bytes), bytes)]);
    // As a `List<int>`, it is the list again.
    print([inherited(Short(bytes)), Short(bytes).list.length, Short(bytes).length]);
  }
  print([short(Short(Uint8List(2))), half(Half(Float64List(0)))].length);
}
