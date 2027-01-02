// @dart=2.14
class C { int operator <(Object o) => 1; } void main() { var a = C(), b = 1, c = 2; print(a < b); }
