// @dart=2.14
T id<T>(T x) => x;
void t([int Function(int) f = id]) { print(f(1)); }
void main() { t(); }
