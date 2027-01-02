const base = <int>[1, 2];
const alias = base;
void main() {
  print(const <num>[...alias]);
  print(identical(const <num>[...alias], base));
  print(const <num>[...alias] is List<int>);
}
