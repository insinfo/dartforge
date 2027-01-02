# state.py SHA [NAME...]: the live sessions of crates/cli/tests/reload_state.rs on the binary of SHA, with both memories.
import sys,re,subprocess,os,concurrent.futures as cf
R='/Volumes/ssd_dock/MyRustProjects/dartforge/target/'; sha=sys.argv[1]; only=set(sys.argv[2:])
src=os.environ.get('STATE_SRC',f'{R}tmp-main/src-{sha}')+'/crates/cli/tests/'
s=open(src+'reload_state.rs').read()
S=r'"((?:[^"\\]|\\.|\\\n)*)"'
def text(t):
    t=re.sub(r'\\\n\s*','',t)
    return re.sub(r'\\(u\{([0-9a-f]+)\}|.)',lambda m: chr(int(m[2],16)) if m[2] else {'n':'\n','t':'\t'}.get(m[1],m[1]),t)
jobs=[]; names=set()
for m in re.finditer(r'check_live_versions(_with)?\(\s*(?:"(\w+)",\s*)?"(\w+)",\s*&\[(.*?)\],?\s*\)',s,re.S):
    exp=[text(x) for x in re.findall(S,m[4],re.S)]; names.add(m[3])
    for mem in ([m[2]] if m[1] else ['tracing','arc']):
        if not only or m[3] in only: jobs.append((m[3],mem,exp))
def run(j):
    name,mem,exp=j
    try: out=subprocess.run(['/usr/bin/python3','-I',R+'tmp-perf/reload/oursn.py',sha,f'{src}fixtures/reload_{name}',f'--memory={mem}'],capture_output=True,text=True,env={**os.environ,'OURS_LIMIT':os.environ.get('OURS_LIMIT','280'),'OURS_WIDTH':'4000'}).stdout.split('\n')
    except Exception as e: return j,False,[repr(e)]
    seen=[]
    for l in out:
        if l.startswith(f'v{len(seen)+1} ') and len(seen)<len(exp): seen.append(l)
    return j,seen==exp and out.count('main')<=1,(seen,out)
bad=0
with cf.ThreadPoolExecutor(int(os.environ.get('JOBS','2'))) as ex:
    for (name,mem,exp),ok,more in ex.map(run,jobs):
        print('ok  ' if ok else 'FAIL',name,mem,flush=True)
        if not ok:
            bad+=1; seen,out=more if isinstance(more,tuple) else ([],more)
            for i,e in enumerate(exp):
                g=seen[i] if i<len(seen) else None
                if g!=e: print('  want',e,'\n  got ',g,flush=True); break
            if len(seen)<len(exp): print('  tail',*[l[:300] for l in out[-8:] if l],sep='\n    ',flush=True)
print('STATE',sha,len(jobs),'sessions',bad,'failed'); 
tests=re.findall(r'#\[test\]\s*(?:#\[[^\]]*\]\s*)*fn (\w+)\(\) \{(.*?)\n\}',s,re.S)
print('not run here:',*[n for n,b in tests if 'check_live_versions' not in b])
