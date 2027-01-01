// @dart=3.14
extension type const E(int v) {}
extension type const G<T>(T v) {}
extension type N(int v) {}
extension type const P._(int v) {}
typedef A<T extends num> = G<T>;
const a = A(1), b = A<int>(2);
const s = {G.new, A.new};
void main() => print('$a $b ${s.length}');
