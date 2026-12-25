// Logical patterns keep their grouping, and a record pattern matches only
// records of its own shape.

class Box {
  final int value;
  const Box(this.value);
}

bool group(int value) {
  if (value case (1 || 2) && > 1) return true;
  return false;
}
bool group2(int value) {
  if (value case 1 || (2 && > 1)) return true;
  return false;
}
bool group3(int value) {
  if (value case (> 0 && < 2) || 5) return true;
  return false;
}
bool group4(int value) {
  if (value case (1 || 2) && (> 1 || 1)) return true;
  return false;
}
bool field(Box b) {
  if (b case Box(value: (1 || 2) && > 1)) return true;
  return false;
}
bool nullable(int? value) {
  if (value case ((1 || 2) && > 1)?) return true;
  return false;
}
bool cast(Object value) {
  if (value case ((1 || 2) && > 1) as int) return true;
  return false;
}
bool inList(List<int> l) {
  if (l case [(1 || 2) && > 1]) return true;
  return false;
}
bool notEqual(int value) {
  if (value case (!= 1 || == 1) && != 2) return true;
  return false;
}

String shape2((int, int) value) => switch (value) {
      (int _,) => 'one',
      (int a, int b) => 'two $a $b',
    };

String named(({int a, int b}) value) {
  if (value case (a: _)) return 'a only';
  if (value case (b: _, a: _)) return 'a and b';
  return 'none';
}

String object(Object? value) => switch (value) {
      (_, _, _) => 'three',
      (_, b: _) => 'one and b',
      (_, _) => 'two',
      (a: var a) => 'named $a',
      (_,) => 'one',
      _ => 'other',
    };

String maybe((int, int)? value) => switch (value) {
      (_,) => 'one',
      (_, _) => 'two',
      null => 'null',
    };

String dyn(dynamic value) {
  if (value case (var x,)) return 'one $x';
  if (value case (var x, var y)) return 'two $x $y';
  return 'other';
}

void main() {
  print([for (var i = 0; i < 4; i++) group(i)]);
  print([for (var i = 0; i < 4; i++) group2(i)]);
  print([for (var i = 0; i < 7; i++) group3(i)]);
  print([for (var i = 0; i < 4; i++) group4(i)]);
  print([for (var i = 0; i < 4; i++) field(Box(i))]);
  print([nullable(null), nullable(1), nullable(2)]);
  print([cast(1), cast(2), cast(3)]);
  print([inList([1]), inList([2]), inList([1, 2])]);
  print([for (var i = 0; i < 4; i++) notEqual(i)]);
  print(shape2((1, 2)));
  print(named((a: 1, b: 2)));
  print([
    object((1, 2, 3)),
    object((1, b: 2)),
    object((1, 2)),
    object((a: 1)),
    object((a: 1, b: 2)),
    object((1,)),
    object(1),
    object(null),
  ]);
  print([maybe((1, 2)), maybe(null)]);
  print([dyn((1,)), dyn((1, 2)), dyn((1, 2, 3)), dyn((x: 1))]);
}
