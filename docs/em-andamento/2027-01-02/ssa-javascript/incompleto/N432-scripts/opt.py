# opt.py: time, peak memory and the phases of --optimize and of wasm over nested patterns and elements, with the compiler of main.
import subprocess,sys,time,os
h=os.path.dirname(os.path.abspath(__file__)); W="@ROOT@/target/tmp-hunt/bin/m3"
env={**os.environ,"DARTFORGE_LIB":W+"/lib","DARTFORGE_LLVM_DIR":"@TOOLS@/llvm/LLVM-22.1.8-macOS-ARM64"}
S={"and":lambda k:"dynamic o = t; if (o is List && o.length == 1"+" && (o = o[0]) is List && o.length == 1"*(k-1)+") {} print(1);","pattern":lambda k:"Object? o = 1; if (o case "+"["*k+"_"+"]"*k+") {} print(1);","elem":lambda k:"print(["+"if (t) "*k+"1]);"}
for case in sys.argv[1:]:
  c,n,k=case.split(":"); f=f"{h}/p_{n}{k}.dart"; open(f,"w").write("void main() {\n  final t = DateTime.now().year > 0;\n  "+S[n](int(k))+"\n}\n")
  a={"opt":["aot",f,h+"/p.exe","--optimize","--timings"],"plain":["aot",f,h+"/p.exe","--timings"],"ir":["compile-native",f,"--optimize","--emit-ir","-o",f"{h}/p_{n}{k}.ll"],"wasm":["compile-wasm",f,"-o",h+"/p.wasm","--timings"]}[c]
  t=time.time(); p=subprocess.run(["/usr/bin/time","-l",W+"/dartforge"]+a,capture_output=True,env=env,cwd=h,text=True); o=p.stdout+p.stderr
  peak=[l.split()[0] for l in o.splitlines() if "maximum resident" in l]; print(f"== {case} exit {p.returncode} {time.time()-t:.1f}s peak {int(peak[0])>>20 if peak else '?'} MB",flush=True)
  for l in o.splitlines():
    if l.strip() and not l.startswith("   ") or "ms" in l: print("   ",l[:130])
