// Attacks: field_writes.rs (current code, §16.10). The scan looks at
// assignment and ++/-- expressions, constructor initializers and field
// parameters. A for-in loop whose loop variable is an instance field
// (`for (items in sources)`) writes the field without any assignment
// expression, so a const / fixed-length list can reach a field still proven
// to hold only fresh literals; `items.add` then must throw UnsupportedError.

class Cursor {
  List<int> items = [];

  void walk(List<List<int>> sources) {
    for (items in sources) {}
  }

  String add(int v) {
    try {
      items.add(v);
      return 'added ${items.length}';
    } on UnsupportedError {
      return 'UnsupportedError ${items.length}';
    }
  }

  int sum() {
    var s = 0;
    for (final x in items) {
      s += x;
    }
    return s + items[0];
  }
}

void main() {
  final c = Cursor();
  print(c.add(1));
  c.walk([
    [1],
    const [2, 3]
  ]);
  print(c.add(4));
  print(c.sum());
  c.walk([List.filled(2, 6)]);
  print(c.add(5));
  print(c.sum());
  c.walk([List.unmodifiable([7])]);
  print(c.add(8));
  print('${c.items} ${c.items.length}');
}
