// @dart=2.14
T id<T>(T x) => x;
void main() { int Function(int) f = (x) => 2; f = id; print(f(1)); }
