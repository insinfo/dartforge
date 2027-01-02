class P {
  const P(this.a, this.b);
  final Object a, b;
}
void main() {
  const a0 = P(1, 2), b0 = P(2, 1);
  const a1 = P(a0, b0), b1 = P(b0, a0);
  const a2 = P(a1, b1), b2 = P(b1, a1);
  const a3 = P(a2, b2), b3 = P(b2, a2);
  const a4 = P(a3, b3), b4 = P(b3, a3);
  const a5 = P(a4, b4), b5 = P(b4, a4);
  const a6 = P(a5, b5), b6 = P(b5, a5);
  const a7 = P(a6, b6), b7 = P(b6, a6);
  const a8 = P(a7, b7), b8 = P(b7, a7);
  const a9 = P(a8, b8), b9 = P(b8, a8);
  const a10 = P(a9, b9), b10 = P(b9, a9);
  print(identical(a10, b10));
}
