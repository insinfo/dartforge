#!/usr/bin/env python3
"""Random programs of DartFuzz (Dart SDK, runtime/tools/dartfuzz) on every target of DartForge.

  fuzz.py run FIRST COUNT --out DIR [--web yes] [--targets A,B] [--jobs N] [--gc-every N] [--timeout S]
  fuzz.py one FILE [--targets A,B]          every target, with the first difference
  fuzz.py report DIR...                     the counts and the programs that differ

`run` gives the executables, and with --web yes JavaScript: the programs of the two are not the same, because
dart2js refuses the integers that JavaScript does not have. The programs come from gen.dart --flat (without it each one has all the nested types, 4 MB), already compiled (--gen FILE, default gen.dill next to this file). Each
seed gives one program, always the same. References: the Dart VM for the executables, and dart2js -O2 of
the same SDK for JavaScript, where numbers are different by definition. At -O4 checks are removed, so a
program only counts there when dart2js gives the same answer at -O2 and -O4.

A program that prints @@OOM ran out of memory or stack somewhere: how much fits is different in each
target, so it does not count. When the reference has no answer (compile error, time, memory, or anything
else that is not a normal end) there is nothing to compare with.

With FUZZ_PUBLIC=1, for a machine whose log and files anyone reads: a seed is named, and its
program and texts kept, only when an official tool is not in question. Before that, the VM runs the program
again and the executable of `dart compile exe` runs it too, and the three answers must be the same. All the
others, whatever the reason, are only added to one number, "outside the comparison"; the seeds that are
equal are not listed, so nobody finds the others by what is missing.

Environment: DART_SDK, NODE, FORGE (dartforge with --features native), JSPROD (dartforge-jsprod),
SUITE (scripts/run-language-suite.py, for its process limits and JavaScript host).
"""
import concurrent.futures, importlib.util, json, os, re, shutil, sys, tempfile, time

HERE = os.path.dirname(os.path.abspath(__file__))
SUITE = os.environ.get("SUITE") or os.path.join(HERE, "..", "run-language-suite.py")
spec = importlib.util.spec_from_file_location("suite", SUITE)
suite = importlib.util.module_from_spec(spec)
spec.loader.exec_module(suite)
suite.MEMORY_LIMIT = float(os.environ.get("FUZZ_MEMORY_GB", "3"))
DART, NODE, FORGE, JSPROD = suite.DART, suite.NODE, suite.FORGE, suite.JSPROD
LIB = os.path.join(suite.DART_SDK, "lib")
TIMEOUT = 30
JS = ["dev"] + ["O%s-ssa%s" % (l, s) for l in "124" for s in "01"]
NATIVE = ["aot", "aot-opt", "aot-gc", "aot-opt-gc"]
OK, NOCOMPILE = "ok", "compile"
PUBLIC = os.environ.get("FUZZ_PUBLIC") == "1"


def go(cmd, cwd, limit, **env):
    """One process with the limits of time and memory: (state, exit code, stdout, stderr)."""
    if env:
        cmd = ["/usr/bin/env"] + ["%s=%s" % kv for kv in env.items()] + cmd
    c, o, e = suite.run(cmd, cwd, limit)
    if c in suite.LIMIT_NAMES:
        return "time" if c == suite.OVER_TIME else "memory", c, "", ""
    return OK, c, o, e


def built(cmd, cwd, product, **env):
    s, c, o, e = go(cmd, cwd, 180, **env)
    if s != OK:
        return "compile-" + s, c, "", ""
    if c != 0 or not os.path.exists(product):
        return NOCOMPILE, c, "", (o + e)[:3000]
    return None


def on_node(d, js):
    with open(os.path.join(d, "run.cjs"), "w") as f:
        f.write(suite.JS_PRELUDE.replace("./main.js", "./" + js).replace("/main.js", "/" + js))
    return go([NODE, "run.cjs"], d, TIMEOUT)


