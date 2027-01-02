enum X { a, b; final Object? v = X.a; }
enum Y { a, b(); const Y(); final Object? v = Y.a; }
enum A(final List<int> x) { a([]); final Object? v = [1]; }
enum B(final Object? x, [final Object? y = const []]) { a(1); final Object? v = [1]; }
enum const C(final int x) { a(1); final Object? v = [1]; }
enum D.n(final int x) { a.n(1); final Object? v = [1]; const D() : this.n(1); }
const u = X.b;
const w = [X.b, Y.b];
enum E { a.new(); final Object? v = 1 ~/ 0; }
enum F { a.new(); const F(); final Object? v = F.a; }
class const G([final Object? x = const []]) { final Object? v = [x]; }
const g = G(); const g2 = G(1);
const g3 = identical(g, const G()) ? 1 : 1 ~/ 0;
extension type const H(int x) { static final v = [1]; }
void main() {}
