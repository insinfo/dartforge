const a0 = <Object>[1];
const a1 = <Object>[a0, a0];
const a2 = <Object>[a1, a1];
const a3 = <Object>[a2, a2];
const a4 = <Object>[a3, a3];
const a5 = <Object>[a4, a4];
const a6 = <Object>[a5, a5];
const a7 = <Object>[a6, a6];
const a8 = <Object>[a7, a7];
const a9 = <Object>[a8, a8];
const a10 = <Object>[a9, a9];
void main() {
  Object o = a10;
  switch (o) {
    case const <Object>[a9, a9]:
      print('same');
    default:
      print('other');
  }
}
