# lines.py FILE: the lines that each compiler refuses, until the rest compiles
import sys,re,subprocess,os
exec(open(os.path.dirname(os.path.abspath(__file__))+"/forms.py").read().split("PRE='''")[0].replace("O=os.path.abspath(sys.argv[1]); os.makedirs(O,exist_ok=True)",""))
f=os.path.abspath(sys.argv[1]); src=open(f).read().split("\n"); R={}
for t in os.environ.get("TOOLS","3.6.2 3.14.5 exe").split():
    why={}; g=f[:-5]+"_"+t.replace(".","")+".dart"
    for k in range(8):
        open(g,"w").write("\n".join("" if i in why else l for i,l in enumerate(src)))
        out=g+".out"
        c=[DART%t,"compile","kernel","-o",out,g] if t[0]=="3" else [B+"/dartforge","aot",g,out,"--sdk",sdk+"/lib"]
        r=subprocess.run(c,env=env,capture_output=True,text=True,timeout=900); x=r.stdout+r.stderr
        if r.returncode==0: break
        new=[(int(l)-1,m) for l,m in re.findall(re.escape(os.path.basename(g))+r":(\d+):\d+:\s*\n?\s*Error:\s*(.*)",x) if int(l)-1 not in why]
        if not new: print(t,"STOP",x[-500:]); break
        for l,m in new: why.setdefault(l,m)
    for z in (g,g+".out",g+".out.contracts.json"):
        if os.path.exists(z): os.remove(z)
    R[t]=why
for i,l in enumerate(src):
    if any(i in w for w in R.values()) or " ? null" in l:
        print("%3d %s %-75s %s"%(i+1,"".join("R" if i in w else "-" for w in R.values()),l.strip()[:75],next((w[i][:60] for w in R.values() if i in w),"")))
