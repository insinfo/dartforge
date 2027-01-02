"""fp.py TREE 3.6|3.14 CACHE: the fingerprint of dart:core and the hashes of its units, against the list of TREE."""
import sys,json,re,os,struct,glob
W='/Volumes/ssd_dock/MyRustProjects/dartforge/'; L={}; exec(open(W+'target/tmp-tools/b3lib.py').read(),L); h=L['h']
t,v,cache=sys.argv[1:4]; SDK=os.environ['D36' if v=='3.6' else 'D314']+'/lib/'; N=t+'/native_sdk/'
sec=json.load(open(N+'libraries.json'))['dartforge_native']; rep=dict(sec['replaces'])
if v=='3.14':
    for k,x in sec['versions']['3.14'].get('replaces',{}).items():
        if x is None: rep.pop(k,None)
        else: rep[k]=x
base=json.load(open(SDK+'libraries.json'))
def find(target,name):
    s=base[target]; r=None
    for inc in s.get('include',[]): r=find(inc['target'],name) or r
    return s['libraries'].get(name) or r
lib=find(sec['base'],'core')
merged={}
for p in (glob.glob(cache+'/sdk-overlay/**/*.dart',recursive=True)+[q for q in glob.glob(W+'target/tmp-sdk314/dfcache/sdk-overlay/**/*.dart',recursive=True) if not q.endswith('/integers.dart')]): merged.setdefault(p.split('/sdk-overlay/')[1].split('/',1)[1],[]).append(p)
m=json.load(open(t+'/crates/emit_native/src/lower/double_identity/selected_sdk_manifest'+('' if v=='3.6' else '_3_14')+'.json'))
ALL={u['source_blake3'] for u in m['units']}
def src(l):
    r=rep.get(l)
    if r is None: return open(SDK+l,'rb').read()
    if isinstance(r,str): return open(N+r,'rb').read()
    c=merged.get(l) or [p for k,x in merged.items() if k.endswith(os.path.basename(l)) for p in x]
    ok=[p for p in c if h(open(p,'rb').read()) in ALL] or c
    texts={open(p,'rb').read() for p in ok}; assert len(texts)==1,(l,c); return texts.pop()
def parts(l): return [os.path.normpath(os.path.join(os.path.dirname(l),x)) for x in re.findall(r"""(?m)^part\s+["']([^"']+)["']\s*;""",src(l).decode())]
U=[]
def dfs(l,r,par):
    U.append((l,r,par)); k=len(U)-1
    for q in parts(l): dfs(q,r if r==3 else 2,k)
def flat(l,r):
    U.append((l,r,None)); return len(U)-1
pt=lib['patches']; pt=[pt] if isinstance(pt,str) else pt
def order(n):
    U.clear()
    if n==0:
        dfs(lib['uri'],1,None); [dfs(u,3,None) for u in pt]
    elif n==1:
        dfs(lib['uri'],1,None); ks=[(u,flat(u,3)) for u in pt]
        for u,k in ks: [U.append((q,3,k)) for q in parts(u)]
    else:
        k=flat(lib['uri'],1); ks=[(u,flat(u,3)) for u in pt]; [U.append((q,2,k)) for q in parts(lib['uri'])]
        for u,kk in ks: [U.append((q,3,kk)) for q in parts(u)]
    return list(U)
def fp(us):
    b=b''
    def f(x):
        nonlocal b; b+=struct.pack('<Q',len(x))+x
    f(b'dartforge.checked-double.core.v1'); f(b'dart:core'); b+=struct.pack('<Q',len(us))
    for p,r,a in us: b+=bytes([r])+struct.pack('<Q',a if a is not None else 2**64-1); f(src(p))
    return h(b)
have={(u['role'],u['source_blake3']) for u in m['units'] if u['library']=='dart:core'}; us=order(0); mine={(r,h(src(p))):p for p,r,_ in us}
print(t,v,len(us),'not in the list:',[(x,p) for x,p in mine.items() if x not in have],'; in the list only:',have-set(mine))
for n in range(3): x=fp(order(n)); print(n,x,x==m['core_fingerprint'])
for p in merged.get('_internal/vm/lib/isolate_patch.dart',[]): print('isolate',h(open(p,'rb').read()))
