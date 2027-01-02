class const P(int x) {
  final int y = x + 1;
  const P.zero() : this(4);
}
enum const E(int x) {
  a(1), b.zero();
  final int y = x * 10;
  const E.zero() : this(7);
}
const p = P.zero();
void main() => print([p.y, const P(1).y, E.a.y, E.b.y]);
