// @dart=3.14
extension type const E(int v) {}
extension type const G<T>(T v) {}
extension type N(int v) {}
extension type const P._(int v) {}
class K<T> { final Object f; const K() : f = G<T>.new; }
typedef A<X> = G<X>;
class L<T> { final Object f; const L() : f = A<T>.new; }
void main() => print('${const K<int>().f.runtimeType} ${const L<int>().f.runtimeType}');
