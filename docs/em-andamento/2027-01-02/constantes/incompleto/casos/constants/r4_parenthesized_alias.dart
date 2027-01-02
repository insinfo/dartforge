const base = <int>[1, 2];
const alias = (base);
void main() {
  print(const <int>[...(alias)]);
  print(identical(const <int>[...(alias)], base));
}
