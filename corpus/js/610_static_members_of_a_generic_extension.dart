// Static functions and accessors on a generic extension take only their own
// type and value arguments. Covers static setters, getter reads, generic
// methods, method tear-offs, and calling a function-valued static field by its
// qualified and lexical names.
extension Values<T> on List<T> {
  static int stored = 0;
  static set current(int value) => stored = value;
  static int get current => stored;
  static R read<R>(R x) => x;
  static final callback = read;
  static int throughField(int x) => callback<int>(x);
}

void main() {
  Values.current = 7;
  print(Values.current);
  print(Values.read<String>('method'));
  final read = Values.read;
  print(read<double>(2.5));
  print(Values.callback<int>(4));
  print(Values.throughField(6));
}
