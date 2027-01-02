const x = 1;
const a = <Object>[<int>[x]];
void main() {
  const x = 2;
  print([const <Object>[...a], const <int>[x]]);
  print(identical((const <Object>[...a])[0], const <int>[1]));
}
