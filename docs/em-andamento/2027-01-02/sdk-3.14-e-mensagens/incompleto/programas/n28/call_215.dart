// @dart=2.15
class C { T call<T>(T x) => x; }
int Function(int) f = C();
void main() { print(f(1)); }
