const n0 = <Object, Object>{};
const n1 = <Object, Object>{...n0, ...n0};
const n2 = <Object, Object>{...n1, ...n1};
const n3 = <Object, Object>{...n2, ...n2};
const n4 = <Object, Object>{...n3, ...n3};
const n5 = <Object, Object>{...n4, ...n4};
const n6 = <Object, Object>{...n5, ...n5};
const n7 = <Object, Object>{...n6, ...n6};
const n8 = <Object, Object>{...n7, ...n7};
const n9 = <Object, Object>{...n8, ...n8};
const n10 = <Object, Object>{...n9, ...n9};
void main() {
  print(identical(n10, const <Object, Object>{}));
}
