// @dart=2.14
T id<T>(T x) => x;
class A { final T Function<T>(T) g = id; }
void main() { int Function(int) f = A().g; print(f(1)); }
