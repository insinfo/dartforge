class A {
  static const base = <int>[1, 2];
  static const alias = base;
  static const copy = <int>[...alias];
}
enum E {
  one;
  static const all = E.values;
  static const copy = <E>[...all];
}
void main() {
  print(A.copy);
  print(identical(A.copy, A.base));
  print(identical(E.copy, E.values));
  print(const <E>[...E.values]);
}
