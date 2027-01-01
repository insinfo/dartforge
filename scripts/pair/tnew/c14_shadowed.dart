// @dart=3.14
extension type const E(int v) {}
extension type const G<T>(T v) {}
extension type N(int v) {}
extension type const P._(int v) {}
typedef A = E;
void main() { const a = A(1); const l = [A(2), E(3)]; const m = {A(1): 1, E(1): 2}; print('$a $l $m'); }