def target(name, source, d):
    if name in ("vm", "vm-asserts"):
        return go([DART, "--old_gen_heap_size=512"] + (["--enable-asserts"] if name != "vm" else []) + [source], d, TIMEOUT)
    if name == "exe":
        exe = os.path.join(d, "official.exe")
        return built([DART, "compile", "exe", source, "-o", exe], d, exe) or go([exe], d, TIMEOUT)
    if name.startswith("dart2js"):
        js = name + ".js"
        return built([DART, "compile", "js", name[-3:], "--no-source-maps", "--no-minify", source, "-o", os.path.join(d, js)], d, os.path.join(d, js)) or on_node(d, js)
    if name == "dev":
        out = os.path.join(d, "dev")
        return built([FORGE, "compile-js", source, "-o", out, "--sdk", LIB], d, os.path.join(out, "main.mjs")) or go([NODE, "main.mjs"], out, TIMEOUT)
    if name in JS:
        level, ssa = name.split("-ssa")
        js = name + ".js"
        return built([JSPROD, source, "-o", os.path.join(d, js), "-" + level, "--own-sdk", "--sdk", LIB], d, os.path.join(d, js),
                     DARTFORGE_JSPROD_SSA=ssa, DARTFORGE_JSPROD_SSA_VERIFY=ssa) or on_node(d, js)
    if name in NATIVE:
        opt = "-opt" in name
        exe = os.path.join(d, "opt.exe" if opt else "plain.exe")
        if not os.path.exists(exe):
            r = built([FORGE, "aot", source, exe, "--sdk", LIB] + (["--optimize"] if opt else []), d, exe)
            if r:
                return r
        gc = name.endswith("-gc")
        return go([exe], d, TIMEOUT * (4 if gc else 1), DARTFORGE_HEAP_MAX_MB=256, **({"DARTFORGE_GC_STRESS": 1} if gc else {}))
    raise SystemExit("unknown target: " + name)


def text(r):
    # KNOWN: differences already reported, which would hide the others of the same program.
    s = r[2].replace("Instance of '_ByteDataView'", "_ByteDataView").replace("[object DataView]", "Instance of 'NativeByteData'")  # N123
    return zero_keys(s)


def zero_keys(s):
    """JS164: the sign of a zero that is a member of a set or a key of a map, and only there."""
    return re.sub(r"(?m)^.*\{.*$", lambda m: re.sub(r"(?<=\{)-0\.0(?=[,:}])|(?<=, )-0\.0(?=: )|(?<=, )-0\.0(?=[,}])(?=[^\[\]]*\})", "0", m.group()), s)


def folded(ref, r, source):
    """UP85: r with the lines `varN: value` of the reference where dart2js wrote, at compile time, another text for
    the same number: only for a variable that the program declares with a literal, and only when the two are the same number."""
    a, b = ref.split("\n"), r.split("\n")
    if len(a) != len(b):
        return r
    for i, (x, y) in enumerate(zip(a, b)):
        m, n = (re.fullmatch(r"(var\d+): (-?\d+(?:\.\d+)?(?:e[-+]?\d+)?)", l) for l in (x, y))
        if x != y and m and n and m[1] == n[1] and float(m[2]) == float(n[2]) and re.search(r"\b%s = \(*-?\(*[\d.]+(?:e[-+]?\d+)?\)*;" % m[1], source):
            b[i] = x
    return "\n".join(b)


ENVIRONMENT = """
// UP89: dart2js answers these constructors without `const` in the condition of `if` and `?:`, and throws everywhere else, as we always do.
Never _environment(String type) => throw UnsupportedError('$type can only be used as a const constructor');
@pragma('dart2js:noInline')
bool _boolEnvironment(String name, {bool? defaultValue}) => _environment('bool');
@pragma('dart2js:noInline')
int _intEnvironment(String name, {int? defaultValue}) => _environment('int');
@pragma('dart2js:noInline')
String _stringEnvironment(String name, {String? defaultValue}) => _environment('String');
"""


def without_environment(t):
    """The program with ordinary functions that throw in place of the environment constructors."""
    new = re.sub(r"(?<!const )\b(bool|int|String)\.(?:from|has)Environment\(", lambda m: "_%sEnvironment(" % m[1].lower(), t)
    return new + ENVIRONMENT if new != t else t


def difference(ref, r, source=""):
    """None when equal; else (kind, detail)."""
    if r[0] != OK:
        return r[0], first_error(r[3])
    if source:
        r = r[:2] + (folded(ref[2], r[2], source),) + r[3:]
    if text(ref) != text(r):
        a, b = text(ref).split("\n"), text(r).split("\n")
        i = next((i for i in range(min(len(a), len(b))) if a[i] != b[i]), min(len(a), len(b)))
        return "output", "line %d: %r, expected %r%s" % (i + 1, b[i][:160] if i < len(b) else "<end>", a[i][:160] if i < len(a) else "<end>", "; exit %d, %s" % (r[1], first_error(r[3])) if r[1] != ref[1] else "")
    if (ref[1] == 0) != (r[1] == 0) or r[1] < 0:
        return "exit", "exit %d, expected %d; %s" % (r[1], ref[1], first_error(r[3]))
    return None


def first_error(s):
    lines = [l.strip() for l in s.splitlines() if l.strip()]
    best = [l for l in lines if re.search(r"error|panic|exception|unsupported|assert", l, re.I)] or lines
    return re.sub(r"/\S*/", "", best[0])[:260] if best else ""


