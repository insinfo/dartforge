void main() {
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
  print(identical(n10, const <Object>[]));
}
