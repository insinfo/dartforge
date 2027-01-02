# One line of Dart per cell: the form F written in the part of a constant that is not evaluated,
# in each place where a constant is required. usage: forms.py OUTDIR [PLACE...]; writes table.json
import sys,re,subprocess,os,json,concurrent.futures as cf
O=os.path.abspath(sys.argv[1]); os.makedirs(O,exist_ok=True)
DART="/path/to/tools/dart/%s/dart-sdk/bin/dart"
H="/path/to/dartforge/target/tmp-apps/tri"; B=H+"/bin/"+os.environ.get("BIN","m7")
sdk="/path/to/tools/dart/3.6.2/dart-sdk"
env=dict(os.environ,DARTFORGE_DART_SDK_JS="/path/to/dartforge/runtime/ddc/dart_sdk.js",DARTFORGE_LIB=B+"/lib",DARTFORGE_NATIVE_SDK=B+"/native_sdk",DARTFORGE_NATIVE_CACHE=H+"/cache/"+os.path.basename(B),DARTFORGE_CACHE_DIR=H+"/cache/js-"+os.path.basename(B),DARTFORGE_SDK_LIB=sdk+"/lib",DART_SDK=sdk,DARTFORGE_DART_SDK=sdk,DARTFORGE_HEAP_MAX_MB="256",DARTFORGE_LLVM_DIR="/path/to/llvm/LLVM-22.1.8-macOS-ARM64")
PRE='''import 'dart:async' deferred as d show Future, Completer, Zone;
import 'dart:math' as math;
const dynamic dyn = 'a'; const s = 'a'; const i = 3; const li = [1]; const b = true; const String? ns = null;
final fin = 1; int v = 0; int get g => 1; int fn(int x) => x; T id<T>(T x) => x;
class C { const C([this.v = 0]); C.plain() : v = 0; const factory C.f() = C; factory C.nf() => C(); final int v; int get ig => 1;
  static int sm() => 1; static final sf = 1; static int sv = 1; static int get sg => 1; static const sc = 1; static const cc = C(); }
class M { const M([this.o]); final Object? o; }
class G<T> { const G(); } typedef A = C; typedef AG = G<int>;
extension type const E1(int i) {} extension type E2(int i) {}
enum En { a, b }
extension X on int { static const xc = 1; static int xs() => 1; int get xg => 1; }
'''
FORMS=r'''C(dyn)
const C(dyn)
new C()
C()
const C()
C.plain()
const C.plain()
C.f()
C.nf()
A(1)
G<int>()
AG()
E1(1)
const E1(1)
E2(1)
M(1 ~/ 0)
M(fn(1))
const M(fn(1))
M('a'.isEmpty)
[1]
const [1]
[1 ~/ 0]
const [1 ~/ 0]
[fn(1)]
{1}
{1, 1}
const {1, 1}
{1: 2, 1: 3}
const {1: 2, 1: 3}
[C()]
[new C()]
const [new C()]
1 ~/ 0
'a'.isEmpty
s.isEmpty
(s).isEmpty
math.pi.isNaN
'a'.length
s.length
(s).length
li.length
li.isEmpty
En.a.index
En.a
i.xg
dyn.x
dyn.length
C.cc.v
C().v
const C().v
const C().ig
C.cc.ig
'a'.toUpperCase()
s.toUpperCase()
fn(1)
id<int>(1)
identical(1, 2)
identical(1, fn(1))
identical(1, C())
fin
v
g
(fin)
() => 1
(int x) { return x; }
fn
id
id<int>
'a'.toUpperCase
s.toUpperCase
C.sm
C.sm()
C.sf
C.sv
C.sg
C.sc
C.new
C.plain
C.nf
X.xc
X.xs
X.xs()
math.pi
math.max
math.max(1, 2)
d.Future
d.Completer.new
d.Zone.root
d.Completer()
throw 1
v = 1
v++
--v
-dyn
!dyn
~dyn
-i
dyn + 1
dyn && true
b && dyn
dyn ? 1 : 2
b ? fn(1) : 2
ns ?? fn(1)
b || fin == 1
dyn == 1
C() == C()
const C() == const C()
dyn < 1
i < 2
'a' + 'b'
s * 2
dyn as int
fn(1) as int
dyn is int
dyn is! int
C() is C
dyn!
ns!
fn(1)!
'$dyn'
'${fn(1)}'
'${C()}'
'${const C()}'
'$li'
[if (dyn) 1]
[if (b) fn(1)]
[if (b) 1 else fn(1)]
[for (var x in li) x]
[for (var x = 0; x < 1; x++) x]
[...li]
[...dyn]
[...?ns]
[...'a']
{...li}
{...dyn}
(1, 2)
(1, fn(1))
(1, C())
(1, C.plain())
(1, 2).$1
#sym
int
List<int>
List<int>.filled
List.filled(1, 0)
d.Future<int>
switch (1) { _ => 2 }
s?.length
s?.isEmpty
ns?.length
s..length
li[0]
dyn[0]
dyn()
int.fromEnvironment('a')
const int.fromEnvironment('a')
const int.fromEnvironment(dyn)
bool.hasEnvironment('a')
const bool.hasEnvironment('a')
String.fromCharCode(1)
Symbol('a')
const Symbol('a')
const Symbol(dyn)
Object()
const Object()
Duration(seconds: 1)
DateTime.now()
p
p + 1
p.isEven
p.bitLength
'$p'
[p]
const [p]
const C(p)
C(p)
M(p)
identical(p, 1)
p == 1
p as num
p!
p ?? 1
(p, 1)'''.split("\n")
W="true ? null : (%s)"
PLACE={
 'plain': lambda n,f:"const Object? k%d = (%s);"%(n,f),
 'plainlist': lambda n,f:"Object k%d() => const [(%s)];"%(n,f),
 'plainarg': lambda n,f:"Object k%d() => const M((%s));"%(n,f),
 'plaindefault': lambda n,f:"void k%d(int p, [Object? x = (%s)]) {}"%(n,f),
 'plainpat': lambda n,f:"bool k%d(Object? o) { if (o case const (%s)) return true; return false; }"%(n,f),
 'plainrel': lambda n,f:"bool k%d(Object? o) { if (o case == (%s)) return true; return false; }"%(n,f),
 'variable':  lambda n,f:"const Object? k%d = %s;"%(n,W%f),
 'local':     lambda n,f:"void l%d() { const Object? k = %s; }"%(n,W%f),
 'default':   lambda n,f:"void d%d(int p, [Object? x = %s]) {}"%(n,W%f),
 'initializer':lambda n,f:"class I%d { const I%d(int p) : x = %s; final Object? x; }"%(n,n,W%f),
 'initializer0':lambda n,f:"class I%d { const I%d(int p) : x = (%s); final Object? x; }"%(n,n,f),
 'field':     lambda n,f:"class F%d { const F%d(int p); final Object? x = %s; }"%(n,n,W%f),
 'field0':    lambda n,f:"class F%d { const F%d(int p); final Object? x = (%s); }"%(n,n,f),
 'assert0':   lambda n,f:"class S%d { const S%d(int p) : assert((%s) == 1); }"%(n,n,f),
 'super0':    lambda n,f:"class U%d extends M { const U%d(int p) : super((%s)); }"%(n,n,f),
 'creation':  lambda n,f:"Object c%d() => const M(%s);"%(n,W%f),
 'list':      lambda n,f:"Object c%d() => const [if (false) (%s)];"%(n,f),
 'annotation':lambda n,f:"@M(%s) void a%d() {}"%(W%f,n),
 'enum':      lambda n,f:"enum N%d { a(%s); const N%d(Object? o); }"%(n,W%f,n),
 'relational':lambda n,f:"bool r%d(Object? o) { if (o case == (%s)) return true; return false; }"%(n,W%f),
 'mapkey':    lambda n,f:"bool r%d(Object? o) { if (o case {(%s): 1}) return true; return false; }"%(n,W%f),
 'constpat':  lambda n,f:"bool r%d(Object? o) { if (o case const (%s)) return true; return false; }"%(n,W%f),
}
only=sys.argv[2:] or list(PLACE)
def run(tool,place,forms,lines0):
    "first refusal reason per line, iterated until the file compiles"
    alive=list(range(len(forms))); why={}
    f=O+"/%s_%s.dart"%(place,tool)
    for turn in range(8):
        keep=[lines0[n] if n in alive else "//" for n in range(len(forms))]
        open(f,"w").write(PRE+"\n".join(keep)+"\nvoid main() {}\n")
        out=O+"/%s_%s.out"%(place,tool)
        c={"3.6.2":[DART%"3.6.2","compile","kernel","-o",out,f],"3.14.5":[DART%"3.14.5","compile","kernel","-o",out,f],
           "exe":[B+"/dartforge","aot",f,out,"--sdk",sdk+"/lib"],"js":[B+"/dartforge","compile-js",f,"-o",out+".d","--sdk",sdk+"/lib"]}[tool]
        r=subprocess.run(c,env=env,capture_output=True,text=True,timeout=1200); t=r.stdout+r.stderr
        if os.path.exists(out): os.remove(out)
        if r.returncode==0: return why,"ok"
        got=re.findall(re.escape(os.path.basename(f))+r":(\d+):\d+:\s*\n?\s*Error:\s*(.*)",t)
        new=0
        for l,m in got:
            n=int(l)-1-PRE.count("\n")
            if 0<=n<len(forms) and n not in why: why[n]=m.strip(); new+=1
        alive=[n for n in alive if n not in why]
        if not new: return why,"STOP "+t[-600:]
    return why,"turns"
if os.environ.get('FORMS'): FORMS=open(os.environ['FORMS']).read().rstrip('\n').split('\n')
T={}
jobs=[(p,t) for p in only for t in os.environ.get('TOOLS','3.6.2 3.14.5 exe js').split()]
def job(j):
    p,t=j; return j,run(t,p,FORMS,[PLACE[p](n,f) for n,f in enumerate(FORMS)])
with cf.ThreadPoolExecutor(3) as ex:
    for (p,t),(why,end) in ex.map(job,jobs):
        T.setdefault(p,{})[t]={"why":{str(k):v for k,v in why.items()},"end":end}
        print(p,t,len(why),end[:300].replace("\n"," | "),flush=True)
old=json.load(open(O+"/table.json")) if os.path.exists(O+"/table.json") else {}
old.update(T); json.dump({**old,"_forms":FORMS},open(O+"/table.json","w"),indent=0)
