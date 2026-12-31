X top<X>(X x) => x;

class Box<T> {
  final T value;
  Box(this.value);
}

class Holder {
  final int Function(int) function;
  const Holder(this.function);
}
