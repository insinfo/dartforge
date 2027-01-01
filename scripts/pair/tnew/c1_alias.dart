// @dart=3.14
extension type const E(int v) {}
extension type const G<T>(T v) {}
extension type N(int v) {}
extension type const P._(int v) {}
typedef A = E;
const a = A(1), b = A.new(2);
const f = A.new, g = E.new;
void main() => print('$a $b ${f(3)} ${g(4)}');
