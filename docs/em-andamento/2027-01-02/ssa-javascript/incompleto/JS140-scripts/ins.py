# Instructions of the machine for each await, node, -O3 and -O2: main against dart2js. Does not depend on the load of the machine.
import subprocess,sys,re,os,statistics
H=os.path.dirname(os.path.abspath(__file__)); BIN=sys.argv[1]; L=sys.argv[2]; KINDS=sys.argv[3].split(",") if len(sys.argv)>3 else "value,ready,fresh,own,two,then,mine".split(",")
N=300000
def d2(v,k,n,o): subprocess.run(["@TOOLS@/tools/dart/%s/dart-sdk/bin/dart"%v,"compile","js","-O"+L,"-Dkind="+k,"-Dn=%d"%n,"-o",o,H+"/aw.dart"],check=True,capture_output=True)
def us(k,n,o): subprocess.run([BIN+"/dartforge-jsprod",H+"/aw.dart","-O"+L,"-Dkind="+k,"-Dn=%d"%n,"-o",o],check=True,capture_output=True)
def ins(f):
    r=[]
    for _ in range(5):
        p=subprocess.run(["/usr/bin/time","-l","node","-e","globalThis.self=globalThis; require('%s')"%f],capture_output=True,text=True); r.append(int(re.search(r"(\d+)\s+instructions retired",p.stderr)[1])); out=p.stdout.strip()
    return statistics.median(r),out
for k in KINDS:
    row=[]
    for name,mk in (("ours",us),("d362",lambda *a:d2("3.6.2",*a)),("d3145",lambda *a:d2("3.14.5",*a))):
        v=[]
        for n in (1000,N):
            f="%s/%s_%s_%s_%d.js"%(H,name,k,L,n); mk(k,n,f); v.append(ins(f))
        row.append((round((v[1][0]-v[0][0])/(N-1000)),v[1][1]))
    assert len({x[1] for x in row})==1,row
    print("O"+L,k,[x[0] for x in row],"%.2f %.2f"%(row[0][0]/row[1][0],row[0][0]/row[2][0]),flush=True)
