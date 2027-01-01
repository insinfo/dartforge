// @dart=3.14
extension type const E(int v) {}
extension type const G<T>(T v) {}
extension type N(int v) {}
extension type const P._(int v) {}
typedef A = N;
const a = A(1);
const f = A.new;
void main() => print('$a ${f(3)}');
