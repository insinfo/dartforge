# The programs of the FE28/JS28 matrix in the development compiler and in `analyze`: the errors, one line each.
import subprocess as sp,json,os,re,concurrent.futures as cf
exe='/tmp/target-new/release/dartforge'; d='/tmp/fe28'; os.makedirs(d,exist_ok=True)
P=json.load(open('.ci-lot3/fe28.json'))
for n,s in P.items(): open(d+'/'+n,'w').write(s)
def one(n):
    x=sp.run([exe,'compile-js',d+'/'+n,'-o','/tmp/fe28.o/'+n],capture_output=True,text=True,errors='replace',timeout=120)
    return n,x.returncode,re.findall(re.escape(n)+r':(\d+):(\d+): Error: (.*)',x.stderr+x.stdout),x.stderr[-200:]
with cf.ThreadPoolExecutor(4) as ex:
    for n,c,e,t in ex.map(one,[n for n in P if n!='lib.dart']): print('OURS',json.dumps([n,c,e,'' if e or not c else t]))
x=sp.run([exe,'analyze','--format=machine',d],capture_output=True,text=True,errors='replace')
for l in x.stdout.splitlines()+x.stderr.splitlines():
    q=l.split('|')
    if len(q)>7 and q[0]=='ERROR': print('ANALYZE',json.dumps([os.path.basename(q[3]),q[4],q[5],q[2]]))
