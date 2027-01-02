# oursn.py SHA FIXTURE_PREFIX [OPTION...]: reload_<name>_v1.dart, _v2… on our reload, one edit for each line `v<k>`.
import sys,subprocess,os,re,time,tempfile,shutil,threading,signal
b=f'/Volumes/ssd_dock/MyRustProjects/dartforge/target/tmp-main/bin/{sys.argv[1]}/dartforge'; f=sys.argv[2]; n=1
d=tempfile.mkdtemp(prefix='oursn'); m=d+'/main.dart'; shutil.copy(f'{f}_v1.dart',m)
p=subprocess.Popen([b,'reload',m,'--interval','50',*sys.argv[3:]],stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True,errors='replace',start_new_session=True)
def stop():
    try: os.killpg(p.pid,signal.SIGKILL)
    except (ProcessLookupError, PermissionError): pass
t=threading.Timer(float(os.environ.get("OURS_LIMIT","90")),stop); t.start(); last=''
for l in p.stdout:
    l=l.rstrip('\n')
    if l==last or re.match(r'\[reload\] (reading|parsing)',l): continue
    print(l[:int(os.environ.get("OURS_WIDTH","400"))],flush=True); last=l
    if re.match(rf'v{n} ',l):
        n+=1
        if not os.path.exists(f'{f}_v{n}.dart'): break
        time.sleep(.2); open(m,'w').write(open(f'{f}_v{n}.dart').read())
stop(); t.cancel(); print('exit',p.wait()); shutil.rmtree(d)
