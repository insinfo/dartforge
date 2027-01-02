import subprocess,concurrent.futures as cf,os
many=lambda n,f,b: b.join(f(i) for i in range(n))
ch=lambda o,op: many(1000,lambda i:o,op)
cond=many(1000,lambda i:f"n == {i+1} ? {i}"," : ")
var=many(300,lambda i:f"const c{i} = c{i+1} + 1;\n","")
fld=many(300,lambda i:f"static const c{i} = c{i+1} + 1;\n","")
red=many(100,lambda i:f"const C.c{i+1}(int v) : this.c{i}(v + 1);\n","")
cr="class C {\nconst C.c0(this.v) : assert(v <= 100);\n"+red+"final int v;\n}\n"
P=[("const n = 0; const c = "+ch("n"," + ")+" + ","0","1 ~/ 0"),("const n = true; const c = "+ch("n"," && ")+" && ","n","1 ~/ 0 == 0"),("const n = false; const c = "+ch("n"," || ")+" || ","n","1 ~/ 0 == 0"),("const int? n = null; const c = "+ch("n"," ?? ")+" ?? ","0","1 ~/ 0"),("const n = 'a'; const c = "+ch("n"," + ")+" + ","n","(0 as String)"),(f"const n = 0; const c = {cond} : ","n","1 ~/ 0"),(var+"const c300 = ","0","1 ~/ 0"),(cr+"const c = C.c100(","0)","1)")]
os.makedirs("t",exist_ok=True); J=[]
for i,(s,g,b) in enumerate(P):
    for v,e in(("accepted",g),("refused",b)): J.append((f"t/p{i}_{v}.dart",v,s+e+";\nvoid main() {}\n"))
for v,e in(("accepted","0"),("refused","1 ~/ 0")): J.append((f"t/f_{v}.dart",v,"class S {\n"+fld+f"static const c300 = {e};\n}}\nvoid main() {{}}\n"))
def one(x):
    (f,v,s),ver,k=x; open(f,"w").write(s); out=f"{f}.{ver}.{k}"
    r=subprocess.run([f"/path/to/tools/dart/{ver}/dart-sdk/bin/dart","compile",k]+(["-O0"] if k=="js" else [])+["-o",out,f],capture_output=True,text=True)
    o=r.stdout+r.stderr
    return f,ver,k,v,r.returncode,"ok" if (r.returncode==0)==(v=="accepted") and "Stack Overflow" not in o and "crash" not in o.lower() else "DIFF "+o[:150]+"..."+o[-200:]
with cf.ThreadPoolExecutor(2) as ex: R=list(ex.map(one,[(j,a,k) for j in J for a in("3.6.2","3.14.5") for k in("js","kernel")]))
print(len(R),sum(r[-1]=="ok" for r in R)); [print(r) for r in R if r[-1]!="ok"]
