// Composes the declaring extension type's substitution across two implements
// edges. Exercises implicit and explicit receivers, inherited representation
// fields, methods, tear-offs, operators and setters. Compound writes use a
// getter or index operator inherited from a different declaring type.
extension type Base<T>(T data) {
  Type get type => T;
  Type read() => T;
  int get count => 4;
  int operator [](int i) => 5;
  set seen(Object? value) => print(T);
}
extension type Middle<T>(List<T> values) implements Base<List<T>> {}
extension type Leaf(List<int> values) implements Middle<int> {
  set count(int value) => print('$value/$type');
  void operator []=(int i, int value) => print('$value/$type');
  Type get implicit => type;
  Type Function() capture() => read;
  void write() {
    seen = 1;
  }
}
void main() {
  final v = Leaf([1]);
  print(v.implicit);
  print(v.capture()());
  print(v[0]);
  print(v.data.first);
  v.write();
  v.count++;
  v[0]++;
}
