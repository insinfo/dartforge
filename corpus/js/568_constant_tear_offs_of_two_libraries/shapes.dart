class Box<T> {
  final T value;
  Box(this.value);
  Box.named(this.value);
  factory Box.made(T value) => Box(value);
  static X same<X>(X x) => x;
}

mixin Mark {}

class Plain {
  Plain();
  Plain.named(int value);
}

class Mixed = Plain with Mark;
class MixedBox<T> = Box<T> with Mark;

/// Not a proper rename: its bound is another one.
typedef NumberBox<T extends num> = Box<T>;

/// A proper rename: its tear-off is the one of the class.
typedef Renamed<T> = Box<T>;
typedef IntBox = Box<int>;

X top<X>(X x) => x;
int plain(int x) => x;

class Holder {
  final Object? held;
  const Holder(this.held);
}
