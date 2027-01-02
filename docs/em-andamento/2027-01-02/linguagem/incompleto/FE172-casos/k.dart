const dynamic s = '';
int y = 1;
class Q {}
class const A() { final Object? v = [1 ~/ 0]; }
const a = A();
class const B() { final Object? v = [Q()]; }
const b = B();
class const C() { final Object? v = [1]; }
const c = C();
class const D(int x) { final Object? v = [x ~/ 0]; }
const d = D(1);
class const E(int x) { final Object? v = [x]; }
const e = E(1);
class const F(int x) { final int v = s; }
const f = F(1);
class const G(int x) { final int v = x ~/ 0; }
const g = G(1);
class const H(int x) { final Object? v = {x: 1 ~/ 0}; }
const h = H(1);
const h2 = [H(1)];
enum I(final int x) { a(1); final Object? v = [1 ~/ 0]; }
enum J(final int x) { a(0); final Object? v = 1 ~/ x; }
enum K(final int x) { a(0); final Object? v = [Q()]; }
enum N(final int x) { a(0); final int v = s; }
class const O(final int x, {final int w = 1}) { const O.n() : this(0); final Object? v = 1 ~/ x; }
const o = O.n();
void main() {}
