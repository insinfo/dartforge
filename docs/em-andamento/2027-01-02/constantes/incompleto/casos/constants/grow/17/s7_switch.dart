const x = 1;
const a = <int>[x];
String f(Object o) {
  const x = 2;
  switch (o) {
    case const <int>[...a]:
      return 'one';
    case const <int>[x]:
      return 'two';
  }
  return 'none';
}
void main() {
  print([f(const <int>[1]), f(const <int>[2])]);
}
