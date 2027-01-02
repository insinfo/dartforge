import re,subprocess,os,tempfile,concurrent.futures as cf
D="/path/to/tools/dart/%s/dart-sdk/bin/dart"
B=[b.split("\n",1) for b in open("blocks.txt").read()[4:].split("\n=== ")]
def one(j):
    i,(v,s),t=j; f="c/b%d_%s.dart"%(i,t.replace(" ","").replace(".","")); open(f,"w").write(s)
    ver,k=t.split(); out=f+".out"
    r=subprocess.run([D%ver,"compile"]+(["js","-O0"] if k=="js" else ["kernel"])+["-o",out,f],capture_output=True,text=True,timeout=900); x=r.stdout+r.stderr
    L=sorted({int(l) for l in re.findall(re.escape(os.path.basename(f))+r":(\d+):\d+:\s*\n?\s*Error",x)})
    want=[int(z) for z in v.split()[1:]]
    return i,t,v.split()[0],("ok" if (r.returncode==0)==(v=="accepted") and (v=="accepted" or set(want)<=set(L)) else "DIFF got %s missing %s %s"%(r.returncode,[w for w in want if w not in L],x[:400]))
os.makedirs("c",exist_ok=True)
with cf.ThreadPoolExecutor(3) as ex: R=list(ex.map(one,[(i,b,t) for i,b in enumerate(B) for t in ("3.6.2 js","3.14.5 js","3.6.2 kernel","3.14.5 kernel")]))
print(len(R),sum(r[3]=="ok" for r in R))
for r in R:
    if r[3]!="ok": print(r, B[r[0]][1][:200] if r[0]>31 else "")
