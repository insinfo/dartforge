#!/usr/bin/env python3
"""Is `crates/runtime/effects.tsv` true? The proof is the call graph of the runtime.

The passes and the HIR verifier read the same table, so a wrong line there deceives
both, and a program only shows it if it goes through that function in that state.
Here the LLVM IR of the runtime says what each function can reach:

  collects    the collector (`heap::check_collection_allowed`, which every
              collection calls first)
  throws      the record of a pending exception (`exceptions::set_exception`)
  runs_dart   a call of generated code (the rows of CALLS that say so)
  writes      for the declarations of `llvm/externs.rs` with `memory(...)` and
              without `write`: a store through an address made from a handle

`DARTFORGE_EFFECTS=check` is not a replacement: it sees a collection and an exception, if
the program goes there, and neither a write nor Dart code under a function that may throw
(planted in `closure_entry` and in the writes of `string_hash`, it found none).

A mark 0 with a path to the effect is an error, and the path is shown. A mark 1
without a path is allowed: what is not proved counts as "may".

Why no path is missed: an edge is a direct call or any other mention of a function,
also through a constant such as a vtable, so a pointer made in a reachable function is
followed. What is left are pointers that come from memory or from a parameter. Each
function that calls one is in CALLS with what it may do and why, and one that is not
there is an error. Functions of the system and of `std` have no body here; they only
call back what they receive, which is a mention.

The code is the one of this machine and of each `--target`, such as the WebAssembly runtime.
A function that none of them has is listed at the end.

  check-effects.py [--target TRIPLE]... [--keep DIR] [--seeded]

--seeded marks some functions wrongly, in memory, and demands that each one is found.
"""

import argparse
import collections
import os
import re
import subprocess
import sys
import tempfile

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
KINDS = ("collects", "throws", "runs_dart")
NAME = r'("[^"]+"|[\w.$]+)'
MENTION = re.compile("@" + NAME)
DEFINE = re.compile("^define .*?@" + NAME + r"\(")
CALL = re.compile(r'\b(?:call|invoke)\b[^@%]*?([@%]"[^"]+"|[@%][\w.$]+)\(')

# The functions that call an address from memory or from a parameter, one per row: its name,
# how many of these calls it has on macOS, Linux, Windows and WebAssembly without
# optimization, the effects of what it calls and why. The review of a change is the review
# of a row, so a new function, another number of calls and a row without a function are
# errors.
CALLS = "scripts/data/runtime-indirect-calls.tsv"
SYSTEMS = ("macos", "linux", "windows", "wasm")
# What a function with `memory(...)` may still write, and why the generated code cannot
# tell: (function, the function that writes, reason).
WRITES = [
    ("dartforge_object_fields", "dartforge_object_fields", "the state of the block in its header, which only the collector and the barrier of writes read"),
    ("dartforge_is_subclass", "dartforge_is_subclass", "the caches of the subclass test"),
]


