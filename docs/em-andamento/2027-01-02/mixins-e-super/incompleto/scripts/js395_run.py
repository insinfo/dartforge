import subprocess,sys,os,glob,re
from concurrent.futures import ThreadPoolExecutor
H='/Volumes/ssd_dock/MyRustProjects/dartforge/target/tmp-hunt/'; R='/Volumes/ssd_dock/MyRustProjects/dartforge/'
B=R+'target/tmp-main/bin/c40508564/'; D='/Volumes/ssd_dock/tools/dart/3.6.2/dart-sdk'
O=H+'tmp/ddcp/'
def sh(c,env=None):
    try: p=subprocess.run(c,capture_output=True,text=True,stdin=subprocess.DEVNULL,timeout=60,env={**os.environ,**(env or {})})
    except subprocess.TimeoutExpired: return 'TIMEOUT',''
    return p.returncode,p.stdout+('' if p.returncode==0 else '\nERR '+p.stderr[-300:])
def one(f):
    n=os.path.basename(f)[:-5]; out=[sh([D+'/bin/dart',f])]
    for k,sdk in (('a',R+'runtime/ddc/dart_sdk.js'),('b',O+'dart_sdk.js')):
        j=O+n+'.'+k+'.js'
        r=sh([B+'dartforge-jsprod',f,'-o',j,'-O1','--no-minify','--sdk-ddc','--sdk',D+'/lib'],{'DARTFORGE_DART_SDK_JS':sdk,'DARTFORGE_JSPROD_TYPED_BIND':'0'})
        out.append(sh(['node',j]) if r[0]==0 else ('C',r[1]))
        if os.path.exists(j): os.remove(j)
    v,a,b=out
    return n,v[0]==a[0] and v[1]==a[1], v[0]==b[0] and v[1]==b[1],a,b,v
fs=sys.argv[1:]
with ThreadPoolExecutor(3) as ex:
    for n,x,y,a,b,v in ex.map(one,fs):
        print(n,'as-is',x,'patched',y)
        if not y: 
            A=v[1].splitlines(); C=b[1].splitlines()
            i=next((i for i,(p,q) in enumerate(zip(A,C)) if p!=q),min(len(A),len(C)))
            print('    vm:',A[i:i+1],'patched:',[l[:160] for l in C[i:i+2]],b[0])
