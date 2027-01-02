class P { final Object? p; const P(this.p); factory P.g(Object? x) => P(x); }
class Q {}
class R { final int r; const R(this.r) : assert(r > 0); }
class S<T> { final T s; const S(this.s); }
enum D { a }
int y = 1;
const deep = 3;
const bad = 1 ~/ 0;
Object? f() => 1;
enum E0 { x; final Object? v = [1 ~/ 0]; }
enum E1 { x; final Object? v = <int>{1 ~/ 0}; }
enum E2 { x; final Object? v = <int, int>{1: 1 ~/ 0}; }
enum E3 { x; final Object? v = <int, int>{1 ~/ 0: 1}; }
enum E4 { x; final Object? v = (1 ~/ 0,); }
enum E5 { x; final Object? v = (a: 1 ~/ 0); }
enum E6 { x; final Object? v = [[1 ~/ 0]]; }
enum E7 { x; final Object? v = [...[1 ~/ 0]]; }
enum E8 { x; final Object? v = [if (1 ~/ 0 == 0) 1]; }
enum E9 { x; final Object? v = [if (true) 1 ~/ 0]; }
enum E10 { x; final Object? v = [...<int>{1, 1}]; }
enum E11 { x; final Object? v = <int>{1, 1}; }
enum E12 { x; final Object? v = <int, int>{1: 1, 1: 2}; }
enum E13 { x; final Object? v = P(1 ~/ 0); }
enum E14 { x; final Object? v = P(1); }
enum E15 { x; final Object? v = P([1 ~/ 0]); }
enum E16 { x; final Object? v = [P(1 ~/ 0)]; }
enum E17 { x; final Object? v = [P(1)]; }
enum E18 { x; final Object? v = Q(); }
enum E19 { x; final Object? v = [Q()]; }
enum E20 { x; final Object? v = [1]; }
enum E21 { x; final Object? v = [y]; }
enum E22 { x; final Object? v = [f()]; }
enum E23 { x; final Object? v = [() {}]; }
enum E24 { x; final Object? v = f(); }
enum E25 { x; final Object? v = true ? [1 ~/ 0] : 1; }
enum E26 { x; final Object? v = ('${1 ~/ 0}'); }
enum E27 { x; final Object? v = '${[1 ~/ 0]}'; }
enum E28 { x; final Object? v = [1 ~/ 0][0]; }
enum E29 { x; final Object? v = [1].length; }
enum E30 { x; final Object? v = (1 ~/ 0,).$1; }
enum E31 { x; final Object? v = [if (y > 0) 1]; }
enum E32 { x; final Object? v = [for (var i in [1]) i]; }
enum E33 { x; final Object? v = R(-1); }
enum E34 { x; final Object? v = [R(-1)]; }
enum E35 { x; final Object? v = const [1 ~/ 0]; }
enum E36 { x; final Object? v = [const P(1 ~/ 0)]; }
enum E37 { x; final Object? v = P.new; }
enum E38 { x; final Object? v = [P.g(1)]; }
enum E39 { x; final Object? v = [S<int>(1)]; }
enum E40 { x; final Object? v = <num>[1 ~/ 0]; }
enum E41 { x; final Object? v = [null ?? 1 ~/ 0]; }
enum E42 { x; final Object? v = [...?null]; }
enum E43 { x; final Object? v = [...1 as dynamic]; }
enum E44 { x; final Object? v = identical([1], [1]) ? 1 : 1 ~/ 0; }
enum E45 { x; final Object? v = [int]; }
enum E46 { x; final Object? v = [deep]; }
enum E47 { x; final Object? v = [bad]; }
enum E48 { x; final Object? v = bad; }
enum E49 { x; final Object? v = [1 as String]; }
enum E50 { x; final Object? v = [D.values]; }
enum E51 { x; final Object? v = P({1: [1 ~/ 0]}); }
void main() {}
