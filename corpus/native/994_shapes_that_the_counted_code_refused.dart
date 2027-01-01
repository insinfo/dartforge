// Shapes of code that the prepared reference counting refused or ran with another
// result: a loop that carries a field of what it carried, a function value read
// before an `await` in its arguments, a field read after a cast that always fails,
// a closure that only reads what it captured, and the hash of an object created
// after another one died.
class Cell {
  Cell(this.value);
  int value;
  Cell? next;
}

int length(Cell? c) {
  var n = 0;
  while (c != null) {
    n++;
    c = c.next;
  }
  return n;
}

// Two variables that take turns, each from a field of the other.
int crossed(Cell? a, Cell? b) {
  var s = 0;
  while (a != null && b != null) {
    s = s * 3 + a.value * 2 - b.value;
    final t = a.next;
    a = b.next;
    b = t;
  }
  return s;
}

Cell chain(int n) {
  final first = Cell(0);
  var last = first;
  for (var i = 1; i < n; i++) {
    last = last.next = Cell(i);
  }
  return first;
}

int Function(int) top = (x) => x + 1;
num Function(num, String)? maybe = (x, s) => x + s.length;

Future<T> swap<T>(T v, void Function() change) async {
  await null;
  change();
  return v;
}

Stream<int> calls(int Function(int) f) async* {
  for (var i = 0; i < 3; i++) {
    yield f(await swap(i, () => f = (x) => -x));
  }
}

int ofCell(Object? o) {
  final v = (o as Cell).value;
  return v + 1;
}

String kind(int Function() f) {
  try {
    return '${f()}';
  } on TypeError {
    return 'TypeError';
  }
}

T Function() constant<T>(T v) => () => v;
T Function(T) compose<T>(T Function(T) f, T Function(T) g) => (x) => g(f(x));

class Same {
  @override
  bool operator ==(Object other) => super == other;
  @override
  int get hashCode => super.hashCode + 1;
}

int equalHashes(int n) {
  var equal = 0, last = 0;
  for (var i = 0; i < n; i++) {
    final h = Same().hashCode;
    if (h == last) equal++;
    last = h;
  }
  return equal;
}

Future<void> main() async {
  print([length(null), length(Cell(1)..next = (Cell(2)..next = Cell(3)))]);
  print([length(chain(1000)), crossed(chain(9), chain(7)), crossed(null, null)]);
  print(top(await swap(1, () => top = (x) => -1)));
  print(top(await swap(5, () {})));
  print(maybe!(await swap(1.5, () => maybe = null), 'abc'));
  print(await calls((x) => x + 10).toList());
  print([kind(() => ofCell('x')), kind(() => ofCell(null)), kind(() => ofCell(3))]);
  print([kind(() => ofCell(Cell(6))), kind(() => ofCell(const [1]))]);
  final text = constant('a' * 3), list = constant([1, 2]);
  print([text(), text(), list(), identical(list(), list())]);
  print(compose<int>((x) => x + 1, (x) => x * 2)(5));
  final s = Same();
  print([s == s, s == Same(), s.hashCode == s.hashCode, s.hashCode != Same().hashCode]);
  print(equalHashes(1000) < 3);
  final set = <Object>{for (var i = 0; i < 100; i++) Same()};
  print([set.length, set.every(set.contains)]);
}
