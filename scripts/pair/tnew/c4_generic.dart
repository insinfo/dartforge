// @dart=3.14
extension type const E(int v) {}
extension type const G<T>(T v) {}
extension type N(int v) {}
extension type const P._(int v) {}
typedef A = G<int>;
const s = {G<int>.new, A.new};
void main() => print(s.length);
