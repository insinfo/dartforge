const x = 1;
const a = <String>['v$x'];
void main() {
  const x = 2;
  print([const <String>[...a], x]);
}
