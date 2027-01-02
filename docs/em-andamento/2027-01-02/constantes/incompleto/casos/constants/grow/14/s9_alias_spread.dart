const base = <int>[1, 2];
const alias = base;
const Object wide = base;
void main() {
  print([const <int>[...alias], const <int>[...(alias), ...(wide as List<int>)]]);
  print(identical(const <int>[...alias], base));
}