def program(name, source, targets, keep=None):
    """The state of each target, and the differences."""
    d = tempfile.mkdtemp(prefix="fuzz")
    # The files of a run that is stopped are public too: the texts wait outside until `steady`.
    final, keep = keep, os.path.join(d, "keep") if PUBLIC and keep else keep
    row = {"program": name, "seconds": {}, "state": {}, "differences": {}}
    try:
        got = {}
        with open(source) as f:
            program_text = f.read()

        def get(t):
            if t not in got:
                start = time.time()
                got[t] = target(t, source, d)
                row["seconds"][t] = round(time.time() - start, 2)
            return got[t]
        oom = lambda r: "@@OOM" in r[2]
        reference = {}
        web = [t for t in targets if t in JS]
        needed = ["vm"] if len(web) < len(targets) else []
        for t in needed + (["dart2js-O2"] if web else []) + (["dart2js-O4"] if any(t.startswith("O4") for t in web) else []):
            r = get(t)
            # Nothing else is said about a reference without an answer.
            reference[t] = r if r[0] == OK and r[1] in (0, 255, 1) else None
            if reference[t] is None and t != "vm" and r[0] == NOCOMPILE:
                row.setdefault("refused", first_error(r[3]))
            row["state"][t] = "no answer" if reference[t] is None else "limit" if oom(r) else "ok"
        if reference.get("vm") and any(row["state"][t] == "ok" and text(r) != text(reference["vm"]) for t, r in reference.items() if r):
            row["web"] = True
        for t in targets:
            ref = "vm" if t in NATIVE else "dart2js-O4" if t.startswith("O4") else "dart2js-O2"
            if row["state"][ref] != "ok":
                row["state"][t] = "skipped"
                continue
            if ref == "dart2js-O4" and (row["state"]["dart2js-O2"] != "ok" or difference(reference["dart2js-O2"], reference[ref])):
                row["state"][t] = "unchecked"
                continue
            r = get(t)
            if r[0] == OK and oom(r):
                row["state"][t] = "limit"
                continue
            diff = difference(reference[ref], r, "" if ref == "vm" else program_text)
            if not diff and difference(reference[ref], r):
                row.setdefault("known", []).append("UP85")
            row["state"][t] = "different" if diff else "ok"
            if diff:
                row["differences"][t] = diff
                if keep:
                    os.makedirs(keep, exist_ok=True)
                    shutil.copy(source, os.path.join(keep, name + ".dart"))
                    for n, x in ((ref, reference[ref]), (t, r)):
                        with open(os.path.join(keep, "%s.%s.txt" % (name, n)), "w") as f:
                            f.write(x[2][:200000] + "\n[exit %s] %s" % (x[1], x[3][:3000] if n == t else ""))
        if PUBLIC and row["differences"] and not steady(source, d, reference):
            # Not said here: which one, nor why.
            row["differences"] = {}
            row["state"] = {t: "outside" for t in row["state"]}
        elif PUBLIC and row["differences"] and final:
            shutil.copytree(keep, final, dirs_exist_ok=True)
        return row
    finally:
        shutil.rmtree(d, ignore_errors=True)


def steady(source, d, reference):
    """Whether the official tools agree on the program: the VM twice and its executable. For JavaScript, whose
    numbers are others, the same three among themselves, and dart2js compiled again gives the same answer."""
    def same(a, b):
        return a[0] == b[0] == OK and a[1] == b[1] and a[1] in (0, 255, 1) and a[2] == b[2] and "@@OOM" not in a[2]
    vm = reference.get("vm") or target("vm", source, d)
    if not same(vm, target("vm", source, d)) or not same(vm, target("exe", source, d)):
        return False
    return all(same(r, target(t, source, d)) for t, r in reference.items() if r and t != "vm")


def public_report(rows, out=sys.stdout):
    """The counts, and only the seeds with a difference of ours."""
    outside = sum(1 for r in rows if not r["differences"] and any(x != "ok" for x in r["state"].values()))
    print("%d programs" % len(rows), file=out)
    print("%d outside the comparison, all or in part" % outside, file=out)
    for n in JS + NATIVE:
        print("%-12s%6d different" % (n, sum(1 for r in rows if n in r["differences"])), file=out)
    print(file=out)
    for r in sorted((r for r in rows if r["differences"]), key=lambda r: int(r["program"])):
        for t, (kind, detail) in r["differences"].items():
            print("%s %s: %s: %s" % (r["program"], t, kind, detail), file=out)


def generate(first, count, out, *flags):
    gen = os.environ.get("GEN") or os.path.join(HERE, "gen.dill")
    c, o, e = suite.run([DART, gen, str(first), str(count), out, "--flat", *flags], out, 900)
    if c != 0 and PUBLIC:
        raise SystemExit("the generator failed")
    if c != 0:
        raise SystemExit("the generator failed: %s %s %s" % (c, o[-2000:], e[-2000:]))


