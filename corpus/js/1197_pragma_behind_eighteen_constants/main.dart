// A `dart2js:downcast:check` pragma held by a chain of 18 constants still
// keeps the check at -O3 (FE111: a fixed depth of 16 dropped the pragma).

const p0 = pragma('dart2js:downcast:check');
const p1 = p0;
const p2 = p1;
const p3 = p2;
const p4 = p3;
const p5 = p4;
const p6 = p5;
const p7 = p6;
const p8 = p7;
const p9 = p8;
const p10 = p9;
const p11 = p10;
const p12 = p11;
const p13 = p12;
const p14 = p13;
const p15 = p14;
const p16 = p15;
const p17 = p16;
const p18 = p17;
@p18
@pragma('dart2js:noInline')
String f(dynamic x) { String s = x; return s; }
void main() {
  try { print(f(1)); } on TypeError { print('TypeError'); }
}
