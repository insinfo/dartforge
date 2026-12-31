typedef IntFunction = int Function(int);
typedef Maker<T> = Box<T> Function(T);

int plain<T>(T value) => 1;
int typed<T>(T value) => T == int ? 2 : -2;
int third<T>(T value) => 3;

class Box<T> {
  final T value;
  final String made;
  const Box.first(this.value) : made = 'first';
  const Box.second(this.value) : made = 'second';
  static int member<T>(T value) => 4;
}
