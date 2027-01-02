// A getter that is written in the place of its call keeps the operator that an
// extension type, or an extension, declares. So does the guard of a case, which then may
// change the value that the next cases look at.
extension type Reverse(int value) implements int {
  bool operator <(num other) => value > other;
  int operator +(num other) => value - other.toInt();
}

class Point {
  final int x;
  const Point(this.x);
}

extension on Point {
  int operator -(Point other) => x * 100 + other.x;
}

class Box {
  final Reverse value;
  final Point point;
  Box(this.value, this.point);
  bool get small => value < 2;
  bool get same => value == 1;
  int get sum => value + 10;
  int get plain => value * 3;
  int get distance => point - point;
  bool isSmall() => value < 2;
}

class Cell {
  int value = 1;
}

final cell = Cell();

extension type Writes(int value) {
  bool operator <(int other) => write();
  int operator -() => write() ? 0 : 1;
  int get next => write() ? 0 : 1;
}

extension on Cell {
  bool operator ~() => write();
}

bool write() {
  cell.value = 2;
  return false;
}

String binary(Cell c, Writes w) => switch (c) {
  Cell(value: 1) when w < 0 => 'guard',
  Cell(value: 2) => 'written',
  _ => 'read before',
};

String unary(Cell c, Writes w) => switch (c) {
  Cell(value: 1) when -w == 0 => 'guard',
  Cell(value: 2) => 'written',
  _ => 'read before',
};

String getter(Cell c, Writes w) => switch (c) {
  Cell(value: 1) when w.next == 0 => 'guard',
  Cell(value: 2) => 'written',
  _ => 'read before',
};

String other(Cell c, Writes w) => switch (c) {
  Cell(value: 1) when ~c => 'guard',
  Cell(value: 2) => 'written',
  _ => 'read before',
};

bool small(Box box) => box.small;

bool pattern(Reverse r) => switch (r) {
  < 2 => true,
  _ => false,
};

void main() {
  for (final n in [1, 3]) {
    final box = Box(Reverse(n), Point(n));
    print([small(box), box.small, box.isSmall(), box.same, box.sum, box.plain, box.distance]);
    print(pattern(Reverse(n)));
  }
  for (final guarded in [binary, unary, getter, other]) {
    cell.value = 1;
    print(guarded(cell, Writes(0)));
  }
}
