void main() {
  const b0 = true;
  const b1 = b0 && b0;
  const b2 = b1 && b1;
  const b3 = b2 && b2;
  const b4 = b3 && b3;
  const b5 = b4 && b4;
  const b6 = b5 && b5;
  const b7 = b6 && b6;
  const b8 = b7 && b7;
  const b9 = b8 && b8;
  const b10 = b9 && b9;
  print(const <bool>[b10]);
  print(const <int>[if (b10) 1]);
  f() => const <bool>[b9, !b9];
  print(f());
}
