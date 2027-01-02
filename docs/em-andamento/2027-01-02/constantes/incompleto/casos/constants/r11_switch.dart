const base = <int>[1, 2];
const alias = base;
void main() {
  Object o = base;
  switch (o) {
    case const <int>[...alias]:
      print('same');
    default:
      print('other');
  }
}
