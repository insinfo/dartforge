#!/usr/bin/env python3
"""reduce.py FILE TARGET OUT [--jobs N] [--seconds S]: the smallest program found that still differs in TARGET in the same way.
Blocks of lines go first (by levels of braces), then a block is replaced by its content, then expressions in
parentheses by a literal or by a part of themselves. Every candidate must run on the reference."""
import concurrent.futures, os, re, shutil, sys, tempfile, time
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import fuzz

a = sys.argv[1:]; opt = {"--jobs": "3", "--seconds": "1500"}
for k in list(opt):
    if k in a:
        i = a.index(k); opt[k] = a[i + 1]; del a[i:i + 2]
source, target, out = a
JOBS, END = int(opt["--jobs"]), time.time() + int(opt["--seconds"])
fuzz.TIMEOUT = 15
REF = "vm" if target in fuzz.NATIVE else "dart2js-O4" if target.startswith("O4") else "dart2js-O2"
seen, checks = {}, 0


def norm(diff):
    kind, detail = diff
    return kind if kind in ("output", "time", "memory") else kind + re.sub(r"\d+|'[^']*'|`[^`]*`", "#", detail)[:120]


def difference(text):
    """The kind of difference of this program, or None."""
    global checks
    if text in seen:
        return seen[text]
    checks += 1
    d = tempfile.mkdtemp(prefix="reduce")
    try:
        p = os.path.join(d, "p.dart")
        with open(p, "w") as f:
            f.write(text)
        vm = fuzz.target("vm", p, d)   # refuses in half a second what does not compile
        r = None
        if vm[0] == "ok" and vm[1] in (0, 255) and "@@OOM" not in vm[2] and "Error: " not in vm[3].split("Unhandled exception")[0]:
            ref = vm if REF == "vm" else fuzz.target(REF, p, d)
            if ref[0] == "ok" and "@@OOM" not in ref[2] and (REF != "dart2js-O4" or not fuzz.difference(fuzz.target("dart2js-O2", p, d), ref)):
                got = fuzz.target(target, p, d)
                diff = None if got[0] == "ok" and "@@OOM" in got[2] else fuzz.difference(ref, got, "" if REF == "vm" else text)
                r = norm(diff) if diff else None
        seen[text] = r
        return r
    finally:
        shutil.rmtree(d, ignore_errors=True)


pool = concurrent.futures.ThreadPoolExecutor(JOBS)
text = open(source).read()
want = difference(text)
if not want:
    sys.exit("no difference in " + target)
print("want:", want, len(text.splitlines()), "lines", flush=True)


def first(candidates):
    """The first of the candidates that still differs in the same way (looked at in groups of JOBS)."""
    todo = []
    for c in candidates:
        if time.time() > END:
            return None
        todo.append(c)
        if len(todo) == JOBS:
            for x, r in zip(todo, pool.map(difference, todo)):
                if r == want:
                    return x
            todo = []
    for x, r in zip(todo, pool.map(difference, todo)):
        if r == want:
            return x


def nodes(lines, lo, hi):
    """The blocks and single lines between lo and hi, as (start, end)."""
    found, i = [], lo
    while i < hi:
        depth, j = 0, i
        while j < hi:
            s = re.sub(r"'(?:\\.|[^'\\])*'|\"(?:\\.|[^\"\\])*\"", "", lines[j])
            depth += s.count("{") - s.count("}")
            j += 1
            if depth <= 0:
                break
        found.append((i, j)); i = j
    return found


def levels(lines):
    """Lists of siblings, from the outside in."""
    todo = [(0, len(lines))]
    while todo:
        lo, hi = todo.pop(0)
        ns = nodes(lines, lo, hi)
        yield ns
        todo += [(s + 1, e - 1) for s, e in ns if e - s > 2]


def shrink_lines(text):
    lines = text.splitlines()
    for ns in list(levels(lines)):
        size = len(ns)
        dead = [False] * len(ns)
        while size >= 1:
            i = 0
            while i < len(ns):
                part = [k for k in range(i, min(i + size, len(ns))) if not dead[k] and any(lines[x] is not None for x in range(*ns[k]))]
                i += size
                if not part:
                    continue
                cut = {x for k in part for x in range(*ns[k])}
                t = "\n".join(l for x, l in enumerate(lines) if x not in cut and l is not None)
                if time.time() < END and difference(t) == want:
                    for k in part:
                        dead[k] = True
                    lines = [None if x in cut else l for x, l in enumerate(lines)]
            size //= 2
    return "\n".join(l for l in lines if l is not None)


def unwrap(text):
    lines = text.splitlines()
    for ns in levels(lines):
        for s, e in ns:
            if e - s > 1:
                yield "\n".join(lines[:s] + lines[s + 1:e - 1] + lines[e:])


def groups(text):
    """The balanced (), [] and {} of one line, the longest first."""
    stack, found = [], []
    for i, c in enumerate(text):
        if c in "([{":
            stack.append(i)
        elif c in ")]}" and stack:
            s = stack.pop()
            if "\n" not in text[s:i]:
                found.append((s, i + 1))
        elif c == "\n":
            stack = []
    return sorted(found, key=lambda g: g[0] - g[1])


def simpler(text):
    for s, e in groups(text):
        inner = text[s:e]
        if inner in ("()", "[]", "{}"):
            continue
        head = re.search(r"[\w.]*$", text[:s]).group()
        for r in ("(1)", "(true)", "('a')", "(1.5)", "(-1)", "(null)", "[]", "{}", "()", "[1]", "[0]"):
            if len(r) < len(inner):
                yield text[:s] + r + text[e:]
        for r in ("1", "true", "'a'", "1.5"):
            if head:
                yield text[:s - len(head)] + r + text[e:]
        rest = re.match(r"(\s*(?:[-+*/%&|^~<>=!?:.]+|is|as)\s*)", text[e:])
        if rest:
            yield text[:s] + text[e + rest.end():]
        for op in re.finditer(r" (\?\?|[-+*/%&|^<>=!~?:]+) ", inner):
            yield text[:s] + "(" + inner[op.end():] + text[e:]
            yield text[:s] + inner[:op.start()] + ")" + text[e:]
    for m in re.finditer(r"@pragma\([^)]*\)\n?|//.*\n|\b\d{2,}\b|0x[0-9a-fA-F]+|'[^'\n]{2,}'", text):
        yield text[:m.start()] + ("" if m.group()[0] in "@/" else "'a'" if m.group()[0] == "'" else "7") + text[m.end():]


while time.time() < END:
    before = text
    text = shrink_lines(text)
    print(len(text.splitlines()), "lines,", len(text), "bytes,", checks, "checks", flush=True)
    for step in (unwrap, simpler):
        while time.time() < END:
            t = first(step(text))
            if t is None:
                break
            text = t
    with open(out, "w") as f:
        f.write(text + "\n")
    if text == before:
        break
print("end:", len(text.splitlines()), "lines,", len(text), "bytes,", checks, "checks", "(out of time)" if time.time() > END else "")