class Name:
    """The path of a function in its v0 symbol: the item itself, without the generic arguments nor crate hashes."""
    BASIC = dict(a="i8", b="bool", c="char", d="f64", e="str", f="f32", h="u8", i="isize", j="usize", l="i32", m="u32", n="i128", o="u128", s="i16", t="u16", u="()", v="...", x="i64", y="u64", z="!", p="_")

    def __init__(self, symbol):
        self.s, self.i = symbol, 2

    def take(self, c):
        if self.s[self.i:self.i + 1] != c:
            return False
        self.i += 1
        return True

    def number(self):
        end = self.s.index("_", self.i)
        digits, self.i = self.s[self.i:end], end + 1
        n = 0
        for c in digits:
            n = n * 62 + "0123456789abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ".index(c)
        return n + 1 if digits else 0

    def disambiguator(self, tag="s"):
        return self.number() + 1 if self.take(tag) else 0

    def identifier(self):
        d = self.disambiguator()
        self.take("u")
        m = re.compile(r"0|[1-9]\d*").match(self.s, self.i)
        self.i = m.end()
        self.take("_")
        text, self.i = self.s[self.i:self.i + int(m[0])], self.i + int(m[0])
        return d, text

    def back(self, read):
        at = self.number() + 2
        here, self.i = self.i, at
        value, self.i = read(), here
        return value

    def path(self):
        c, self.i = self.s[self.i], self.i + 1
        if c == "C":
            return self.identifier()[1]
        if c == "N":
            space, self.i = self.s[self.i], self.i + 1
            p = self.path()
            d, text = self.identifier()
            if space.isupper():
                text = "{%s#%d}" % (text or {"C": "closure", "S": "shim"}.get(space, space), d)
            return p + "::" + text
        if c in "MX":
            self.disambiguator()
            self.path()
            t = self.type()
            return t if c == "M" else f"<{t} as {self.path()}>"
        if c == "Y":
            t = self.type()
            return f"<{t} as {self.path()}>"
        if c == "I":
            p = self.path()
            while not self.take("E"):
                self.argument()
            return p
        if c == "B":
            return self.back(self.path)
        raise ValueError(self.s)

    def argument(self):
        if self.take("L"):
            self.number()
        elif self.take("K"):
            self.constant()
        else:
            self.type()

    def constant(self):
        if self.take("B"):
            return self.back(self.constant)
        if self.take("p"):
            return "_"
        self.type()
        end = self.s.index("_", self.i)
        text, self.i = self.s[self.i:end], end + 1
        return text

    def type(self):
        c, self.i = self.s[self.i], self.i + 1
        if c in self.BASIC:
            return self.BASIC[c]
        if c in "RQ":
            if self.take("L"):
                self.number()
            return "&" + self.type()
        if c in "PO":
            return "*" + self.type()
        if c == "A":
            t = self.type()
            self.constant()
            return f"[{t}]"
        if c == "S":
            return f"[{self.type()}]"
        if c == "T":
            out = []
            while not self.take("E"):
                out.append(self.type())
            return "(" + ", ".join(out) + ")"
        if c == "F":
            self.disambiguator("G")
            self.take("U")
            if self.take("K") and not self.take("C"):
                self.identifier()
            while not self.take("E"):
                self.type()
            self.type()
            return "fn"
        if c == "D":
            self.disambiguator("G")
            out = []
            while not self.take("E"):
                out.append(self.path())
                while self.take("p"):
                    self.identifier()
                    self.type()
            if self.take("L"):
                self.number()
            return "dyn " + " + ".join(out)
        if c == "B":
            return self.back(self.type)
        self.i -= 1
        return self.path()


def demangled(symbol):
    """The path of a function, the same for each closure of a function and for each instance of a generic one."""
    return re.sub(r"\{closure#\d+\}", "{closure}", Name(symbol).path().replace("dartforge_runtime::", "")) if symbol.startswith("_R") else symbol


def system(target):
    target = target or subprocess.run(["rustc", "-vV"], capture_output=True, text=True, check=True).stdout.split("host: ")[1].split()[0]
    return next(s for s, part in zip(SYSTEMS, ("apple", "linux", "windows", "wasm")) if part in target)


def indirect_calls(text):
    rows = {}
    for line in text.splitlines():
        if line and line[0] != "#":
            name, *counts, effects, reason = line.split("\t")
            kinds = KINDS if effects == "all" else tuple(effects.replace("-", "").split())
            assert len(counts) == 4 and any(map(int, counts)) and set(kinds) <= set(KINDS) and reason and name not in rows, line
            rows[name] = (dict(zip(SYSTEMS, map(int, counts))), kinds)
    return rows


