class const P(int x) { final int y = 2 ~/ x; final Object z = x > 1 ? x : 'a'.isEmpty; }
const p = P(2);
class const Q(dynamic x) { final int y = x; }
const q = Q(3);
enum const E(int x) { a(1), b(2); final int y = 4 ~/ x; }
class const R<T>(T x) { final List<Object?> y = const []; final bool b = x is T; final bool c = x is int; }
const r = R<num>(3);
void main() => print([p.y, p.z, q.y, E.b.y, r.b, r.c, identical(p, const P(2)), identical(p, const P(1 + 1))]);
