class P { final Object? p; const P(this.p); factory P.g(Object? x) => P(x); }
class Q {}
class R { final int r; const R(this.r) : assert(r > 0); }
class S<T> { final T s; const S(this.s); }
enum D { a }
int y = 1;
const deep = 3;
const bad = 1 ~/ 0;
Object? f() => 1;
class C0 { C0(); final Object? v = [1 ~/ 0]; }
class C1 { C1(); final Object? v = <int>{1 ~/ 0}; }
class C2 { C2(); final Object? v = <int, int>{1: 1 ~/ 0}; }
class C3 { C3(); final Object? v = <int, int>{1 ~/ 0: 1}; }
class C4 { C4(); final Object? v = (1 ~/ 0,); }
class C5 { C5(); final Object? v = (a: 1 ~/ 0); }
class C6 { C6(); final Object? v = [[1 ~/ 0]]; }
class C7 { C7(); final Object? v = [...[1 ~/ 0]]; }
class C8 { C8(); final Object? v = [if (1 ~/ 0 == 0) 1]; }
class C9 { C9(); final Object? v = [if (true) 1 ~/ 0]; }
class C10 { C10(); final Object? v = [...<int>{1, 1}]; }
class C11 { C11(); final Object? v = <int>{1, 1}; }
class C12 { C12(); final Object? v = <int, int>{1: 1, 1: 2}; }
class C13 { C13(); final Object? v = P(1 ~/ 0); }
class C14 { C14(); final Object? v = P(1); }
class C15 { C15(); final Object? v = P([1 ~/ 0]); }
class C16 { C16(); final Object? v = [P(1 ~/ 0)]; }
class C17 { C17(); final Object? v = [P(1)]; }
class C18 { C18(); final Object? v = Q(); }
class C19 { C19(); final Object? v = [Q()]; }
class C20 { C20(); final Object? v = [1]; }
class C21 { C21(); final Object? v = [y]; }
class C22 { C22(); final Object? v = [f()]; }
class C23 { C23(); final Object? v = [() {}]; }
class C24 { C24(); final Object? v = f(); }
class C25 { C25(); final Object? v = true ? [1 ~/ 0] : 1; }
class C26 { C26(); final Object? v = ('${1 ~/ 0}'); }
class C27 { C27(); final Object? v = '${[1 ~/ 0]}'; }
class C28 { C28(); final Object? v = [1 ~/ 0][0]; }
class C29 { C29(); final Object? v = [1].length; }
class C30 { C30(); final Object? v = (1 ~/ 0,).$1; }
class C31 { C31(); final Object? v = [if (y > 0) 1]; }
class C32 { C32(); final Object? v = [for (var i in [1]) i]; }
class C33 { C33(); final Object? v = R(-1); }
class C34 { C34(); final Object? v = [R(-1)]; }
class C35 { C35(); final Object? v = const [1 ~/ 0]; }
class C36 { C36(); final Object? v = [const P(1 ~/ 0)]; }
class C37 { C37(); final Object? v = P.new; }
class C38 { C38(); final Object? v = [P.g(1)]; }
class C39 { C39(); final Object? v = [S<int>(1)]; }
class C40 { C40(); final Object? v = <num>[1 ~/ 0]; }
class C41 { C41(); final Object? v = [null ?? 1 ~/ 0]; }
class C42 { C42(); final Object? v = [...?null]; }
class C43 { C43(); final Object? v = [...1 as dynamic]; }
class C44 { C44(); final Object? v = identical([1], [1]) ? 1 : 1 ~/ 0; }
class C45 { C45(); final Object? v = [int]; }
class C46 { C46(); final Object? v = [deep]; }
class C47 { C47(); final Object? v = [bad]; }
class C48 { C48(); final Object? v = bad; }
class C49 { C49(); final Object? v = [1 as String]; }
class C50 { C50(); final Object? v = [D.values]; }
class C51 { C51(); final Object? v = P({1: [1 ~/ 0]}); }
void main() {}
