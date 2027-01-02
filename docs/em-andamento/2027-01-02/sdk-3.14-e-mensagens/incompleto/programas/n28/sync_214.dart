// @dart=2.14
T id<T>(T x) => x;
Iterable<int Function(int)> t() sync* { yield id; }
void main() { print(t().first(1)); }
