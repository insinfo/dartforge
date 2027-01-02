"""winpage.py DIR...: the programs of each DIR in this machine's Chrome, without a cache; DIR.txt has the answers and DIR.served what was sent"""
import http.server,os,socketserver,subprocess,sys,tempfile,threading,time
CHROME=r'C:\Program Files\Google\Chrome\Application\chrome.exe'; root=os.path.dirname(os.path.abspath(__file__))
def run(d,port):
    done=threading.Event(); served=open(os.path.join(root,d+'.served'),'w')
    class H(http.server.SimpleHTTPRequestHandler):
        def __init__(s,*a,**k): super().__init__(*a,directory=os.path.join(root,d),**k)
        def do_POST(s):
            data=s.rfile.read(int(s.headers['content-length'])); open(os.path.join(root,d+'.txt'),'wb').write(data); s.send_response(200); s.end_headers(); done.set()
        def end_headers(s): s.send_header('Cache-Control','no-store'); super().end_headers()
        def log_message(s,*a): pass
        def log_request(s,code='-',size='-'):
            p=s.path.split('?')[0].lstrip('/'); f=os.path.join(root,d,p)
            if p.endswith('.js') and os.path.exists(f): served.write('%d %s %d\n'%(int(code),p,os.path.getsize(f))); served.flush()
    class S(socketserver.ThreadingMixIn,http.server.HTTPServer): daemon_threads=True
    s=S(('127.0.0.1',port),H); threading.Thread(target=s.serve_forever,daemon=True).start(); t=time.time()
    with tempfile.TemporaryDirectory(dir=root,ignore_cleanup_errors=True) as profile:
        c=subprocess.Popen([CHROME,'--headless=new','--disable-gpu','--no-first-run','--no-default-browser-check','--disable-background-networking','--user-data-dir='+profile,'http://127.0.0.1:%d/index.html'%port],stdout=subprocess.DEVNULL,stderr=subprocess.DEVNULL)
        ok=done.wait(900); subprocess.run(['taskkill','/T','/F','/PID',str(c.pid)],stdout=subprocess.DEVNULL,stderr=subprocess.DEVNULL); time.sleep(1)
    s.shutdown(); s.server_close(); print(d,'answered' if ok else 'NO ANSWER',round(time.time()-t),'s',flush=True)
for i,d in enumerate(sys.argv[1:]): run(d,8791+i)
