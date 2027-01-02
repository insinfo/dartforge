class P {
  const P(this.a, this.b);
  final Object a, b;
}
const a0 = P(1, 2);
const a1 = P(a0, a0);
const a2 = P(a1, a1);
const a3 = P(a2, a2);
const a4 = P(a3, a3);
const a5 = P(a4, a4);
const a6 = P(a5, a5);
const a7 = P(a6, a6);
const a8 = P(a7, a7);
const a9 = P(a8, a8);
const a10 = P(a9, a9);
const a11 = P(a10, a10);
const a12 = P(a11, a11);
const a13 = P(a12, a12);
const a14 = P(a13, a13);
const a15 = P(a14, a14);
const a16 = P(a15, a15);
const a17 = P(a16, a16);
void main() {
  print(identical(const P(a16, a16), a17));
}
