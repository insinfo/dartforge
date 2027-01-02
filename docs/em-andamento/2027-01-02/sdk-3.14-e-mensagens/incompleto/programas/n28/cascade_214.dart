// @dart=2.14
T id<T>(T x) => x;
class A { late int Function(int) f; }
void main() { var g = id; var a = A()..f = g; print(a.f(1)); }
