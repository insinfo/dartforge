import subprocess,sys,re,statistics,os
def ins(f):
    r=[]
    for _ in range(3):
        p=subprocess.run(["/usr/bin/time","-l","node","-e","globalThis.self=globalThis; require('%s')"%os.path.abspath(f)],capture_output=True,text=True); r.append(int(re.search(r"(\d+)\s+instructions retired",p.stderr)[1]))
    return statistics.median(r)/1e6, p.stdout.strip()
for f in sys.argv[1:]: print(f,*ins(f))
