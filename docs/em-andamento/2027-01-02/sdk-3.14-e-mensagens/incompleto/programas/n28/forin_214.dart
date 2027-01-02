// @dart=2.14
T id<T>(T x) => x;
void main() { int Function(int) f; for (f in [id]) { print(f(1)); } }
