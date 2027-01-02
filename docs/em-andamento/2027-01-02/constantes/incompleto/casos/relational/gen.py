import subprocess,concurrent.futures as cf,sys,re
PRE='''class C { const C(this.v); const C.zero() : v = 0; const factory C.red(int v) = C; factory C.plain(int v) => C(v); final int v; }
mixin M {}
class D { const D(); }
class MD = D with M;
extension type const E1(int i) { const E1.named(this.i); const E1.twice(int a) : i = a * 2; const E1.to(int a) : this(a); const factory E1.red(int i) = E1; static const sc = E1(5); }
extension type E2(int i) {}
extension type const EC(C c) {}
extension type const G<T>(T v) {}
extension type const Checked(int i) { const Checked.positive(this.i) : assert(i > 0); }
int v = 1;
const k = 1;
'''
F='''E1(1)
E1.named(1)
E1.twice(1)
E1.to(1)
E1.red(1)
E1.new(1)
E2(1)
E1(v)
E1(k)
E1(1).i
E1(1) as int
E1(1) as Object
E1(1) is int
(E1(1))
-(E1(1) as int)
E1(int.fromEnvironment('x', defaultValue: 1))
EC(C(1))
EC(const C(1))
G<int>(1)
G(1)
Checked.positive(1)
Checked.positive(0)
C(1)
C.zero()
C.red(1)
C.plain(1)
MD()
Duration()
Symbol('a')
int.fromEnvironment('x', defaultValue: 1)
int.fromEnvironment('x', defaultValue: v)
int.fromEnvironment('x')
String.fromEnvironment('x', defaultValue: 'a')
String.fromEnvironment('x' + 'y')
bool.fromEnvironment('x')
bool.hasEnvironment('x')
String.fromEnvironment('x').length
identical(E1(1), 1)
'${int.fromEnvironment('x')}'
true ? E1(1) : 2
false ? E1(v) : 2
false ? C(1) : 2
(E1(1), 2)
[E1(1)]
const [E1(1)]
Object()
List.empty()
E1.sc
new E1(1)
const E1(1)
new C(1)
DateTime.now()
int.parse('1')'''.split('\n')
P={'rel':'void f(Object? o) { if (o case == (%s)) print(1); }','relbare':'void f(Object? o) { if (o case == %s) print(1); }','key':'void f(Object? o) { if (o case {(%s): _}) print(1); }','keybare':'void f(Object? o) { if (o case {%s: _}) print(1); }','less':'void f(num o) { if (o case < (%s)) print(1); }','sw':'int f(Object? o) => switch (o) { == (%s) => 1, _ => 2 };','const':'void f(Object? o) { if (o case const (%s)) print(1); }'}
if __name__=='__main__':
    J=[(i,p) for i in range(len(F)) for p in P]
    import os; os.makedirs('w',exist_ok=True)
    def one(x):
        (i,p),ver,kind=x; f=f'w/{i}_{p}.dart'; open(f,'w').write(PRE+(P[p]%F[i])+'\nvoid main() { f(1); f(const C(1)); f({1: 2}); }\n'.replace('f(1); f(const C(1)); f({1: 2});','f(1);'))
        r=subprocess.run([f'/path/to/tools/dart/{ver}/dart-sdk/bin/dart','compile',kind]+(['-O0'] if kind=='js' else [])+['-o',f'{f}.{ver}.{kind}',f],capture_output=True,text=True)
        return i,p,ver,kind,r.returncode==0,(r.stdout+r.stderr)
    V=[('3.6.2','kernel'),('3.14.5','kernel'),('3.6.2','js')]
    with cf.ThreadPoolExecutor(4) as ex: R=list(ex.map(one,[(j,)+t for j in J for t in V]))
    T={}; 
    for i,p,ver,kind,ok,o in R: T.setdefault((i,p),{})[(ver,kind)]=ok
    print(' '*48,*P)
    for i,s in enumerate(F): print(s.ljust(48),*[''.join('A' if T[i,p][t] else '-' for t in V).ljust(len(p)) for p in P])
