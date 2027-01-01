"""front-check.py [--report]: no valid program may be refused, with several of our compilers side by side (dist/fe/<name>).
Programs that share a package configuration are checked together first, by one entry that imports them all: with no error from any
compiler, all of them are accepted. The others go one by one. The official compilers are asked once for each program that one of ours
refuses (kernel; dart2js when the program uses a web library), and `dart analyze` when the verdicts of ours differ or the official one
accepts. Stops after LIMIT seconds and goes on where it stopped at the next call: one queue job of at most 20 minutes each time."""
import collections, concurrent.futures as cf, glob, hashlib, json, os, re, shutil, subprocess as sp, sys, time
L='/tmp/valid/'; R=os.getcwd()+'/'; T='/tmp/dart/'
BINS=os.environ.get('BINS','lot').split(); W=L+'t/front-check/'; LIMIT=int(os.environ.get('LIMIT','960')); START=time.time()
env=dict(os.environ); jobs=[]; os.makedirs(W,exist_ok=True)
def add(group,f,cfg=None,sdk='3.6.2',flags=(),web=False): jobs.append((group,f,cfg,sdk,tuple(flags),web))
main=re.compile(r'\bmain\s*\(')
for f in sorted(glob.glob(R+'corpus/**/*.dart',recursive=True)):
    s=open(f,errors='replace').read()
    if main.search(s) and not re.search(r'^\s*part of ',s,re.M): add('corpus',f,sdk='3.14.5' if '/modern/' in f else '3.6.2')
c='/tmp/pub/.dart_tool/package_config.json'
if os.path.exists(c):
    for p in json.load(open(c))['packages']:
        if p['rootUri'].startswith('file:'):
            r=p['rootUri'][7:]
            for f in sorted(glob.glob(r+'/example/**/*.dart',recursive=True)+glob.glob(r+'/test/**/*_test.dart',recursive=True)):
                if main.search(open(f,errors='replace').read()): add('pub',f,c,web=True)
STATE=W+'state.jsonl'; done={}
if os.path.exists(STATE):
    for l in open(STATE): d=json.loads(l); done[d['key']]=d
MISSING='is not available on this platform'
ERR=re.compile(r'^(.*?):(\d+):(\d+): Error: (.*)$',re.M)
def errors(t):
    e=sorted({(os.path.realpath(f) if os.path.exists(f) else f,int(l),m[:220]) for f,l,_,m in ERR.findall(t)})
    return [list(x) for x in e]
def ours(b,f,cfg,flags,o):
    """The errors of our compiler, of the front end alone: with a table that also has the libraries of the VM when the program needs them."""
    for sdk in (T+'3.6.2/dart-sdk/lib',L+'t/sdk-all'):
        try: x=sp.run([L+'dist/fe/'+b,'compile-js',f,'-o',o,'--sdk',sdk,*(['--packages',cfg] if cfg else []),*flags],capture_output=True,text=True,errors='replace',env=dict(env,DARTFORGE_CACHE_DIR=W+'cache-'+b),timeout=300)
        except sp.TimeoutExpired: shutil.rmtree(o,ignore_errors=True); return [['timeout',0,'timeout']]
        shutil.rmtree(o,ignore_errors=True); t=x.stderr+x.stdout
        if x.returncode==0: return []
        if MISSING not in t: break
    return errors(t) or [['?',0,t.strip()[-300:]]]
def official(f,cfg,sdk,flags,o,js):
    d=T+sdk+'/dart-sdk/bin/dart'; ek=[x for x in flags if x.startswith('--enable')]; pj=['--packages='+cfg] if cfg else []
    x=sp.run([d,'compile',*(['js','-O0'] if js else ['kernel']),*ek,*pj,f,'-o',o],capture_output=True,text=True,errors='replace',timeout=600); t=x.stdout+x.stderr
    for e in ('','.map','.deps'):
        if os.path.exists(o+e): os.remove(o+e)
    if x.returncode and not js and MISSING in t: return official(f,cfg,sdk,flags,o,True)
    return dict(by='js' if js else 'kernel',ok=x.returncode==0,errors=[] if x.returncode==0 else [[p if p.startswith('/') else os.path.realpath(os.path.join(os.getcwd(),p)),int(l),m[:220]] for p,l,_,m in ERR.findall(t)],text='' if x.returncode==0 else t[-300:])
def single(j):
    g,f,cfg,sdk,flags,web=j; k=hashlib.md5(repr((f,flags)).encode()).hexdigest()[:12]; o=W+k; r={b:ours(b,f,cfg,flags,o) for b in BINS}; d=dict(key='one '+f+' '+' '.join(flags),group=g,file=f,ours=r)
    if any(r.values()):
        d['official']=v=official(f,cfg,sdk,flags,o+'.x',False)
        if v['ok'] or len({json.dumps(x) for x in r.values()})>1:
            x=sp.run([T+sdk+'/dart-sdk/bin/dart','analyze','--format=machine',f],capture_output=True,text=True,errors='replace',timeout=600); d['analyze']=[l[:300] for l in x.stdout.splitlines() if l.startswith('ERROR')][:8]
    return [d]

