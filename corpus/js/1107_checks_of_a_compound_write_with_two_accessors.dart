// A compound write that reads an accessor of an extension type and writes one of
// the class it implements, or the contrary, checks what it gives to each one.
class Cells<T> {
  T first;
  List<T> list;
  Cells(this.first, this.list);
  T operator [](int i) => list[i];
  void operator []=(int i, T v) => list[i] = v;
}

extension type Writes<T>(Cells<T> cells) implements Cells<T> {
  set first(T v) => cells.first = v;
  void operator []=(int i, T v) {
    cells.list[i] = v;
    cells.first = v;
  }
}

// The object is narrower than the type that the extension type shows.
extension type Half(Cells<int> cells) implements Cells<num> {
  num get first => 0.5;
  num operator [](int i) => 0.5;
  void bare() {
    first += 1;
  }

  void dotted() {
    this.first += 1;
  }
}

void main() {
  final h = Half(Cells<int>(0, [0]));
  for (final f in [
    h.bare,
    h.dotted,
    () => h.first += 1,
    () => h[0] += 1,
    () => h.first += 0.25,
  ]) {
    try {
      f();
      print('written');
    } on TypeError {
      print('not an int');
    }
    print('${h.cells.first} ${h.cells.list}');
  }
  final w = Writes(Cells<String>('a', ['b', 'c']));
  dynamic index = 'no';
  try {
    w[index] += 'z';
    print('written');
  } on TypeError {
    print('not an index');
  }
  print('${w.cells.first} ${w.cells.list}');
}
