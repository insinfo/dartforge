// @dart=2.15
T id<T>(T x) => x;
void main() { var g = id; int Function(int) f = (x) => 2; f = g; print(f(1)); }
