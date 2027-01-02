// @dart=2.14
T id<T>(T x) => x;
class A { A(); A.n(); }
void main() { var f = A.new; print(f); }
