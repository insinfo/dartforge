// @dart=2.14
T id<T>(T x) => x;
class A { static T m<T>(T x) => x; }
void main() { int Function(int) f = A.m; print(f(1)); }