class Runtime:
    """The functions of the IR, what each mentions and the calls of unknown addresses."""

    def __init__(self, path):
        self.lines, constants, name = {}, {}, None
        with open(path, encoding="utf-8", errors="replace") as text:
            for line in text:
                if name is not None:
                    if line.startswith("}"):
                        name = None
                    else:
                        self.lines[name].append(line)
                elif m := DEFINE.match(line):
                    name = m[1].strip('"')
                    self.lines[name] = []
                elif m := re.match("@" + NAME + " = ", line):
                    constants[m[1].strip('"')] = {x.strip('"') for x in MENTION.findall(line[m.end():])}
        self.edges, self.indirect = {}, collections.Counter()
        for name, lines in self.lines.items():
            found = set()
            for line in lines:
                found |= {x.strip('"') for x in MENTION.findall(line)}
                if (m := CALL.search(line)) and m[1][0] == "%":
                    self.indirect[name] += 1
            todo, seen = list(found), set()
            while todo:
                x = todo.pop()
                if x not in seen:
                    seen.add(x)
                    todo += constants.get(x, ())
            self.edges[name] = {x for x in seen if x in self.lines}

    def who_reaches(self, sinks):
        """Every function with a path to one of `sinks`, with the next step of a shortest one."""
        back = collections.defaultdict(set)
        for a, bs in self.edges.items():
            for b in bs:
                back[b].add(a)
        step = dict.fromkeys(sinks)
        todo = collections.deque(sorted(step))
        while todo:
            b = todo.popleft()
            for a in sorted(back[b]):
                if a not in step:
                    step[a] = b
                    todo.append(a)
        return step


def path(step, name):
    names = [name]
    while step[names[-1]] is not None:
        names.append(step[names[-1]])
    out = []
    for n in map(demangled, names):
        if not out or out[-1] != n:
            out.append(n)
    return " > ".join(out)


def table(text):
    rows = (line.split("\t") for line in text.splitlines() if line and line[0] != "#")
    return {r[0]: [r[1] == "1", r[2] == "1", r[3] == "1"] for r in rows}


def read_only(text):
    """The declarations that promise to write nothing."""
    found = re.findall(r'"declare [^"]*?@(dartforge_\w+)\([^"]*?\)([^"]*memory\([^"]*)"', text)
    return {name for name, rest in found if "write" not in rest}


class Stores:
    """Which functions store through an address made from an integer (a handle is one)."""

    def __init__(self, runtime):
        self.r = runtime
        self.definitions = {}
        # What each function does with its parameters, by position, until nothing changes.
        self.through, self.direct = collections.defaultdict(set), set()
        self.calls = collections.defaultdict(list)
        self.stores = collections.defaultdict(list)
        for name, lines in runtime.lines.items():
            d = self.definitions[name] = {}
            for line in lines:
                if m := re.match(r"\s+(%\S+) = (.*)", line):
                    d[m[1]] = m[2]
        for name, lines in runtime.lines.items():
            for line in lines:
                t = line.strip()
                m = (re.match(r"store .*?, ptr ([%@][^,\s]+)", t)
                     or re.search(r"\b(?:atomicrmw|cmpxchg)\b.*? ptr ([%@][^,\s]+)", t)
                     or re.search(r"@llvm\.mem(?:cpy|move|set)\S*\(ptr [^%@]*([%@][^,\s]+)", t))
                if m:
                    self.stores[name].append(self.bases(name, m[1]))
                elif (c := CALL.search(line)) and c[1][1:].strip('"') in runtime.lines:
                    args, depth, start = [], 0, c.end()
                    for i in range(c.end(), len(line)):
                        ch = line[i]
                        depth += (ch in "([{<") - (ch in ")]}>")
                        if (ch == "," and depth == 0) or depth < 0:
                            args.append(line[start:i])
                            start = i + 1
                        if depth < 0:
                            break
                    pointers = [(k, self.bases(name, m[1])) for k, a in enumerate(args)
                                if a.lstrip().startswith("ptr") and (m := re.search(r"(%[\w.$]+)$", a.strip()))]
                    self.calls[name].append((c[1][1:].strip('"'), pointers))
        changed = True
        for name, all_bases in self.stores.items():
            for b in all_bases:
                self.note(name, b)
        while changed:
            changed = False
            for name, calls in self.calls.items():
                for callee, pointers in calls:
                    for k, b in pointers:
                        if k in self.through[callee] and self.note(name, b):
                            changed = True

    def note(self, name, bases):
        before = (name in self.direct, len(self.through[name]))
        if "handle" in bases:
            self.direct.add(name)
        self.through[name] |= {b for b in bases if isinstance(b, int)}
        return before != (name in self.direct, len(self.through[name]))

    def bases(self, name, value):
        """`handle`, the position of a parameter, or nothing for what is the function's own."""
        out, todo, seen, d = set(), [value], set(), self.definitions[name]
        while todo:
            v = todo.pop()
            if v in seen or not v.startswith("%"):
                continue
            seen.add(v)
            text = d.get(v)
            if text is None:
                if re.fullmatch(r"%\d+", v):
                    out.add(int(v[1:]))
            elif text.startswith("inttoptr"):
                out.add("handle")
            elif text.startswith("getelementptr"):
                todo += re.findall(r"ptr (%[^,\s]+)", text)[:1]
            elif text.startswith("phi"):
                todo += [x.strip() for x in re.findall(r"\[ ([^,]+),", text)]
            elif text.startswith("select"):
                todo += re.findall(r"ptr (%[^,\s]+)", text)
        return out


