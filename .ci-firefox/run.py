"""run.py OUT: opens the page in Firefox without a window and writes what it sends back. Fails if the decoders differ."""
import http.server, json, os, shutil, subprocess, sys, tempfile, threading
here, out = os.path.dirname(os.path.abspath(__file__)), sys.argv[1]; got = threading.Event(); data = []
class H(http.server.BaseHTTPRequestHandler):
    def do_GET(self):
        name = self.path.lstrip("/"); body = b'<!doctype html><meta charset="utf-8"><script src="bundle.js"></script>'
        if name == "bundle.js": body = open(os.path.join(here, name), "rb").read()
        elif name: self.send_error(404); return
        self.send_response(200); self.send_header("Content-Type", "text/javascript; charset=utf-8" if name else "text/html; charset=utf-8"); self.end_headers(); self.wfile.write(body)
    def do_POST(self):
        data.append(self.rfile.read(int(self.headers["Content-Length"]))); self.send_response(204); self.end_headers(); got.set()
    def log_message(self, *a): pass
s = http.server.ThreadingHTTPServer(("127.0.0.1", 0), H); threading.Thread(target=s.serve_forever, daemon=True).start()
p = tempfile.mkdtemp(); f = subprocess.Popen([shutil.which("firefox"), "--headless", "--no-remote", "--profile", p, "http://127.0.0.1:%d/" % s.server_port])
try: ok = got.wait(120)
finally:
    f.terminate()
    try: f.wait(20)
    except subprocess.TimeoutExpired: f.kill()
if not ok: sys.exit("Firefox sent nothing in 120 s")
d = json.loads(data[0])
if "error" in d: sys.exit("the page failed: " + d["error"])
json.dump(d, open(out, "w"), ensure_ascii=True, indent=0)
print(d["agent"]); print("dart2js", json.dumps(d["dart2js"])); print("ours", json.dumps(d["ours"])); print(len(d["rows"]), "messages,", sum(r[1] is not None for r in d["rows"]), "recognised,", len(d["wrong"]), "different")
for w in d["wrong"][:20]: print("DIFF", json.dumps(w))
sys.exit(bool(d["wrong"]))
