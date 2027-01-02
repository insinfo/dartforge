class P { final Object? p; const P(this.p); factory P.g(Object? x) => P(x); }
class Q {}
class R { final int r; const R(this.r) : assert(r > 0); }
class S<T> { final T s; const S(this.s); }
enum D { a }
int y = 1;
const deep = 3;
const bad = 1 ~/ 0;
Object? f() => 1;
class C0 { const C0(); final Object? v = [1 ~/ 0]; } const o0 = C0();
class C1 { const C1(); final Object? v = <int>{1 ~/ 0}; } const o1 = C1();
class C2 { const C2(); final Object? v = <int, int>{1: 1 ~/ 0}; } const o2 = C2();
class C3 { const C3(); final Object? v = <int, int>{1 ~/ 0: 1}; } const o3 = C3();
class C4 { const C4(); final Object? v = (1 ~/ 0,); } const o4 = C4();
class C5 { const C5(); final Object? v = (a: 1 ~/ 0); } const o5 = C5();
class C6 { const C6(); final Object? v = [[1 ~/ 0]]; } const o6 = C6();
class C7 { const C7(); final Object? v = [...[1 ~/ 0]]; } const o7 = C7();
class C8 { const C8(); final Object? v = [if (1 ~/ 0 == 0) 1]; } const o8 = C8();
class C9 { const C9(); final Object? v = [if (true) 1 ~/ 0]; } const o9 = C9();
class C10 { const C10(); final Object? v = [...<int>{1, 1}]; } const o10 = C10();
class C11 { const C11(); final Object? v = <int>{1, 1}; } const o11 = C11();
class C12 { const C12(); final Object? v = <int, int>{1: 1, 1: 2}; } const o12 = C12();
class C13 { const C13(); final Object? v = P(1 ~/ 0); } const o13 = C13();
class C14 { const C14(); final Object? v = P(1); } const o14 = C14();
class C15 { const C15(); final Object? v = P([1 ~/ 0]); } const o15 = C15();
class C16 { const C16(); final Object? v = [P(1 ~/ 0)]; } const o16 = C16();
class C17 { const C17(); final Object? v = [P(1)]; } const o17 = C17();
class C18 { const C18(); final Object? v = Q(); } const o18 = C18();
class C19 { const C19(); final Object? v = [Q()]; } const o19 = C19();
class C20 { const C20(); final Object? v = [1]; } const o20 = C20();
class C21 { const C21(); final Object? v = [y]; } const o21 = C21();
class C22 { const C22(); final Object? v = [f()]; } const o22 = C22();
class C23 { const C23(); final Object? v = [() {}]; } const o23 = C23();
class C24 { const C24(); final Object? v = f(); } const o24 = C24();
class C25 { const C25(); final Object? v = true ? [1 ~/ 0] : 1; } const o25 = C25();
class C26 { const C26(); final Object? v = ('${1 ~/ 0}'); } const o26 = C26();
class C27 { const C27(); final Object? v = '${[1 ~/ 0]}'; } const o27 = C27();
class C28 { const C28(); final Object? v = [1 ~/ 0][0]; } const o28 = C28();
class C29 { const C29(); final Object? v = [1].length; } const o29 = C29();
class C30 { const C30(); final Object? v = (1 ~/ 0,).$1; } const o30 = C30();
class C31 { const C31(); final Object? v = [if (y > 0) 1]; } const o31 = C31();
class C32 { const C32(); final Object? v = [for (var i in [1]) i]; } const o32 = C32();
class C33 { const C33(); final Object? v = R(-1); } const o33 = C33();
class C34 { const C34(); final Object? v = [R(-1)]; } const o34 = C34();
class C35 { const C35(); final Object? v = const [1 ~/ 0]; } const o35 = C35();
class C36 { const C36(); final Object? v = [const P(1 ~/ 0)]; } const o36 = C36();
class C37 { const C37(); final Object? v = P.new; } const o37 = C37();
class C38 { const C38(); final Object? v = [P.g(1)]; } const o38 = C38();
class C39 { const C39(); final Object? v = [S<int>(1)]; } const o39 = C39();
class C40 { const C40(); final Object? v = <num>[1 ~/ 0]; } const o40 = C40();
class C41 { const C41(); final Object? v = [null ?? 1 ~/ 0]; } const o41 = C41();
class C42 { const C42(); final Object? v = [...?null]; } const o42 = C42();
class C43 { const C43(); final Object? v = [...1 as dynamic]; } const o43 = C43();
class C44 { const C44(); final Object? v = identical([1], [1]) ? 1 : 1 ~/ 0; } const o44 = C44();
class C45 { const C45(); final Object? v = [int]; } const o45 = C45();
class C46 { const C46(); final Object? v = [deep]; } const o46 = C46();
class C47 { const C47(); final Object? v = [bad]; } const o47 = C47();
class C48 { const C48(); final Object? v = bad; } const o48 = C48();
class C49 { const C49(); final Object? v = [1 as String]; } const o49 = C49();
class C50 { const C50(); final Object? v = [D.values]; } const o50 = C50();
class C51 { const C51(); final Object? v = P({1: [1 ~/ 0]}); } const o51 = C51();
void main() {}
