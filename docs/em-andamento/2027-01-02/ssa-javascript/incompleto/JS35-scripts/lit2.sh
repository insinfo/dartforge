#!/bin/bash
# lit2.sh ROUNDS, with heavy-solo.sh: the cases of lit.dart with 50 times the repetitions (the clock of the program counts whole milliseconds).
# A main, B the text with js35a, D dart2js 3.14.5, E dart2js 3.6.2, all -O4; node and Chrome; drawn order, ratios in pairs.
cd @ROOT@/target/tmp-js-ssa; . ./env.sh; . out/lit/ci/where; cd out/lit; mkdir -p l2
/usr/bin/python3 -I - "$1" "$F" <<'P'
import subprocess,random,statistics as st,sys,json,re
N=int(sys.argv[1]); F=sys.argv[2]; V={'A':F+'/n4.js','B':F+'/l4.js','D':F+'/d4.js','E':'e4.js'}
for v,f in V.items():
    s=open(f).read(); n=len(re.findall(r'(?<![\w.])6e6',s)); assert n==1,(f,n); s=re.sub(r'(?<![\w.])6e6','3e8',s)
    open(f'l2/{v}.js','w').write(s+('' if 'DONE' in s else '\nconsole.log("DONE");'))
T={}; names=[]
for e in ('node','chrome'):
    for r in range(N):
        for v in random.sample('ABDE',4):
            f=f'l2/{v}.js'; c=['node','../await/j140/chrome.mjs',f] if e=='chrome' else ['node','-e',f"globalThis.self=globalThis; require('./{f}')"]
            p=subprocess.run(c,capture_output=True,text=True,timeout=280)
            L=[l.split() for l in p.stdout.split('\n')]; L=[l for l in L if len(l)==3]
            if len(L)!=21: raise SystemExit(f'FAILED {e} {v}: {p.stdout[-300:]} {p.stderr[-300:]}')
            for a,b,t in L: T.setdefault((e,a+' '+b),{}).setdefault(v,[]).append(float(t))
    for (k,n),d in T.items():
        if k!=e: continue
        m=lambda v:'%9.2f'%st.median(d[v]); q=lambda a,b:'%.3f (%d/%d)'%(st.median(x/y for x,y in zip(d[a],d[b])),sum(x>y for x,y in zip(d[a],d[b])),N)
        print('%-6s %-13s main %s  js35 %s  3.14.5 %s  3.6.2 %s  js35/main %s  js35/3.14.5 %s  js35/3.6.2 %s'%(e,n,m('A'),m('B'),m('D'),m('E'),q('B','A'),q('B','D'),q('B','E')),flush=True)
print('LIT2-DONE')
P
