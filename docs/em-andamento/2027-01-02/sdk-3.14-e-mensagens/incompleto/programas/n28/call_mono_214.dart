// @dart=2.14
class C { int call(int x) => x; }
int Function(int) f = C();
void main() { print(f(1)); }
