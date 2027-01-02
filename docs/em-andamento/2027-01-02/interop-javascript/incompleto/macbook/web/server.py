#!/usr/bin/env python3
"""Serves the compiled apps to one browser at a time and collects its results.

usage: server.py PORT WWW_DIR RESULTS_DIR
Bound to loopback: the MacBook reaches it through an ssh reverse tunnel.
Serves only WWW_DIR/<app>/<variant>/, WWW_DIR/_corpus/ and the driver. Exits on
POST /__done or after IDLE seconds without a request."""
import http.server, json, os, re, sys, threading, time, urllib.parse

PORT, WWW, OUT = int(sys.argv[1]), os.path.realpath(sys.argv[2]), os.path.realpath(sys.argv[3])
IDLE = int(os.environ.get("IDLE", "240"))
HERE = os.path.dirname(os.path.realpath(__file__))
TYPES = {"html": "text/html; charset=utf-8", "js": "text/javascript", "mjs": "text/javascript",
         "css": "text/css; charset=utf-8", "json": "application/json", "svg": "image/svg+xml", "png": "image/png"}
# Records errors before any script of the app runs.
PROBE = b"""<script>(function(){var e=window.__errs=[];function s(x){try{return String(x&&x.stack?x+' @ '+x.stack:x).slice(0,600)}catch(_){return '?'}}
window.addEventListener('error',function(v){e.push('error: '+(v.message?v.message+' ('+v.filename+':'+v.lineno+':'+v.colno+')':'load '+(v.target&&(v.target.src||v.target.href))))},true);
window.addEventListener('unhandledrejection',function(v){e.push('rejection: '+s(v.reason))});
var c=console.error;console.error=function(){e.push('console: '+Array.prototype.map.call(arguments,s).join(' '));c.apply(console,arguments)}})()</script>"""
state = {"root": None, "heroes": [], "requests": [], "last": time.time()}


def reset(app, variant):
    root = os.path.realpath(os.path.join(WWW, app, variant))
    if not root.startswith(WWW + os.sep) or not os.path.isdir(root):
        raise ValueError(root)
    state["root"], state["requests"] = root, []
    state["heroes"] = [{"id": i + 1, "name": n, "power": p} for i, (n, p) in enumerate(
        [("Windstorm", "wind"), ("Bombasto", "bombs"), ("Magneta", "magnets"), ("Tornado", "weather")])]


class Handler(http.server.BaseHTTPRequestHandler):
    protocol_version = "HTTP/1.1"

    def log_message(self, *a):
        pass

    def reply(self, body, kind="application/json", status=200):
        if not isinstance(body, bytes):
            body = json.dumps(body).encode()
        self.send_response(status)
        self.send_header("Content-Type", kind)
        self.send_header("Content-Length", str(len(body)))
        self.send_header("Cache-Control", "no-store")
        self.end_headers()
        self.wfile.write(body)

    def file(self, root, rel, page=False):
        path = os.path.realpath(os.path.join(root, rel.lstrip("/")))
        if not path.startswith(root + os.sep) or not os.path.isfile(path):
            return self.reply(b"", "text/plain", 404)
        data = open(path, "rb").read()
        if page:
            data = re.sub(rb"<head[^>]*>", lambda m: m.group(0) + PROBE, data, count=1)
        self.reply(data, TYPES.get(path.rsplit(".", 1)[-1], "application/octet-stream"))

    def body(self):
        return self.rfile.read(int(self.headers.get("Content-Length") or 0))

    def do_GET(self):
        state["last"] = time.time()
        url = urllib.parse.urlsplit(self.path)
        path, query = urllib.parse.unquote(url.path), dict(urllib.parse.parse_qsl(url.query))
        if path in ("/__driver.html", "/__driver.js", "/__corpus.html", "/__corpus.js"):
            return self.file(HERE, path[3:])
        if path == "/__select":
            reset(query["app"], query["variant"])
            return self.reply({})
        if path == "/__requests":
            return self.reply(state["requests"])
        if path == "/__plan":
            return self.file(OUT, "plan.json")
        if path.startswith("/__corpus/"):
            return self.file(os.path.join(WWW, "_corpus"), path[len("/__corpus/"):])
        if path.startswith("/api/"):
            return self.api("GET", path[4:], query)
        if path == "/favicon.ico":
            return self.reply(b"", "image/x-icon")
        if state["root"] is None:
            return self.reply(b"", "text/plain", 404)
        state["requests"].append(path)
        if "." not in path.rsplit("/", 1)[-1] or path.endswith("/index.html"):
            return self.file(state["root"], "index.html", page=True)
        self.file(state["root"], path)

    def do_PUT(self):
        self.api("PUT", urllib.parse.urlsplit(self.path).path[4:], {})

    def api(self, method, path, query):
        if path == "/heroes":
            q = query.get("q", "").lower()
            return self.reply([h for h in state["heroes"] if q in h["name"].lower()])
        m = re.fullmatch(r"/heroes/(\d+)", path)
        hero = m and next((h for h in state["heroes"] if h["id"] == int(m[1])), None)
        if not hero:
            return self.reply({"error": f"no hero {m[1] if m else path}"}, status=404)
        if method == "PUT":
            hero["name"] = json.loads(self.body())["name"]
        self.reply(hero)

    def do_POST(self):
        state["last"] = time.time()
        body = self.body()
        if self.path == "/__result":
            with open(os.path.join(OUT, "results.jsonl"), "ab") as f:
                f.write(body.replace(b"\n", b" ") + b"\n")
            return self.reply({})
        if self.path == "/__done":
            self.reply({})
            threading.Thread(target=self.server.shutdown).start()
            return
        self.reply({}, status=404)


os.makedirs(OUT, exist_ok=True)
server = http.server.ThreadingHTTPServer(("127.0.0.1", PORT), Handler)
server.daemon_threads = True


def watch():
    while time.time() - state["last"] < IDLE:
        time.sleep(2)
    with open(os.path.join(OUT, "results.jsonl"), "a") as f:
        f.write(json.dumps({"kind": "timeout", "idle": IDLE}) + "\n")
    server.shutdown()


threading.Thread(target=watch, daemon=True).start()
print("ready", flush=True)
server.serve_forever()
