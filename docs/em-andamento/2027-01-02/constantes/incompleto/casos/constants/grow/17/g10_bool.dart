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
const b11 = b10 && b10;
const b12 = b11 && b11;
const b13 = b12 && b12;
const b14 = b13 && b13;
const b15 = b14 && b14;
const b16 = b15 && b15;
const b17 = b16 && b16;
void main() {
  print(const <bool>[b17]);
  print(const <int>[if (b17) 1]);
}
