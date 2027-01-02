void main() {
  const a = <int>[1, 2];
  const b = a;
  print(const <int>[...b]);
  print(identical(const <int>[...b], a));
}
