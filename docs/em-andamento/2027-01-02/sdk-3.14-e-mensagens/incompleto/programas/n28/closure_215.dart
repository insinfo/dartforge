// @dart=2.15
T id<T>(T x) => x;
void main() { int Function(int) f = <T>(T x) => x; print(f(1)); }
