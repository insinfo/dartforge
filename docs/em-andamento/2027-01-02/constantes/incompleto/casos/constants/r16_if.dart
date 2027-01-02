const yes = true;
const base = <int>[1, 2];
const alias = base;
void main() {
  print(const <int>[if (yes) ...alias]);
  print(identical(const <int>[if (yes) ...alias], base));
  print(identical(const <int>[if (!yes) 7 else ...alias], base));
}