def check(runtime, stores, rows, promises, calls, where):
    """The errors, one per line."""
    errors, sinks = [], {k: set() for k in KINDS}
    for name in runtime.lines:
        d = demangled(name)
        if d == "heap::check_collection_allowed":
            sinks["collects"].add(name)
        elif d == "abi::set_exception":
            sinks["throws"].add(name)
    for k in ("collects", "throws"):
        if not sinks[k]:
            errors.append(f"the function that {k} changed its name: write it again here")
    # Two instances of a generic function are one; two closures of a function are two.
    bodies = collections.defaultdict(dict)
    for symbol, n in runtime.indirect.items():
        exact = Name(symbol).path() if symbol.startswith("_R") else symbol
        d = demangled(symbol)
        bodies[d][exact] = max(n, bodies[d].get(exact, 0))
        for k in calls[d][1] if d in calls else KINDS:
            sinks[k].add(symbol)
    for d in sorted(set(bodies) | set(calls)):
        found, expected = sum(bodies[d].values()) if d in bodies else 0, calls[d][0][where] if d in calls else 0
        if found != expected:
            errors.append(f"{d}: {found} calls of an address from memory or a parameter on {where}, {expected} in {CALLS}: say there what they may do and why")
    for i, k in enumerate(KINDS):
        step = runtime.who_reaches(sinks[k])
        errors += [f"{name}: {k} is 0 in the table and the runtime gets there: {path(step, name)}"
                   for name in sorted(rows) if name in step and not rows[name][i]]
    step = runtime.who_reaches(stores.direct)
    for name in sorted(promises & set(step)):
        allowed = {w[1] for w in WRITES if w[0] == name}
        seen, todo = {name}, [name]
        while todo:
            for x in stores.r.edges[todo.pop()]:
                if x not in seen:
                    seen.add(x)
                    todo.append(x)
        writers = {demangled(x) for x in seen & stores.direct}
        errors += [f"{name}: declared without writes and it gets to one: {d}" for d in sorted(writers - allowed)]
        errors += [f"{name}: {d} no longer writes, take it out of WRITES" for d in sorted(allowed - writers)]
    return errors


