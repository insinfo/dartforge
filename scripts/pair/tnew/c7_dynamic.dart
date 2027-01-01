// @dart=3.14
extension type const E(int v) {}
extension type const G<T>(T v) {}
extension type N(int v) {}
extension type const P._(int v) {}
typedef A = E;
const dynamic d = 's';
const a = A(d);
const b = E(d);
void main() => print('$a $b');
