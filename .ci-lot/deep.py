"""deep.py BIN_DIR JOBS [FILTER]: every command that reads Dart over sources nested below and above the limit of 5,000 levels. A command may accept or refuse; it may not die. One line per command and shape."""
import concurrent.futures, json, os, queue, re, shutil, subprocess, sys, tempfile, threading, time
WIN = os.name == "nt"; B = os.path.abspath(sys.argv[1]); E = ".exe" if WIN else ""; J = int(sys.argv[2]); ONLY = sys.argv[3] if len(sys.argv) > 3 else ""
mix = lambda k: "print(" + "(!!!!!!!!" * (k // 10) + "true" + ")" * (k // 10) + ");"
S = {
 "neg": lambda k: "print(" + "!" * k + "true);",
 "minus": lambda k: "print(" + "- " * k + "1);",
 "cond": lambda k: "print(" + "t ? 1 : " * k + "1);",
 "elem": lambda k: "print([" + "if (t) " * k + "1]);",
 "type": lambda k: "List<" * k + "int" + ">" * k + "? x; print(x);",
 "function_type": lambda k: "void Function(" * k + "int" + ")" * k + "? x; print(x);",
 "record_type": lambda k: "(" * k + "int" + ",)" * k + "? x; print(x);",
 "pattern": lambda k: "Object? o = 1; if (o case " + "[" * k + "_" + "]" * k + ") {} print(1);",
 "assign": lambda k: "int a; " + "a = " * k + "1; print(a);",
 "mix": mix,
 "sum": lambda k: "print(" + "1 + " * k + "1);",
 "chain": lambda k: "print(1" + ".abs()" * k + ");",
}
T = {"in_template_neg": lambda k: "!" * k + "n", "in_template_paren": lambda k: "(" * k + "n" + ")" * k, "in_template_cond": lambda k: "n ? 1 : " * k + "1", "in_template_tags": None}
def template(n, k): return "<p>" * k + "</p>" * k if n == "in_template_tags" else "<p>{{ " + (T[n](k) if n in T else "n") + " }}</p>"
def member(n, k): return "" if n in T else "void m(bool t) { " + S[n](k) + " }"
def source(n, k): return "void main() {\n  final t = DateTime.now().year > 0;\n  " + S[n](k) + "\n}\n"
limited = [] if WIN else ["sh", "-c", 'ulimit -s 1024 && exec "$0" "$@"']
def run(cmd, cwd, limit=300, data=None, env=None):
    t = time.time()
    try: p = subprocess.run(limited + cmd, cwd=cwd, capture_output=True, timeout=limit, input=data, env={**os.environ, **(env or {})})
    except subprocess.TimeoutExpired: return "SLOW", "", limit
    o = (p.stdout + p.stderr).decode("utf-8", "replace"); c = p.returncode
    dead = c < 0 or c in (134, 136, 139, 0xC00000FD, 0xC0000409, 0xC0000005) or c > 0x80000000 or "overflowed its stack" in o or "stack overflow" in o.lower() and "too many nested" not in o or "panicked at" in o
    return ("CRASH" if dead else "nested" if "too many nested" in o else "ok" if c == 0 else f"exit{c}"), o, time.time() - t
def lsp(d, f):
    text = open(f, encoding="utf-8").read(); uri = "file:///" + os.path.abspath(f).replace("\\", "/").lstrip("/"); doc = {"uri": uri}; at = {"line": 1, "character": 8}; whole = {"start": {"line": 0, "character": 0}, "end": {"line": 3, "character": 0}}
    p = subprocess.Popen(limited + [f"{B}/dartforge-lsp{E}"], cwd=d, stdin=subprocess.PIPE, stdout=subprocess.PIPE, stderr=open(d + "/err", "wb")); got = queue.Queue()
    def read():
        while True:
            n = 0
            while True:
                l = p.stdout.readline()
                if not l: got.put(None); return
                if not l.strip(): break
                if l.lower().startswith(b"content-length"): n = int(l.split(b":")[1])
            got.put(json.loads(p.stdout.read(n)))
    threading.Thread(target=read, daemon=True).start()
    def send(m):
        b = json.dumps({"jsonrpc": "2.0", **m}).encode(); p.stdin.write(b"Content-Length: %d\r\n\r\n" % len(b) + b); p.stdin.flush()
    start = time.time(); pending = {0}; seen = ""; failed = []
    def wait(until):
        nonlocal seen
        while time.time() - start < 400:
            try: m = got.get(timeout=5)
            except queue.Empty: continue
            if m is None: return False
            if "method" in m and "id" in m: send({"id": m["id"], "result": None}); continue
            if m.get("method") == "textDocument/publishDiagnostics": seen += json.dumps(m)[:20000]
            if "id" in m and "method" not in m:
                pending.discard(m["id"])
                if m.get("error"): failed.append(m["error"].get("message", "")[:80])
            if until(m): return True
        return None
    root = "file:///" + os.path.abspath(d).replace("\\", "/").lstrip("/")
    try:
        send({"id": 0, "method": "initialize", "params": {"processId": None, "rootUri": root, "capabilities": {}, "workspaceFolders": [{"uri": root, "name": "x"}]}}); r = wait(lambda m: not pending)
        if r:
            send({"method": "initialized", "params": {}}); send({"method": "textDocument/didOpen", "params": {"textDocument": {"uri": uri, "languageId": "dart", "version": 1, "text": text}}})
            r = wait(lambda m: m.get("method") == "textDocument/publishDiagnostics"); start = time.time()
            asks = [("textDocument/" + m, {"textDocument": doc, **x}) for m, x in {"documentSymbol": {}, "formatting": {"options": {"tabSize": 2, "insertSpaces": True}}, "semanticTokens/full": {}, "foldingRange": {}, "selectionRange": {"positions": [at]}, "hover": {"position": at}, "definition": {"position": at}, "completion": {"position": {"line": 2, "character": 2}}, "documentHighlight": {"position": at}, "references": {"position": {"line": 0, "character": 6}, "context": {"includeDeclaration": True}}, "codeAction": {"range": whole, "context": {"diagnostics": []}}, "inlayHint": {"range": whole}, "prepareRename": {"position": at}, "rename": {"position": at, "newName": "u"}}.items()] + [("workspace/symbol", {"query": "main"})]
            if r:
                for i, (m, x) in enumerate(asks): pending.add(i + 1); send({"id": i + 1, "method": m, "params": x})
                r = wait(lambda m: not pending)
                if r:
                    send({"method": "textDocument/didChange", "params": {"textDocument": {"uri": uri, "version": 2}, "contentChanges": [{"text": text + "\n"}]}}); r = wait(lambda m: m.get("method") == "textDocument/publishDiagnostics"); pending.add(99); send({"id": 99, "method": "shutdown"}); r = r and wait(lambda m: not pending)
    except (BrokenPipeError, OSError): r = False
    p.kill(); err = open(d + "/err", encoding="utf-8", errors="replace").read(); bad = "overflowed" in err or "panicked" in err or "stack" in err.lower()
    return ("CRASH" if r is False or bad else "SLOW waiting " + str(sorted(pending)) if r is None else "nested" if "too many nested" in seen else "ok") + (" errors:" + "|".join(sorted(set(failed))) if failed else ""), err, time.time() - start
D = f"{B}/dartforge{E}"
C = {
 "compile-js": lambda d, f: run([D, "compile-js", f, "-o", d + "/o1"], d),
 "dev": lambda d, f: run([D, "dev", f, "-o", d + "/o2", "--once"], d),
 "production-O1": lambda d, f: run([f"{B}/dartforge-jsprod{E}", f, "-O1", "-o", d + "/p1.js"], d),
 "production-O4": lambda d, f: run([f"{B}/dartforge-jsprod{E}", f, "-O4", "-o", d + "/p4.js"], d),
 "production-O4-ssa": lambda d, f: run([f"{B}/dartforge-jsprod{E}", f, "-O4", "-o", d + "/p5.js"], d, env={"DARTFORGE_JSPROD_SSA": "1", "DARTFORGE_JSPROD_SSA_VERIFY": "1"}),
 "analyze": lambda d, f: run([D, "analyze", "--format=json", f], d),
 "format": lambda d, f: run([D, "format", "-o", "none", f], d),
 "macros": lambda d, f: run([D, "macros", f], d),
 "test": lambda d, f: run([D, "test", f], d),
 "aot": lambda d, f: run([D, "aot", f, d + "/a1" + E], d, 600),
 "aot-optimize": lambda d, f: run([D, "aot", f, d + "/a2" + E, "--optimize"], d, 600),
 "run": lambda d, f: run([D, "run", f], d, 600),
 "compile-wasm": lambda d, f: run([D, "compile-wasm", f, "-o", d + "/w.wasm"], d, 600),
 "lsp": lsp,
}
def ngx(n, k):
    d = tempfile.mkdtemp(); os.makedirs(d + "/lib"); os.makedirs(d + "/.dart_tool"); open(d + "/pubspec.yaml", "w").write("name: x\nenvironment:\n  sdk: ^3.6.0\n"); json.dump({"configVersion": 2, "packages": [{"name": "x", "rootUri": "../", "packageUri": "lib/", "languageVersion": "3.6"}]}, open(d + "/.dart_tool/package_config.json", "w"))
    for i in range(6): open(f"{d}/lib/c{i}.dart", "w", encoding="utf-8", newline="\n").write("import 'package:ngx_next/core.dart';\n@Component(selector: 'x-c%d', template: '%s')\nclass C%d { bool n = false; %s }\n" % (i, template(n, k), i, member(n, k)))
    r = run([D, "ngx", d], d); shutil.rmtree(d, ignore_errors=True); return r
def ng(n, k):
    """The ngdart generator, in the package of its corpus (NG_ROOT, after `dart pub get`)."""
    d = tempfile.mkdtemp(); x = d + "/x"; shutil.copytree(os.environ["NG_ROOT"], x, ignore=shutil.ignore_patterns("dartforge", "src", "web", "oraculo", "corpus_ngdart.dart")); os.makedirs(x + "/lib/src")
    open(x + "/lib/src/deep.dart", "w", encoding="utf-8", newline="\n").write("import 'package:ngdart/angular.dart';\n@Component(selector: 'x-deep', template: '%s')\nclass Deep { bool n = false; %s }\n" % (template(n, k), member(n, k)))
    open(x + "/lib/m.dart", "w", encoding="utf-8", newline="\n").write("import 'package:ngdart/angular.dart';\nimport 'src/deep.template.dart' as ng;\nvoid main() => runApp(ng.DeepNgFactory);\n")
    r = run([D, "compile-js", "lib/m.dart", "-o", d + "/o"], x); shutil.rmtree(d, ignore_errors=True); return r
def one(c, n, k):
    if c in ("ngx", "ng"): return ngx(n, k) if c == "ngx" else ng(n, k)
    d = tempfile.mkdtemp(); f = d + "/x.dart"; open(f, "w", encoding="utf-8", newline="\n").write(source(n, k)); r = C[c](d, f); shutil.rmtree(d, ignore_errors=True); return r
run([D, "aot", __file__.replace("deep.py", "hello.dart"), tempfile.gettempdir() + "/hello_deep" + E], "."); bad = 0
DEPTHS = (450, 1500, 4980, 5200, 100000)
with concurrent.futures.ThreadPoolExecutor(J) as pool:
    work = {(c, n): {k: pool.submit(one, c, n, k) for k in DEPTHS if k < 100000 or c in ("compile-js", "analyze", "format", "lsp", "ngx", "production-O4") and n not in ("sum", "chain")} for c in [*C, "ngx", "ng"] for n in [*S, *T] if (n in S or c in ("ngx", "ng")) and re.search(ONLY, f"{c} {n}")}
    for (c, n), runs in work.items():
        line = []
        for k, r in runs.items():
            v, o, t = r.result(); note = ""
            if v.startswith(("CRASH", "SLOW")): bad += 1; note = " [" + " / ".join([x for x in o.splitlines() if x.strip()][-3:])[-240:] + "]"
            elif v.startswith("exit"): note = " [" + next((x for x in o.splitlines() if "rror" in x), o[:120])[:160] + "]"
            line.append(f"{k}:{v}{note} {t:.0f}s")
        print(f"{c} {n}: " + "; ".join(line), flush=True)
print("DEEP-DONE bad", bad); sys.exit(1 if bad else 0)
