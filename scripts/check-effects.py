#!/usr/bin/env python3
"""Is `crates/runtime/effects.tsv` true? The proof is the call graph of the runtime.

The passes and the HIR verifier read the same table, so a wrong line there deceives
both, and a program only shows it if it goes through that function in that state.
Here the LLVM IR of the runtime says what each function can reach:

  collects    the collector (`heap::check_collection_allowed`, which every
              collection calls first)
  throws      the record of a pending exception (`exceptions::set_exception`)
  runs_dart   a call of generated code (`dart_v*`, `dart_r*_invoke`, `dart_apply` and the indirect
              calls of SITES that say so)
  writes      for the declarations of `llvm/externs.rs` with `memory(...)` and
              without `write`: a store through an address made from a handle

A mark 0 with a path to the effect is an error, and the path is shown. A mark 1
without a path is allowed: what is not proved counts as "may".

Why no path is missed: an edge is a direct call or any other mention of a function,
also through a constant such as a vtable, so a pointer made in a reachable function is
followed. What is left are pointers that come from memory or from a parameter. Each
function that calls one is in SITES with what it may do and why, and one that is not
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

ALL = KINDS
# The functions that call an address from memory or from a parameter: a pattern of the
# demangled path, the effects, and why.
SITES = [
    (r"abi::dart_(v\d|r\d_invoke|apply)$", ("runs_dart",), "the calls of generated code; each row that reaches them"),
    (r"abi::dartforge_init$", ALL, "runs the initialization of the program"),
    (r"abi::dartforge_publish_generation$", ALL, "runs the registration of a new generation"),
    (r"abi::(serve_safepoints|remove_live_isolate|unmark_main_isolate)$", ALL, "an action another thread asked for"),
    (r"abi::dartforge_api_post_cobject$", (), "the finalizer of external bytes, which may not call Dart"),
    (r"abi::dartforge_api_new_native_port$", (), "the handler of a port, in a thread of its own"),
    (r"abi::dartforge_register_tables?$", (), "a generated function that returns the address of a constant"),
    (r"abi::re_match$", (), "a matcher of this crate, which reads a text"),
    (r"abi::allocate_attachment$", ("collects",), "`recompile`, which allocates the object of a regular expression"),
    (r"abi::post$", (), "what `open_native_port` stored: each of its callers hands the message to another thread"),
    (r"abi::fsevents::", (), "CoreServices, found with `dlsym`"),
    (r"abi::io_windows::(issue_accept|finish_accept|start_connect|issue_disconnect)$", (), "a function of Winsock, found with `WSAIoctl`"),
    (r"heap::Heap::(drain_arc|sync_arc|arc_settle|run_collection|shutdown_finalizers)$", (),
     "a native finalizer, which as in the VM may not touch the heap nor call Dart"),
    (r"heap::Heap::(prompt_die|hold_dead_candidates|arc_observe|check_arc)$", (), "a function of this crate, or a generated one that only counts"),
    (r"arc::ArcHeapState::", (), "`prompt_word` or `block_without_refs` of this crate, which read a header"),
    (r"space::ObjectSpace::", (), "a function of this crate that gives back the memory of a block"),
    (r"core::io::error|core::fmt::|drop_glue|alloc::boxed::", (), "the tables of `std`, whose values this crate makes"),
    (r"LocalKey", (), "the first value of a thread local, mentioned by its key"),
    (r"hashbrown::|heap::HeapGraph|heap::Heap::(arc_drain_zeros|ref_positions|visit_\w+)$|heap::visit_frame$|abi::(block_node|fixed_list_node|ring_consume|ring_fill)$",
     (), "an argument `&dyn Fn`, mentioned by the function that makes it"),
    (r"__rust_try$", (), "`catch_unwind`, whose closure is mentioned by the caller"),
]
# What a function with `memory(...)` may still write, and why the generated code cannot
# tell: (function, pattern of the writer, reason).
WRITES = [
    ("dartforge_object_fields", r"abi::dartforge_object_fields$|heap::Heap::|hash::", "the state of the block in its header, which only the collector and the barrier of writes read"),
    ("dartforge_is_subclass", r"abi::dartforge_is_subclass$|hash::|hashbrown::", "the caches of the subclass test"),
]


def demangled(name):
    """The path of a v0 symbol without crate hashes, generic arguments and closures: enough to name a function."""
    if not name.startswith("_R"):
        return "abi::" + name if name.startswith("dartforge_") else name
    parts, i = [], 0
    body = re.sub(r"C(?:s[0-9A-Za-z]+_)", "C", name[2:])
    for m in re.finditer(r"(\d+)_?", body):
        if m.start() < i:
            continue
        n = int(m[1])
        text = body[m.end():m.end() + n]
        if len(text) == n and re.fullmatch(r"[A-Za-z_]\w*", text):
            parts.append(text)
            i = m.end() + n
    return "::".join(p for p in parts if p != "dartforge_runtime")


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
        self.edges, self.indirect = {}, set()
        for name, lines in self.lines.items():
            found = set()
            for line in lines:
                found |= {x.strip('"') for x in MENTION.findall(line)}
                if (m := CALL.search(line)) and m[1][0] == "%":
                    self.indirect.add(name)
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


def check(runtime, stores, rows, promises):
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
    for name in sorted(runtime.indirect):
        d = demangled(name)
        site = next((s for s in SITES if re.search(s[0], d)), None)
        if site is None:
            errors.append(f"{d} calls an address that the graph does not know: add it to SITES ({name})")
        for k in site[1] if site else ALL:
            sinks[k].add(name)
    for i, k in enumerate(KINDS):
        step = runtime.who_reaches(sinks[k])
        errors += [f"{name}: {k} is 0 in the table and the runtime gets there: {path(step, name)}"
                   for name in sorted(rows) if name in step and not rows[name][i]]
    step = runtime.who_reaches(stores.direct)
    for name in sorted(promises & set(step)):
        allowed = [re.compile(w[1]) for w in WRITES if w[0] == name]
        seen, todo = {name}, [name]
        while todo:
            for x in stores.r.edges[todo.pop()]:
                if x not in seen:
                    seen.add(x)
                    todo.append(x)
        for x in sorted(seen & stores.direct):
            if not any(a.search(demangled(x)) for a in allowed):
                errors.append(f"{name}: declared without writes and it gets to one: {demangled(x)}")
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
    failed, left = False, {n for n, r in rows.items() if not all(r)}
    for target in [None, *a.target]:
        with tempfile.TemporaryDirectory() as temporary:
            out = os.path.abspath(a.keep or temporary)
            os.makedirs(out, exist_ok=True)
            runtime, stores = build(target, out)
        here = {n: r for n, r in rows.items() if n in runtime.lines}
        left -= set(here)
        errors = check(runtime, stores, here, promises)
        print("\n".join(errors))
        marks = [sum(not r[i] for r in here.values()) for i in range(3)]
        print(f"effects, {target or 'this machine'}: {len(here)} functions; marked 0: {marks[0]} collects, {marks[1]} throws, "
              f"{marks[2]} runs_dart; {len(promises)} without writes; {len(errors)} errors")
        failed |= bool(errors)
        if a.seeded:
            failed |= not seeded(runtime, stores, here, promises, errors)
    print(f"{len(left)} rows with a mark 0 and without the function in any of these targets, not checked:", *sorted(left))
    return 1 if failed else 0


def seeded(runtime, stores, rows, promises, known):
    """Is each planted mistake found?"""
    every = True
    for name, i in (("dartforge_string_concat", 0), ("dartforge_rti_as", 1), ("dartforge_closure_entry", 2), ("dartforge_string_hash", None)):
        bad = {n: list(r) for n, r in rows.items()}
        if i is not None:
            bad[name][i] = False
        found = [e for e in check(runtime, stores, bad, promises | ({name} if i is None else set())) if e not in known]
        print(f"seeded: {name}, {KINDS[i] if i is not None else 'writes'}:", "found" if found else "NOT FOUND", *found[:1])
        every &= bool(found)
    return every


if __name__ == "__main__":
    sys.exit(main())
