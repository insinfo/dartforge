// @dart=2.15
T id<T>(T x) => x;
void main() { var g = id; bool b = 1 > 0; int Function(int) f = b ? g : g; print(f(1)); }
