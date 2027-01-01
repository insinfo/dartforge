// @dart=3.14
extension type const E(int v) {}
extension type const G<T>(T v) {}
extension type N(int v) {}
extension type const P._(int v) {}
typedef A = P;
const a = A._(1);
const f = A._;
void main() => print('$a ${f(2)}');
