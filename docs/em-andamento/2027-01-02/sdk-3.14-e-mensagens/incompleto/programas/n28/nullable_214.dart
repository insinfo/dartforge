// @dart=2.14
T id<T>(T x) => x;
class A { T m<T>(T x) => x; }
void main() { A? a = A(); int Function(int)? f = a?.m; print(f!(1)); }
