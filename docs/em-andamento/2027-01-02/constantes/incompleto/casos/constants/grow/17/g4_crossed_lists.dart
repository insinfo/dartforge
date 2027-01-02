void main() {
  const a0 = <Object>[1], b0 = <Object>[2];
  const a1 = <Object>[a0, b0], b1 = <Object>[b0, a0];
  const a2 = <Object>[a1, b1], b2 = <Object>[b1, a1];
  const a3 = <Object>[a2, b2], b3 = <Object>[b2, a2];
  const a4 = <Object>[a3, b3], b4 = <Object>[b3, a3];
  const a5 = <Object>[a4, b4], b5 = <Object>[b4, a4];
  const a6 = <Object>[a5, b5], b6 = <Object>[b5, a5];
  const a7 = <Object>[a6, b6], b7 = <Object>[b6, a6];
  const a8 = <Object>[a7, b7], b8 = <Object>[b7, a7];
  const a9 = <Object>[a8, b8], b9 = <Object>[b8, a8];
  const a10 = <Object>[a9, b9], b10 = <Object>[b9, a9];
  const a11 = <Object>[a10, b10], b11 = <Object>[b10, a10];
  const a12 = <Object>[a11, b11], b12 = <Object>[b11, a11];
  const a13 = <Object>[a12, b12], b13 = <Object>[b12, a12];
  const a14 = <Object>[a13, b13], b14 = <Object>[b13, a13];
  const a15 = <Object>[a14, b14], b15 = <Object>[b14, a14];
  const a16 = <Object>[a15, b15], b16 = <Object>[b15, a15];
  const a17 = <Object>[a16, b16], b17 = <Object>[b16, a16];
  print(identical(a17, b17));
}
