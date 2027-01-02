class P { final Object? p; const P(this.p); factory P.g(Object? x) => P(x); }
class Q {}
class R { final int r; const R(this.r) : assert(r > 0); }
class S<T> { final T s; const S(this.s); }
enum D { a }
int y = 1;
const deep = 3;
const bad = 1 ~/ 0;
Object? f() => 1;
class C0 { const C0(); late final Object? v = [1 ~/ 0]; }
class C1 { const C1(); late final Object? v = <int>{1 ~/ 0}; }
class C2 { const C2(); late final Object? v = <int, int>{1: 1 ~/ 0}; }
class C3 { const C3(); late final Object? v = <int, int>{1 ~/ 0: 1}; }
class C4 { const C4(); late final Object? v = (1 ~/ 0,); }
class C5 { const C5(); late final Object? v = (a: 1 ~/ 0); }
class C6 { const C6(); late final Object? v = [[1 ~/ 0]]; }
class C7 { const C7(); late final Object? v = [...[1 ~/ 0]]; }
class C8 { const C8(); late final Object? v = [if (1 ~/ 0 == 0) 1]; }
class C9 { const C9(); late final Object? v = [if (true) 1 ~/ 0]; }
class C10 { const C10(); late final Object? v = [...<int>{1, 1}]; }
class C11 { const C11(); late final Object? v = <int>{1, 1}; }
class C12 { const C12(); late final Object? v = <int, int>{1: 1, 1: 2}; }
class C13 { const C13(); late final Object? v = P(1 ~/ 0); }
class C14 { const C14(); late final Object? v = P(1); }
class C15 { const C15(); late final Object? v = P([1 ~/ 0]); }
class C16 { const C16(); late final Object? v = [P(1 ~/ 0)]; }
class C17 { const C17(); late final Object? v = [P(1)]; }
class C18 { const C18(); late final Object? v = Q(); }
class C19 { const C19(); late final Object? v = [Q()]; }
class C20 { const C20(); late final Object? v = [1]; }
class C21 { const C21(); late final Object? v = [y]; }
class C22 { const C22(); late final Object? v = [f()]; }
class C23 { const C23(); late final Object? v = [() {}]; }
class C24 { const C24(); late final Object? v = f(); }
class C25 { const C25(); late final Object? v = true ? [1 ~/ 0] : 1; }
class C26 { const C26(); late final Object? v = ('${1 ~/ 0}'); }
class C27 { const C27(); late final Object? v = '${[1 ~/ 0]}'; }
class C28 { const C28(); late final Object? v = [1 ~/ 0][0]; }
class C29 { const C29(); late final Object? v = [1].length; }
class C30 { const C30(); late final Object? v = (1 ~/ 0,).$1; }
class C31 { const C31(); late final Object? v = [if (y > 0) 1]; }
class C32 { const C32(); late final Object? v = [for (var i in [1]) i]; }
class C33 { const C33(); late final Object? v = R(-1); }
class C34 { const C34(); late final Object? v = [R(-1)]; }
class C35 { const C35(); late final Object? v = const [1 ~/ 0]; }
class C36 { const C36(); late final Object? v = [const P(1 ~/ 0)]; }
class C37 { const C37(); late final Object? v = P.new; }
class C38 { const C38(); late final Object? v = [P.g(1)]; }
class C39 { const C39(); late final Object? v = [S<int>(1)]; }
class C40 { const C40(); late final Object? v = <num>[1 ~/ 0]; }
class C41 { const C41(); late final Object? v = [null ?? 1 ~/ 0]; }
class C42 { const C42(); late final Object? v = [...?null]; }
class C43 { const C43(); late final Object? v = [...1 as dynamic]; }
class C44 { const C44(); late final Object? v = identical([1], [1]) ? 1 : 1 ~/ 0; }
class C45 { const C45(); late final Object? v = [int]; }
class C46 { const C46(); late final Object? v = [deep]; }
class C47 { const C47(); late final Object? v = [bad]; }
class C48 { const C48(); late final Object? v = bad; }
class C49 { const C49(); late final Object? v = [1 as String]; }
class C50 { const C50(); late final Object? v = [D.values]; }
class C51 { const C51(); late final Object? v = P({1: [1 ~/ 0]}); }
void main() {}
