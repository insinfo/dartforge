// A class that is an `Iterable` and has a setter `first` of its own gives it to a class
// that is a `List`, where the setter is covariant: a write through `List<num>` checks the
// value, as the one through the class does.

class Wide implements Iterable<int> {
  @override
  int get first => 1;
  set first(num v) => print('first $v');
  @override
  dynamic noSuchMethod(Invocation i) => null;
}

class WideList extends Wide implements List<int> {}

class Narrow implements Iterable<int> {
  @override
  int get first => 1;
  set first(int v) => print('first $v');
  @override
  dynamic noSuchMethod(Invocation i) => null;
}

class NarrowList extends Narrow implements List<int> {}

void attempt(void Function() body) {
  try {
    body();
  } on TypeError {
    print('TypeError');
  }
}

void main() {
  for (final List<num> list in [WideList(), NarrowList()]) {
    attempt(() => list.first = 2);
    attempt(() => list.first = 2.5);
    print(list.first);
  }
}
