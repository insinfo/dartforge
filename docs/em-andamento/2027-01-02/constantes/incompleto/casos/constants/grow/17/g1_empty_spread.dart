const n0 = <Object>[];
const n1 = <Object>[...n0, ...n0];
const n2 = <Object>[...n1, ...n1];
const n3 = <Object>[...n2, ...n2];
const n4 = <Object>[...n3, ...n3];
const n5 = <Object>[...n4, ...n4];
const n6 = <Object>[...n5, ...n5];
const n7 = <Object>[...n6, ...n6];
const n8 = <Object>[...n7, ...n7];
const n9 = <Object>[...n8, ...n8];
const n10 = <Object>[...n9, ...n9];
const n11 = <Object>[...n10, ...n10];
const n12 = <Object>[...n11, ...n11];
const n13 = <Object>[...n12, ...n12];
const n14 = <Object>[...n13, ...n13];
const n15 = <Object>[...n14, ...n14];
const n16 = <Object>[...n15, ...n15];
const n17 = <Object>[...n16, ...n16];
void main() {
  print(identical(n17, const <Object>[]));
}