def build(target, out):
    """The IR of the runtime for a target: without optimization and with it."""
    read = []
    # Without optimization every function is there; with it, an address has one name.
    for level in "03":
        ir = os.path.join(out, f"runtime-{target or 'host'}-{level}.ll")
        command = ["cargo", "rustc", "--locked", "--lib", "-p", "dartforge-runtime", *(["--target", target] if target else []), "--",
                   f"--emit=llvm-ir={ir}", f"-Copt-level={level}", "-Cdebuginfo=0", "-Ccodegen-units=1", "-Cdebug-assertions=off",
                   "-Coverflow-checks=off", "-Csymbol-mangling-version=v0"]
        environment = {**os.environ, "CARGO_INCREMENTAL": "0"}
        if target and target.startswith("wasm32"):
            environment["RUSTFLAGS"] = "-Ctarget-feature=+simd128,+tail-call,+extended-const"  # emit_native/build.rs
        subprocess.run(command, cwd=ROOT, check=True, env=environment)
        read.append(Runtime(ir))
    return read[0], Stores(read[1])


def main():
    p = argparse.ArgumentParser()
    p.add_argument("--target", action="append", default=[])
    p.add_argument("--keep")
    p.add_argument("--seeded", action="store_true")
    a = p.parse_args()
    with open(os.path.join(ROOT, "crates/runtime/effects.tsv"), encoding="utf-8") as f:
        rows = table(f.read())
    with open(os.path.join(ROOT, "crates/emit_native/src/llvm/externs.rs"), encoding="utf-8") as f:
        promises = read_only(f.read())
    with open(os.path.join(ROOT, CALLS), encoding="utf-8") as f:
        calls = indirect_calls(f.read())
    failed, left = False, {n for n, r in rows.items() if not all(r)}
    for target in [None, *a.target]:
        with tempfile.TemporaryDirectory() as temporary:
            out = os.path.abspath(a.keep or temporary)
            os.makedirs(out, exist_ok=True)
            runtime, stores = build(target, out)
        here = {n: r for n, r in rows.items() if n in runtime.lines}
        left -= set(here)
        where = system(target)
        errors = check(runtime, stores, here, promises, calls, where)
        print("\n".join(errors))
        marks = [sum(not r[i] for r in here.values()) for i in range(3)]
        print(f"effects, {target or 'this machine'}: {len(here)} functions; marked 0: {marks[0]} collects, {marks[1]} throws, "
              f"{marks[2]} runs_dart; {len(promises)} without writes; {len(errors)} errors")
        failed |= bool(errors)
        if a.seeded:
            failed |= not seeded(runtime, stores, here, promises, calls, where, errors)
    print(f"{len(left)} rows with a mark 0 and without the function in any of these targets, not checked:", *sorted(left))
    return 1 if failed else 0


def seeded(runtime, stores, rows, promises, calls, where, known):
    """Is each planted mistake found?"""
    every = True
    for name, i in (("dartforge_string_concat", 0), ("dartforge_rti_as_with_context", 1), ("dartforge_closure_entry", 2), ("dartforge_string_hash", None)):
        bad = {n: list(r) for n, r in rows.items()}
        if i is not None:
            bad[name][i] = False
        found = [e for e in check(runtime, stores, bad, promises | ({name} if i is None else set()), calls, where) if e not in known]
        print(f"seeded: {name}, {KINDS[i] if i is not None else 'writes'}:", "found" if found else "NOT FOUND", *found[:1])
        every &= bool(found)
    # A new call in a known function, and a row that matches nothing.
    row = "heap::Heap::drain_arc"
    for title, bad in (("a new call of an address", {**calls, row: ({where: calls[row][0][where] - 1}, calls[row][1])}),
                       ("a function without a row", {n: c for n, c in calls.items() if n != row}),
                       ("a row without a function", {**calls, "heap::gone": ({where: 1}, ())})):
        found = [e for e in check(runtime, stores, rows, promises, bad, where) if e not in known]
        print(f"seeded: {title}:", "found" if found else "NOT FOUND", *found[:1])
        every &= bool(found)
    return every


if __name__ == "__main__":
    sys.exit(main())
