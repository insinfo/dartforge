# pw.py PREFIX ENGINES VARIANTS ROUNDS [REPEATS]: each program PREFIX-VARIANT.js prints `name value microseconds` and DONE.
# Every round runs all the variants in a drawn order. Prints the median of the ratios of a round over the last variant
# (least-greatest), and then the medians of tmp-hunt/deb/rounds.py, with and without the noisy rounds.
import subprocess,random,statistics as st,sys,re,json,time,os,glob
prefix,engines,variants,rounds=sys.argv[1],sys.argv[2].split(),sys.argv[3].split(),int(sys.argv[4])
H='@ROOT@/target/tmp-js-ssa/out'; F=H+'/await/fin'; N=H+'/nodes'
here=os.path.dirname(os.path.abspath(prefix)); os.chdir(here); prefix=os.path.basename(prefix)
def command(e,f):
    if e=='jsc': return ['/System/Library/Frameworks/JavaScriptCore.framework/Versions/A/Helpers/jsc',F+'/jsc-pre.js',f]
    if e.startswith('sm'): return [f'{N}/sm-{e[2:]}/js','-f',F+'/sm-pre.js','-f',f]
    if e=='chrome': return ['node',H+'/await/j140/chrome.mjs',f]
    node='node' if e=='node' else glob.glob(f'{N}/d-{e}/*/bin/node')[0]
    return [node,'-e',f"globalThis.self=globalThis; if (!globalThis.performance) globalThis.performance=require('perf_hooks').performance; require('./{f}')"]
raw=open(f'raw-{prefix}.jsonl','w'); bad=0
for e in engines:
    R={}; values={}
    for n in range(rounds):
        for v in random.sample(variants,len(variants)):
            t0=time.time(); p=subprocess.run(command(e,f'{prefix}-{v}.js'),capture_output=True,text=True,timeout=300); t1=time.time()
            m=re.findall(r'^(\w+) (\S+) (\d+)$',p.stdout,re.M)
            if not m or 'DONE' not in p.stdout: sys.exit(f'{e} {v} FAILED: '+(p.stdout+p.stderr)[-400:])
            for name,value,t in m: values.setdefault(name,set()).add(value); R.setdefault(name,{}).setdefault(v,[]).append(int(t))
            raw.write(json.dumps({'t0':t0,'t1':t1,'round':f'{e} {n}','v':v,'m':{f'{e} {name}':max(1,int(t))/1000 for name,_,t in m}})+'\n'); raw.flush()
    print(f'## {e}: over {variants[-1]}, median of the pairs (least-greatest); ms of the least')
    for name,r in R.items():
        q=lambda v:(lambda x:'%s %.2f (%.2f-%.2f)'%(v,st.median(x),min(x),max(x)))([a/max(1,b) for a,b in zip(r[v],r[variants[-1]])])
        print('  %-9s %s | %s%s'%(name,'  '.join(q(v) for v in variants[:-1]),' '.join('%.1f'%(min(r[v])/1000) for v in variants),'' if len(values[name])==1 else '  DIFFERENT '+str(values[name]))); bad|=len(values[name])>1
    sys.stdout.flush()
raw.close(); subprocess.run(['/usr/bin/python3','-I','@ROOT@/target/tmp-hunt/deb/rounds.py',f'raw-{prefix}.jsonl']); print('ALL DONE'); sys.exit(bad)
