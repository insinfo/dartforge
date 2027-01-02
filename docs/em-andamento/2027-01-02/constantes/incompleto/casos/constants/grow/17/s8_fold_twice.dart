const x = 1;
const a = <int>[x];
void main() {
  const x = 2;
  const d = <int>[2];
  print(identical(const <int>[...a], d));
  print([const <int>[...a], d, x]);
}
