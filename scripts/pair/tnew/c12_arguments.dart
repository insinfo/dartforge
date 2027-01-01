// @dart=3.14
extension type const E(int v) {}
extension type const G<T>(T v) {}
extension type N(int v) {}
extension type const P._(int v) {}
typedef A = E;
const a = A();
const b = A(1, 2);
const c = A('s');
void main() => print('$a $b $c');
