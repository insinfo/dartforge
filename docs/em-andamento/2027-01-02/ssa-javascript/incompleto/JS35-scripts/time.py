# time.py ROUNDS NAME=file.js...: the best time of each case, the variants in turns; median and range of the rounds.
import subprocess,sys,statistics as st
r=int(sys.argv[1]); v=[a.split("=") for a in sys.argv[2:]]; t={}
for i in range(r):
    for n,f in (v if i%2==0 else v[::-1]):
        o=subprocess.run(["node","-e",f"globalThis.self=globalThis; require('{f}')"],capture_output=True,text=True,encoding="utf-8",timeout=300).stdout
        for l in o.splitlines():
            p=l.split()
            if len(p)==3: t.setdefault(" ".join(p[:2]),{}).setdefault(n,[]).append(float(p[2]))
print("case".ljust(14)+"".join(n.rjust(30) for n,_ in v))
for c,d in t.items(): print(c.ljust(14)+"".join(f"{st.median(d[n]):9.1f} [{min(d[n]):.1f}-{max(d[n]):.1f}]".rjust(30) for n,_ in v if n in d))
