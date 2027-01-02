P={}
E="extension type const E(int v) {}\nextension type const G<T>(T v) {}\nextension type N(int v) {}\nextension type const P._(int v) {}\n"
# FE89
P['s1_missing']="class A { A(); }\nclass B extends A { B(super.x) : super.new(); }\nvoid main() => print(B(1));\n"
P['s2_named_only']="class A { final int x; A.n(this.x); }\nclass B extends A { B(super.x) : super.new(); }\nvoid main() => print(B(1));\n"
P['s3_mixin']="class A { final int x; A(this.x); }\nmixin M {}\nclass B extends A with M { B(super.x) : super.new(); }\nclass C = A with M;\nclass D extends C { D(super.x) : super.new(); }\nvoid main() => print('${B(1).x} ${D(2).x}');\n"
P['s4_type']="class A { final int x; A(this.x); }\nclass B extends A { B(String super.x) : super.new(); }\nvoid main() => print(B('a'));\n"
P['s5_generic']="class A<T> { final T x; final T? y; A(this.x, {this.y}); }\nclass B extends A<int> { B(super.x, {super.y}) : super.new(); }\nvoid main() { final b = B(1, y: 2); print('${b.x} ${b.y}'); }\n"
P['s6_both']="class A { final int x, z; A(this.x, this.z); }\nclass B extends A { B(super.x) : super.new(3); }\nvoid main() => print(B(1));\n"
P['s7_const']="class A { final int x; const A(this.x); }\nclass B extends A { const B(super.x) : super.new(); }\nvoid main() { const b = B(7); print(b.x); }\n"
P['s8_implicit']="class A {}\nclass B extends A { B(super.x) : super.new(); }\nvoid main() => print(B(1));\n"
P['s9_factory']="class A { A.r(); factory A(int x) => A.r(); }\nclass B extends A { B(super.x) : super.new(); }\nvoid main() => print(B(1));\n"
# FE87
P['d1_duplicate']="extension type E.new(int v) { E(int v) : this.new(v); }\nvoid main() => print(E(1));\n"
P['d2_duplicate_new']="extension type E(int v) { E.new(int v) : this(v); }\nvoid main() => print(E(1));\n"
P['d3_no_unnamed']=E+"void main() => print(P(1));\n"
P['d4_new_of_named']=E+"void main() => print(P.new(1));\n"
P['d5_const_new']="extension type const E.new(int v) {}\nextension type F.new(int v) {}\nvoid main() { const a = E(1); const b = E.new(2); const c = F(3); print('$a $b $c'); }\n"
P['d6_cycle']="extension type E._(int v) { E.new(int v) : this(v); }\nvoid main() => print(E(1));\n"
# FE88
P['c1_alias']=E+"typedef A = E;\nconst a = A(1), b = A.new(2);\nconst f = A.new, g = E.new;\nvoid main() => print('$a $b ${f(3)} ${g(4)}');\n"
P['c2_not_const']=E+"typedef A = N;\nconst a = A(1);\nconst f = A.new;\nvoid main() => print('$a ${f(3)}');\n"
P['c3_same']=E+"typedef A = E;\nconst s = {E.new, A.new};\nvoid main() => print(s.length);\n"
P['c4_generic']=E+"typedef A = G<int>;\nconst s = {G<int>.new, A.new};\nvoid main() => print(s.length);\n"
P['c5_generic_alias']=E+"typedef A<T extends num> = G<T>;\nconst a = A(1), b = A<int>(2);\nconst s = {G.new, A.new};\nvoid main() => print('$a $b ${s.length}');\n"
P['c6_bad_argument']=E+"typedef A = E;\nfinal n = 1;\nconst a = A(n);\nconst b = E(n);\nvoid main() => print('$a $b');\n"
P['c7_dynamic']=E+"typedef A = E;\nconst dynamic d = 's';\nconst a = A(d);\nconst b = E(d);\nvoid main() => print('$a $b');\n"
P['c8_nullable']=E+"typedef A = E?;\nconst a = A(1);\nconst f = A.new;\nvoid main() => print('$a $f');\n"
P['c9_places']=E+"typedef A = E;\nclass C { final Object? f; const C([this.f = A.new]); const C.i() : f = A.new; const C.j() : f = const A(2); }\n@A(1)\n@E(1)\nvoid g([Object? e = const A(1)]) => print(e);\nvoid main() { g(); print((const C.j()).f); switch (1 as Object?) { case const A(1): print('one'); } print(const C() == const C.i()); }\n"
P['c10_named']=E+"typedef A = P;\nconst a = A._(1);\nconst f = A._;\nvoid main() => print('$a ${f(2)}');\n"
P['c11_private_new']=E+"typedef A = P;\nconst a = A(1);\nconst f = A.new;\nvoid main() => print('$a $f');\n"
P['c12_arguments']=E+"typedef A = E;\nconst a = A();\nconst b = A(1, 2);\nconst c = A('s');\nvoid main() => print('$a $b $c');\n"
P['c13_parameter']=E+"class K<T> { final Object f; const K() : f = G<T>.new; }\ntypedef A<X> = G<X>;\nclass L<T> { final Object f; const L() : f = A<T>.new; }\nvoid main() => print('${const K<int>().f.runtimeType} ${const L<int>().f.runtimeType}');\n"
P['c14_shadowed']=E+"typedef A = E;\nvoid main() { const a = A(1); const l = [A(2), E(3)]; const m = {A(1): 1, E(1): 2}; print('$a $l $m'); }\n"
for k,v in P.items(): open(k+'.dart','w').write(v)
open('e.dart','w').write(E+"typedef A = E;\n")
open('c15_deferred.dart','w').write("import 'e.dart' deferred as p;\nconst a = p.A(1);\nconst f = p.A.new;\nconst g = p.E.new;\nvoid main() async { await p.loadLibrary(); print('$a $f $g'); }\n")
open('c16_prefix.dart','w').write("import 'e.dart' as p;\nconst a = p.A(1);\nconst f = p.A.new;\nconst g = p.E.new;\nvoid main() => print('$a ${f(2)} ${g(3)}');\n")
