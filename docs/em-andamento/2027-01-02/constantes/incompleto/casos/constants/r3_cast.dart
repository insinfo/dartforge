const base = <int>[1, 2];
const Object wide = base;
void main() {
  print(const <int>[...(wide as List<int>)]);
  print(identical(const <int>[...(wide as List<int>)], base));
}
