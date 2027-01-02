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
const n11 = <Object, Object>{...n10, ...n10};
const n12 = <Object, Object>{...n11, ...n11};
const n13 = <Object, Object>{...n12, ...n12};
const n14 = <Object, Object>{...n13, ...n13};
const n15 = <Object, Object>{...n14, ...n14};
const n16 = <Object, Object>{...n15, ...n15};
const n17 = <Object, Object>{...n16, ...n16};
void main() {
  print(identical(n17, const <Object, Object>{}));
}
