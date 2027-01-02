const a = <int>[1, 2];
const b = a;
const c = <int>[...b];
const d = c;
const e = <int>[...d];
void main() {
  print(e);
  print([identical(a, c), identical(c, e), identical(a, e)]);
}
