"""tri.py BIN [-m modes] [-j N] file.dart...: runs each file in the official tools and in ours; prints the groups of equal output.
modes: comma list; default all. vm vm314 d1 d2 d2_314 ddc | exe opt stress jit dev p1 p2 p3 p4"""
import concurrent.futures as cf, os, subprocess, sys, tempfile, shutil, hashlib, json
H="/Volumes/ssd_dock/MyRustProjects/dartforge/target/tmp-hunt"
D={"362":"/Volumes/ssd_dock/tools/dart/3.6.2/dart-sdk","314":"/Volumes/ssd_dock/tools/dart/3.14.5/dart-sdk"}
NODE="/Volumes/ssd_dock/tools/rea/node-v24.21.0-darwin-arm64/bin/node"
a=sys.argv[1:]; B=H+"/bin/"+a.pop(0); modes=None; J=3; full=False
while a and a[0].startswith("-"):
    o=a.pop(0)
    if o=="-m": modes=a.pop(0).split(",")
    elif o=="-j": J=int(a.pop(0))
    elif o=="-f": full=True
OFF=["vm","vm314","d1","d2","d2_314"]; OUR=["exe","opt","jit","dev","p1","p2","p3","p4"]
modes=modes or OFF+OUR
env=dict(os.environ,DARTFORGE_DART_SDK_JS="/Volumes/ssd_dock/MyRustProjects/dartforge/runtime/ddc/dart_sdk.js",DARTFORGE_LIB=B+"/lib",DARTFORGE_NATIVE_SDK=B+"/native_sdk",DARTFORGE_NATIVE_CACHE=H+"/cache/"+os.path.basename(B),DARTFORGE_CACHE_DIR=H+"/cache/js-"+os.path.basename(B),DARTFORGE_SDK_LIB=D["362"]+"/lib",DART_SDK=D["362"],DARTFORGE_DART_SDK=D["362"],DARTFORGE_HEAP_MAX_MB="256",DARTFORGE_LLVM_DIR="/Volumes/ssd_dock/llvm/LLVM-22.1.8-macOS-ARM64",PATH=os.path.dirname(NODE)+":"+os.environ["PATH"],TMPDIR=H+"/tmp")
for k in ("DARTFORGE_LIB","DARTFORGE_NATIVE_SDK"):
    if not os.path.exists(env[k]): del env[k]
def run(cmd,cwd,t=120,**e):
    try: r=subprocess.run(cmd,cwd=cwd,capture_output=True,text=True,timeout=t,errors="replace",env=dict(env,**e),stdin=subprocess.DEVNULL)
    except subprocess.TimeoutExpired: return ("timeout","","")
    return (r.returncode,r.stdout,r.stderr[-700:])
def key(f,m): return H+"/out/off/"+hashlib.sha1((m+open(f).read()).encode()).hexdigest()
def one(f,m):
    k=key(f,m)
    if m in OFF+["ddc"] and os.path.exists(k) and not os.environ.get('KEEP'): return tuple(json.load(open(k)))
    w=tempfile.mkdtemp(dir=H+"/tmp"); S=D["362"]+"/lib"
    try:
        r=go(f,m,w,S)
    finally: shutil.rmtree(w,ignore_errors=True)
    if m in OFF: os.makedirs(os.path.dirname(k),exist_ok=True); json.dump(r,open(k,"w"))
    if os.environ.get('KEEP'): open(os.environ['KEEP']+'/'+os.path.basename(f)[:-5]+'.'+m,'w').write('exit %s\n'%r[0]+r[1]+('' if r[0]==0 else r[2]))
    return r
def js(p,w):
    s=open(p,encoding="utf-8").read(); open(p,"w",encoding="utf-8").write("globalThis.self=globalThis;"+s); return run([NODE,p],w)
def go(f,m,w,S):
    if m in("vm","vm314"): return run([D["314" if m=="vm314" else "362"]+"/bin/dart","run","--enable-asserts",f],w)
    if m[0]=="d" and m[1].isdigit():
        c=run([D["314" if m.endswith("314") else "362"]+"/bin/dart","compile","js","-O"+m[1],"--no-source-maps",f,"-o",w+"/d.js"],w,240)
        return js(w+"/d.js",w) if c[0]==0 else("compile",c[1][-600:],c[2])
    if m in("exe","opt","stress","optstress"):
        c=run([B+"/dartforge","aot",f,w+"/a","--sdk",S]+(["--optimize"] if m.startswith("opt") else []),w,300)
        return run([w+"/a"],w,**({"DARTFORGE_GC_STRESS":"1"} if "stress" in m else {})) if c[0]==0 else("compile",c[1][-600:],c[2])
    if m=="jit": return run([B+"/dartforge","run",f,"--sdk",S],w,300)
    if m=="dev":
        c=run([os.environ.get("DEVBIN",B+"/dartforge"),"compile-js",f,"-o",w+"/o","--sdk",S],w,240)
        return run([NODE,"main.mjs"],w+"/o") if c[0]==0 else("compile",c[1][-600:],c[2])
    c=run([B+"/dartforge-jsprod",f,"-o",w+"/f.js","-O"+m[1],"--own-sdk","--sdk",S],w,240)
    return js(w+"/f.js",w) if c[0]==0 else("compile",c[1][-600:],c[2])
c=B+"/commit"
print("### bin/%s: %s"%(os.path.basename(B),open(c).read().strip() if os.path.exists(c) else "compiled from an UNKNOWN commit"),flush=True)
with cf.ThreadPoolExecutor(J) as ex:
    F={(f,m):ex.submit(one,os.path.abspath(f),m) for f in a for m in modes}
    for f in a:
        g={}
        for m in modes:
            r=F[f,m].result(); k=(r[1],r[0] if r[0] in (0,"compile") else "x" if m in OUR else 1); g.setdefault(k,[[],r]); g[k][0].append(m)
        print("=== %s: %d group(s)"%(os.path.basename(f),len(g)),flush=True)
        if len(g)==1 and not full: continue
        base=None
        for (o,ok),(ms,r) in g.items():
            print("--",",".join(ms),"exit",r[0])
            L=o.splitlines()
            if base is None or full: base=base or L; print("\n".join("   "+x for x in L[:999]))
            else:
                n=0
                for i in range(max(len(L),len(base))):
                    x=L[i] if i<len(L) else "<none>"; y=base[i] if i<len(base) else "<none>"
                    if x!=y and n<12: n+=1; print("   %d: %s   | want %s"%(i+1,x[:160],y[:160]))
            if ok!=0: print("   err:",r[2][-450:].strip().replace("\n","\n        "))
