// field_writes: a class field that implements an interface member (abstract
// field, or abstract getter/setter pair). Writes through the interface type
// resolve to the interface's member, not to the implementing class's field,
// while `non_virtual_field` only looks at superclasses and applied mixins
// (not `implements`), so the class field stays a plain property that the
// scan may think only ever holds fresh lists.

abstract interface class HasItems {
  abstract List<int> items;
}

abstract class HasMore {
  List<int> get more;
  set more(List<int> v);
}

abstract interface class HasNums {
  abstract List<num> nums;
}

abstract interface class HasMaybe {
  abstract List<int>? maybe;
}

class Impl implements HasItems, HasMore, HasNums, HasMaybe {
  @override
  List<int> items = [];
  @override
  List<int> more = [];
  @override
  List<num> nums = [];
  @override
  List<int>? maybe;

  void addItem(int x) => items.add(x);
  void addMore(int x) => more.add(x);
  void addNum(num x) => nums.add(x);
  int itemAt(int i) => items[i];
  int get itemCount => items.length;
  int maybeLen() {
    final m = maybe;
    if (m != null) {
      m.add(0);
      return m.length;
    }
    return -1;
  }
}

String attempt(void Function() f) {
  try {
    f();
    return 'ok';
  } on UnsupportedError {
    return 'UnsupportedError';
  } on TypeError {
    return 'TypeError';
  } on RangeError {
    return 'RangeError';
  } on Error {
    return 'Error';
  }
}

void main() {
  final impl = Impl();
  impl.addItem(1);
  print([impl.itemCount, impl.itemAt(0)]);

  HasItems h = impl;
  h.items = const [1, 2];
  print(['const', attempt(() => impl.addItem(3)), impl.itemCount]);
  h.items = List.unmodifiable([4]);
  print(['unmodifiable', attempt(() => impl.addItem(5)), impl.itemCount]);
  h.items = List<int>.filled(2, 7);
  print(['fixed', attempt(() => impl.addItem(5)), impl.itemCount]);
  h.items = List<int>.empty();
  print(['empty', attempt(() => impl.addItem(5)), impl.itemCount]);
  print(['range', attempt(() => impl.itemAt(3))]);

  HasMore hm = impl;
  hm.more = const [9];
  print(['more', attempt(() => impl.addMore(1)), impl.more.length]);

  HasNums hn = impl;
  hn.nums = <int>[1];
  print(['covariant', attempt(() => impl.addNum(1.5)), impl.nums.length]);
  print(['covariantInt', attempt(() => impl.addNum(2)), impl.nums.length]);

  HasMaybe hy = impl;
  hy.maybe = const [3];
  print(['maybe', attempt(() => impl.maybeLen())]);
  hy.maybe = null;
  print(['maybeNull', impl.maybeLen()]);
}