def report(rows, out=sys.stdout):
    rows = sorted(rows, key=lambda r: int(r["program"]) if r["program"].isdigit() else 0)
    names = ["vm", "dart2js-O2", "dart2js-O4"] + JS + NATIVE
    states = ["ok", "different", "limit", "skipped", "unchecked", "no answer"]
    print("%d programs; %d where dart2js and the VM differ (numbers of the web)" % (len(rows), sum(1 for r in rows if r.get("web"))), file=out)
    print("%-12s" % "target" + "".join("%11s" % s for s in states) + "%12s" % "seconds", file=out)
    for n in names:
        s = [r["state"].get(n) for r in rows]
        if any(s):
            print("%-12s" % n + "".join("%11d" % s.count(x) for x in states) + "%12.0f" % sum(r["seconds"].get(n, 0) for r in rows), file=out)
    print(file=out)
    for r in rows:
        groups = {}
        for t, (kind, detail) in r["differences"].items():
            groups.setdefault((kind, detail), []).append(t)
        for (kind, detail), ts in groups.items():
            print("%s %s: %s: %s" % (r["program"], ",".join(ts), kind, detail), file=out)
    refused = {}
    for r in rows:
        if "refused" in r:
            refused.setdefault(re.sub(r"\d+", "#", r["refused"]), []).append(r["program"])
    for k, v in sorted(refused.items(), key=lambda kv: -len(kv[1])):
        print("dart2js refuses %d (%s): %s" % (len(v), " ".join(v[:5]), k), file=out)
    none = [r["program"] for r in rows if "no answer" in (r["state"].get("vm"), r["state"].get("dart2js-O2"))]
    if none:
        print("no reference: " + " ".join(none), file=out)


def main(a):
    global TIMEOUT
    opt = {"--out": None, "--targets": None, "--jobs": "2", "--gc-every": "5", "--timeout": "30", "--web": "no"}
    rest = []
    while a:
        x = a.pop(0)
        if x in opt:
            opt[x] = a.pop(0)
        else:
            rest.append(x)
    TIMEOUT = int(opt["--timeout"])
    targets = opt["--targets"].split(",") if opt["--targets"] else JS + NATIVE
    if rest[:1] == ["report"]:
        rows = []
        for d in rest[1:]:
            with open(os.path.join(d, "rows.jsonl")) as f:
                rows += [json.loads(l) for l in f]
        return report(rows)
    if rest[:1] == ["one"]:
        row = program("0", os.path.abspath(rest[1]), targets)
        report([row])
        return 1 if row["differences"] else 0
    first, count, out = int(rest[1]), int(rest[2]), os.path.abspath(opt["--out"])
    source = tempfile.mkdtemp(prefix="programs") if PUBLIC else os.path.join(out, "programs")
    os.makedirs(source, exist_ok=True)
    os.makedirs(out, exist_ok=True)
    if opt["--web"] == "yes":
        targets = [t for t in targets if t in JS]
        generate(first, count, source, "--web")
        for s in range(first, first + count):
            p = os.path.join(source, "%d.dart" % s)
            with open(p) as f:
                t = without_environment(f.read())
            with open(p, "w") as f:
                f.write(t)
    else:
        targets = [t for t in targets if t in NATIVE]
        generate(first, count, source)
    journal, rows, start = os.path.join(out, "rows.jsonl"), [], time.time()
    if os.path.exists(journal):
        with open(journal) as f:
            rows = [json.loads(l) for l in f]
    done = {r["program"] for r in rows}

    def seed(s):
        ts = [t for t in targets if not t.endswith("-gc") or s % int(opt["--gc-every"]) == 0]
        try:
            return program(str(s), os.path.join(source, "%d.dart" % s), ts, os.path.join(out, "different"))
        except Exception as e:
            if not PUBLIC:
                raise
            print("an error of this script: " + type(e).__name__, flush=True)
            return {"program": str(s), "seconds": {}, "differences": {}, "state": {t: "outside" for t in ts}}
    with concurrent.futures.ThreadPoolExecutor(int(opt["--jobs"])) as pool, open(journal, "a") as f:
        for r in concurrent.futures.as_completed([pool.submit(seed, s) for s in range(first, first + count) if str(s) not in done]):
            rows.append(r.result())
            if not PUBLIC or rows[-1]["differences"]:
                f.write(json.dumps({k: v for k, v in rows[-1].items() if not PUBLIC or k in ("program", "differences")}) + "\n")
                f.flush()
            if rows[-1]["differences"]:
                print(rows[-1]["program"], " ".join(rows[-1]["differences"]), flush=True)
    shutil.rmtree(source)
    (public_report if PUBLIC else report)(rows)
    print("%d programs in %.0f s" % (count, time.time() - start))


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
