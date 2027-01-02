// @dart=2.14
T id<T>(T x) => x;
void main() { T g<T>(T x) => x; int Function(int) f = g; print(f(1)); }