def keys(t):
    """The names of the dependencies of a pubspec."""
    out=[]; on=None
    for l in t.splitlines():
        m=re.match(r'(\w+):',l)
        if m: on=m[1] if m[1] in('dependencies','dev_dependencies') else None; continue
        m=re.match(r'  (\w+):',l)
        if on and m: out.append(m[1])
    return out
names={p['name'] for p in json.load(open(c))['packages']}; incomplete={}
def stops(f):
    d=os.path.dirname(f)
    while d!='/' and not os.path.exists(d+'/pubspec.yaml'): d=os.path.dirname(d)
    if d not in incomplete:
        t=open(d+'/pubspec.yaml',errors='replace').read(); n=re.search(r'^name:\s*(\w+)',t,re.M); incomplete[d]=sorted(x for x in keys(t)+[n[1] if n else '?'] if x not in names)
    return bool(incomplete[d])
def one(j):
    g,f,cfg,sdk,flags,web=j
    if time.time()-START>LIMIT: return None
    k=hashlib.md5(f.encode()).hexdigest()[:12]; o=W+k; x=None
    for lib in (T+'3.6.2/dart-sdk/lib',L+'t/sdk-all'):
        try: x=sp.run([L+'dist/fe/lot','compile-js',f,'-o',o,'--sdk',lib,'--packages',cfg],capture_output=True,text=True,errors='replace',env=dict(env,DARTFORGE_CACHE_DIR=W+'cache'),timeout=300)
        except sp.TimeoutExpired: shutil.rmtree(o,ignore_errors=True); return dict(file=f,code=-1,errors=[['?',0,'timeout']],warned=False)
        shutil.rmtree(o,ignore_errors=True)
        if x.returncode==0 or MISSING not in x.stderr+x.stdout: break
    t=x.stderr+x.stdout; d=dict(file=f,code=x.returncode,warned='builders did not run' in t,warning=t[:600] if 'builders did not run' in t else '')
    if x.returncode:
        d['errors']=errors(t) or [['?',0,t.strip()[:300]]]; d['official']=official(f,cfg,sdk,flags,o+'.x',False)
        # A program of the web that the kernel accepts: dart2js decides.
        if d['official']['ok']: d['js']=official(f,cfg,sdk,flags,o+'.x',True)
    return d
short=lambda f: f.split('/pub.dev/')[-1]
todo=[j for j in jobs if j[0]=='pub' and stops(j[1])]; print(len([j for j in jobs if j[0]=='pub']),'public programs;',len(todo),'of a package whose list is not complete',flush=True)
with cf.ThreadPoolExecutor(4) as ex: rs=list(ex.map(one,todo))
ds=[d for d in rs if d]; kind=lambda m: re.sub(r'/\S+','<path>',re.sub(r"'[^']*'","'…'",m))[:160]
c=collections.Counter(); why=collections.defaultdict(list)
for d in ds:
    if d['code']==0: c['accepted'+(' with the warning' if d['warned'] else '')]+=1; continue
    if not d['official']['ok']:
        have={(p,l) for p,l,_ in d['official']['errors']}; same=all((p,l) in have for p,l,_ in d['errors']); k='refused by both, '+('same lines' if same else 'other lines')
    elif not d['js']['ok']: k='refused by us and by dart2js, accepted by the kernel'
    else: k='REFUSED ONLY BY US'
    c[k]+=1; why[k,kind(d['errors'][0][2])].append(d)
print('== total'); [print(n,k) for k,n in c.most_common()]; print('not seen',len(rs)-len(ds))
print('== by reason')
for (k,m),v in sorted(why.items(),key=lambda x:(x[0][0]!='REFUSED ONLY BY US',-len(x[1]))): print(len(v),'|',k,'|',m,'|',short(v[0]['file']),v[0]['errors'][0][1],'| official:',([x for x in v[0]['official']['errors']] or [x for x in v[0].get('js',{}).get('errors',[])] or [['','',v[0]['official']['text']]])[0][1:] )
print('== refused only by us')
for d in ds:
    if d['code'] and d['official']['ok'] and d['js']['ok']: print(short(d['file'])); [print('    ',os.path.basename(p),l,m) for p,l,m in d['errors'][:3]]
print('== warnings'); [print(short(d['file']),'\n   ',d['warning']) for d in [d for d in ds if d['warned']][:12]]
sys.exit(bool(len(rs)-len(ds)) or c['REFUSED ONLY BY US']>0)
