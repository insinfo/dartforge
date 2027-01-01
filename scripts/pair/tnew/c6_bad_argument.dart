// @dart=3.14
extension type const E(int v) {}
extension type const G<T>(T v) {}
extension type N(int v) {}
extension type const P._(int v) {}
typedef A = E;
final n = 1;
const a = A(n);
const b = E(n);
void main() => print('$a $b');
