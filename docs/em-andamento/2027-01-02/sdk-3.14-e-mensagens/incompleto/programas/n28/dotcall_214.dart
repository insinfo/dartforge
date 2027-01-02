// @dart=2.14
T id<T>(T x) => x;
int Function(int) f = id.call;
void main() { print(f(1)); }
