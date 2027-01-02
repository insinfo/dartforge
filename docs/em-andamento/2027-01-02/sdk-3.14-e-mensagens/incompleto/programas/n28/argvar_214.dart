// @dart=2.14
T id<T>(T x) => x;
void t(int Function(int) f) { print(f(1)); }
void main() { var g = id; t(g); }
