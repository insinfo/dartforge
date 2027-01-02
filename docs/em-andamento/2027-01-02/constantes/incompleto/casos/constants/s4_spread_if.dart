const x = true;
const a = <int>[if (x) 1 else 2, if (!x) 3];
void main() {
  const x = false;
  print([const <int>[...a, if (x) 9 else 8], x]);
}
