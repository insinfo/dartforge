class C {
  const C(this.v, [this.w = x]);
  final Object v, w;
  String toString() => 'C($v, $w)';
}
const x = 1;
const a = <C>[C(x), C('t$x')];
void main() {
  const x = 2;
  print([const <C>[...a, C(x)], x]);
}
