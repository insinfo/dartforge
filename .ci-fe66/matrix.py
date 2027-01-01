"""matrix.py DIR OUT COMPILER=BINARY...: one file per form of address in a directive of the package p3; what each tool says of it.
A tool is `dart` (analyze of an official SDK) or a dartforge binary. Prints the files where the verdicts differ."""
import sys,os,subprocess as sp,json,collections
d=os.path.realpath(sys.argv[1])+'/p3' if os.path.isdir(sys.argv[1]) else sys.exit('no dir'); tools=[x.split('=',1) for x in sys.argv[2:]]
def w(f,t):
    f=d+'/'+f; os.makedirs(os.path.dirname(f),exist_ok=True); open(f,'w').write(t)
w('pubspec.yaml','name: p3\nenvironment:\n  sdk: ^3.6.0\n'); w('.dart_tool/package_config.json','{"configVersion":2,"packages":[{"name":"p3","rootUri":"../","packageUri":"lib/","languageVersion":"3.6"}]}')
w('out.dart','int o = 1;\n'); w('lib/c.dart','int c = 1;\n'); w('lib/src/s.dart','int c = 1;\n'); w('lib/Big.dart','int c = 1;\n'); w('lib/a b/e.dart','int c = 1;\n')
A={'lib/src':['../c.dart','../../c.dart','../../../c.dart','../../out.dart','../../lib/c.dart','/c.dart','/../c.dart','./s.dart','.//s.dart','../src/../c.dart','..%2Fc.dart','%2e%2e/c.dart','%73.dart','../%63.dart','../a%20b/e.dart','../a b/e.dart','../big.dart','../Big.dart','../c.dart?q','../c.dart#f','../none.dart'],
 'lib':['c.dart','../c.dart','../lib/c.dart','../out.dart','src%2Fs.dart','src/../../c.dart'],
 'test':['../lib/c.dart','../out.dart','../lib/src/../c.dart','../lib/%63.dart','../lib/a%20b/e.dart','../lib/none.dart','../../p3/lib/c.dart','../lib%2Fc.dart','../lib/big.dart']}
A['bin']=A['tool']=A['test'][:3]; A['test/sub']=['../../lib/c.dart','../../out.dart','../lib/c.dart']
PK=['package:p3/c.dart','package:p3/../c.dart','package:p3/src/../c.dart','package:p3/../../c.dart','package:p3/../lib/c.dart','package:p3/../out.dart','package:p3/src%2Fs.dart','package:p3/src/%2e%2e/c.dart','package:p3/src/..%2Fc.dart','package:p3/%63.dart','package:P3/c.dart','Package:p3/c.dart','PACKAGE:p3/c.dart','package:%703/c.dart','package:p3/Big.dart','package:p3/big.dart','package:p3//c.dart','package:p3/./c.dart','package:p3','package:p3/','package:/c.dart','package:p3/a%20b/e.dart','package:p3/a b/e.dart','package:p3/c.dart?q','package:p3/c.dart#f','package:nope/c.dart']
what={}; n=0
for folder in A:
    for u in A[folder]+(PK if folder in('lib/src','test') else []):
        for kind in ('import','export'):
            n+=1; f=f'{folder}/m{n:03}.dart'; what[f]=(kind,u); w(f,f"{kind} '{u}';\n"+('var x = c;\n' if kind=='import' else ''))
# The part of a library, each in a folder of its own, with the address of both directives.
for i,(lib,part,a,b) in enumerate([('lib/src/LIB','lib/PART','../PART','src/LIB'),('lib/src/LIB','lib/PART','../../PART','src/LIB'),('lib/LIB','lib/PART','../PART','../LIB'),('lib/LIB','lib/src/PART','src/PART','../../LIB'),('lib/LIB','lib/src/PART','src%2FPART','../LIB'),
  ('lib/LIB','lib/a b/PART','a%20b/PART','../LIB'),('lib/LIB','lib/PART','package:p3/PART','package:p3/LIB'),('lib/LIB','lib/PART','package:p3/src/../PART','LIB'),('lib/LIB','lib/PART','PART','package:p3/src/../LIB'),('lib/LIB','PART','../PART','lib/LIB'),
  ('test/LIB','lib/PART','../lib/PART','../test/LIB'),('test/LIB','lib/PART','package:p3/PART','../test/LIB'),('bin/LIB','bin/PART','PART','LIB'),('bin/LIB','tool/PART','../tool/PART','../bin/LIB'),('lib/LIB','lib/PART','PART','../lib/LIB'),('test/LIB','test/PART','PART','../test/LIB'),('lib/LIB','lib/PART','nonePART','LIB')]):
    L,P=f'l{i:02}.dart',f'q{i:02}.dart'; s=lambda t:t.replace('LIB',L).replace('PART',P)
    w(s(lib),f"part '{s(a)}';\nvar x = p;\n"); w(s(part),f"part of '{s(b)}';\nint p = 1;\n"); what[s(lib)]=('part',s(a)); what[s(part)]=('part of',s(b))
