# interleaved, 9 runs, median and quartiles of instructions per await
import subprocess,sys,re,statistics,os
n=float(sys.argv[1]); fs=sys.argv[2:]; r={f:[] for f in fs}
for _ in range(9):
    for f in fs:
        p=subprocess.run(["/usr/bin/time","-l","node","-e","globalThis.self=globalThis; require('%s')"%os.path.abspath(f)],capture_output=True,text=True); r[f].append(int(re.search(r"(\d+)\s+instructions retired",p.stderr)[1])/n)
for f in fs: q=statistics.quantiles(r[f]); print(f,*[round(x) for x in q])
