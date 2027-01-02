const base = <int>[1];
const dynamic mid = <num>[...base];
void main() {
  print(const <int>[...mid]);
  print(identical(const <int>[...mid], base));
}
