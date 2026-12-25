// Each static initializer sees its own extension. Covers constant aliases,
// interpolation, collections, a getter, a method tear-off and collisions
// between extensions and library scope.
const n = 1;

extension Values on int {
  static const n = 4;
  static const alias = n;
  static const text = '$n/${n + 1}';
  static const items = [n, alias];
  static int get computed => n + 2;
  static final lazy = computed;
  static int read() => alias;
  static final callback = read;
}

extension Other on String {
  static const n = 6;
  static const alias = n;
}

void main() {
  print(Values.alias);
  print(Values.text);
  print(Values.items);
  print(Values.lazy);
  print(Values.callback());
  print(Other.alias);
  print(n);
}
