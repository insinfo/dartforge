// @dart=2.14
T id<T>(T x) => x;
extension on int { T m<T>(T x) => x; }
void main() { int Function(int) f = 1.m; print(f(1)); }
