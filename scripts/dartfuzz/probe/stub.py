"""stub.py: for each kept program, does the difference remain when the environment constructors are ordinary calls that throw?"""
import concurrent.futures, glob, os, re, sys, tempfile
HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(HERE, ".."))
import fuzz
STUB = """
Never _env(String t) => throw UnsupportedError('$t can only be used as a const constructor');
@pragma('dart2js:noInline')
bool _envB(String s, {bool? defaultValue}) => _env('bool');
@pragma('dart2js:noInline')
int _envI(String s, {int? defaultValue}) => _env('int');
@pragma('dart2js:noInline')
String _envS(String s, {String? defaultValue}) => _env('String');
"""


def stub(t):
    t = re.sub(r"(?<!const )bool\.(from|has)Environment\(", "_envB(", t)
    t = re.sub(r"(?<!const )int\.fromEnvironment\(", "_envI(", t)
    return re.sub(r"(?<!const )String\.fromEnvironment\(", "_envS(", t) + STUB


def check(p):
    name, text, out = os.path.basename(p)[:-5], open(p).read(), []
    for variant, t in (("as it is", text), ("stub", stub(text))):
        with tempfile.TemporaryDirectory() as d:
            f = os.path.join(d, "p.dart"); open(f, "w").write(t)
            ref = fuzz.target("dart2js-O2", f, d)
            for g in ("dev", "O2-ssa1"):
                out.append((variant, g, fuzz.difference(ref, fuzz.target(g, f, d)) if ref[0] == "ok" else ("reference", ref[3][:300])))
    return name, out


with concurrent.futures.ThreadPoolExecutor(3) as pool:
    rows = list(pool.map(check, sorted(glob.glob(os.path.join(HERE, "seeds", "*.dart")))))
for name, out in rows:
    for v, g, d in out:
        print(name, v, g, d)
one = False
for name, out in rows:
    left = [g for v, g, d in out if v == "stub" and d]
    before = [g for v, g, d in out if v == "as it is" and d]
    use = left or ([] if one else before)
    if before and not left:
        one = True
    if use:
        print("reduce %s:%s" % (name, "O2-ssa1" if "O2-ssa1" in use else use[0]))
