// @dart=2.14
T id<T>(T x) => x;
void main() { var g = id; dynamic d = g; int Function(int) f = d; print(f(1)); }