R={}
for name,exe in tools:
    x=sp.run([exe,'analyze','--format=machine',d],capture_output=True,text=True,errors='replace',timeout=600); r=collections.defaultdict(list)
    for l in (x.stdout+x.stderr).splitlines():
        q=l.split('|')
        if len(q)>7 and q[0]=='ERROR': r[os.path.relpath(q[3],d)].append([q[2],int(q[4]),q[7].replace(d,'<p3>')])
    R[name]={f:sorted(v) for f,v in r.items()}
first=tools[0][0]; print(len(what),'addresses;',{t:sum(f in R[t] for f in what) for t,_ in tools},'with errors')
for t,_ in tools[1:]:
    bad=[f for f in what if R[t].get(f,[])!=R[first].get(f,[])]; print('==',t,'against',first,len(bad),'different')
    for f in bad: print(f,*what[f],'\n    ',first+':',R[first].get(f,'accepts'),'\n    ',t+':',R[t].get(f,'accepts'))
# The same in a compilation. The official compiler reads one program that imports every file, and the errors are counted by file; ours
# stops at the first address without a file, so each file is a program.
import re,concurrent.futures as cf
own=[f for f in what if what[f][0]!='part of' and '%2F' not in what[f][1]] # the official compiler crashes with %2F
name=lambda f: 'package:p3/'+f[4:] if f.startswith('lib/') else f
def official(exe):
    w('all.dart',''.join(f"import '{name(f)}' as i{i};\n" for i,f in enumerate(own))+'void main() {}\n')
    x=sp.run([exe,'compile','kernel',d+'/all.dart','-o',d+'/o.dill'],capture_output=True,text=True,errors='replace',timeout=900,cwd=d); r=collections.defaultdict(set)
    for f,l,m in re.findall(r'^(?:file://)?(\S.*?):(\d+):\d+: Error: (.*)$',x.stdout+x.stderr,re.M): r[os.path.relpath(os.path.join(d,f),d)].add((int(l),m.replace(d,'<p3>')))
    return {f:sorted(v) for f,v in r.items()}
def ours(exe):
    def one(f):
        e=f'e{own.index(f)}.dart'; w(e,f"import '{name(f)}' as i;\nvoid main() {{}}\n"); o=f'{d}/{e}.out'
        x=sp.run([exe,'compile-js',d+'/'+e,'-o',o,'--packages',d+'/.dart_tool/package_config.json','--sdk',os.path.dirname(os.path.dirname(tools[0][1]))+'/lib'],capture_output=True,text=True,errors='replace',timeout=120)
        return f,[] if x.returncode==0 else [l.replace(d,'<p3>') for l in (x.stdout+x.stderr).splitlines() if 'rror' in l][:3] or ['?']
    with cf.ThreadPoolExecutor(4) as ex: return {f:v for f,v in ex.map(one,own) if v}
C={t:(official if '/dart-sdk/bin/' in e else ours)(e) for t,e in tools}; print('\ncompilation;',{t:sum(f in C[t] for f in own) for t in C},'with errors')
for t,_ in tools[1:]:
    bad=[f for f in own if (f in C[t])!=(f in C[first])]; print('==',t,'against',first,len(bad),'different verdicts')
    for f in bad: print(f,*what[f],'\n    ',first+':',C[first].get(f,'accepts'),'\n    ',t+':',C[t].get(f,'accepts'))
json.dump([what,R,C],open(d+'/../result.json','w'))
