import subprocess,sys,os,re,time,tempfile,resource
H="/path/to/dartforge/target/tmp-apps/tri"; B=H+"/bin/m7"; S="/path/to/tools/dart/3.6.2/dart-sdk/lib"
ns=[int(x) for x in sys.argv[1].split(",")]; modes=sys.argv[2].split(","); names=sys.argv[3:]
here=os.path.dirname(os.path.abspath(__file__)); src=open(here+"/gen.py").read()
import pathlib
for n in ns:
    d=here+f"/grow/{n}"; os.makedirs(d,exist_ok=True)
    subprocess.run([sys.executable,"-I",here+"/gen.py",str(n)],cwd=d,check=True,stdout=subprocess.DEVNULL)
env=dict(os.environ,DARTFORGE_LIB=B+"/lib",DARTFORGE_NATIVE_SDK=B+"/native_sdk",DARTFORGE_NATIVE_CACHE=H+"/cache/m7",DARTFORGE_CACHE_DIR=H+"/cache/js-m7",DARTFORGE_SDK_LIB=S,DARTFORGE_DART_SDK_JS="/path/to/dartforge/runtime/ddc/dart_sdk.js",DARTFORGE_LLVM_DIR="/path/to/llvm/LLVM-22.1.8-macOS-ARM64",TMPDIR=H+"/tmp")
import shutil
for g in names:
    row=[g]
    for m in modes:
        for n in ns:
            f=here+f"/grow/{n}/{g}.dart"; w=tempfile.mkdtemp(dir=H+"/tmp")
            c={"exe":[B+"/dartforge","aot",f,w+"/a","--sdk",S],"p1":[B+"/dartforge-jsprod",f,"-o",w+"/f.js","-O1","--own-sdk","--sdk",S],"dev":[B+"/dartforge","compile-js",f,"-o",w+"/o","--sdk",S],"an":[B+"/dartforge","analyze",f,"--sdk",S]}[m]
            t=time.time(); p=subprocess.Popen(["/usr/bin/time","-l"]+c,stdout=subprocess.DEVNULL,stderr=subprocess.PIPE,text=True,env=env,start_new_session=True)
            try:
                e=p.communicate(timeout=60)[1]; r=re.search(r"(\d+)\s+maximum resident",e); row.append(f"{m}{n}:{time.time()-t:.1f}s/{int(r[1])>>20}MB"+("" if p.returncode==0 else f"!{p.returncode}"))
            except subprocess.TimeoutExpired:
                os.killpg(p.pid,9); p.wait(); row.append(f"{m}{n}:>60s")
            shutil.rmtree(w,ignore_errors=True)
            if row[-1].endswith(">60s"): break
    print("  ".join(row),flush=True)
