const x = 1;
const m = <int, Object>{x: 'k$x'};
const s = <Object>{x, 's$x'};
void main() {
  const x = 2;
  print([const <int, Object>{...m, 5: x}, const <Object>{...s, x}, x]);
}
