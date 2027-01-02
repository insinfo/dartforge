// @dart=2.14
T id<T>(T x) => x;
void main() { bool b = 1 > 0; int Function(int) f = b ? id : id; print(f(1)); }
