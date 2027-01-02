const List<int>? base = <int>[1, 2];
const alias = base;
const List<int>? none = null;
const noneToo = none;
void main() {
  print(const <int>[...?alias, ...?noneToo]);
  print(identical(const <int>[...?alias], base));
  print(identical(const <int>[...?noneToo], const <int>[]));
}
