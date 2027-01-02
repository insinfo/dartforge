// @dart=2.15
T id<T>(T x) => x;
class A { A(); A.n(); }
void main() { var f = A.new; print(f); }
