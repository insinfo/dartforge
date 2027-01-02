const yes = true;
const base = <int>[1, 2];
const other = <int>[3];
void main() {
  print(const <int>[...(yes ? base : other)]);
  print(identical(const <int>[...(yes ? base : other)], base));
  print(identical(const <int>[...(!yes ? base : other)], other));
}
