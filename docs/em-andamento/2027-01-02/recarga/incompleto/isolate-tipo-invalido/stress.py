# stress.py SHA EDITS [OPTION...]: edits a program between two texts while it makes isolates.
import sys,subprocess,os,re,time,tempfile,shutil,threading,signal,random
b=os.environ.get('DARTFORGE', f'target/tmp-main/bin/{sys.argv[1]}/dartforge'); n=int(sys.argv[2])
A=os.environ.get('A','a'); S=os.path.dirname(os.path.abspath(__file__))
text=[open(f'{S}/{A}{k}.dart').read() for k in (1,2)]
d=tempfile.mkdtemp(prefix='stress'); m=d+'/main.dart'; open(m,'w').write(text[0])
p=subprocess.Popen([b,'reload',m,'--interval','20',*sys.argv[3:]],stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True,errors='replace',start_new_session=True)
def stop():
    try: os.killpg(p.pid,signal.SIGKILL)
    except (ProcessLookupError,PermissionError): pass
t=threading.Timer(float(os.environ.get('OURS_LIMIT','200')),stop); t.start()
k=0; seen=0; kinds={}; tail=[]
for l in p.stdout:
    l=l.rstrip(); 
    if re.match(r'v[12] ',l):
        kinds[l]=kinds.get(l,0)+1; seen+=1
        if l.startswith(f'v{k%2+1} ') and seen>=3:
            k+=1; seen=0
            if k>n: break
            time.sleep(random.random()*.05); open(m,'w').write(text[k%2])
    elif not re.match(r'\[reload\] (reading|parsing|generation)|main',l): tail.append(l[:400])
stop(); t.cancel(); print('edits',k,'exit',p.wait(),len(kinds)); 
for x in kinds.items(): print(x)
print('\n'.join(tail[:40])); shutil.rmtree(d)
