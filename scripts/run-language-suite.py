#!/usr/bin/env python3
"""Runs the Dart SDK's tests/language suite on the VM, DDC, dart2js, dart2wasm or DartForge
(JS, WebAssembly or native AOT).

The suite is the one of a Dart SDK source checkout at a tag (3.6.2 by
default), extracted into a work directory with `setup`; the programs are the
`*_test.dart` files without static-error expectations (no `//#` multitest
markers, `// [analyzer]`, `// [cfe]` or `// [web]` annotations), outside
`vm/`, that import no `dart:io`, `dart:isolate`, `dart:mirrors`, `dart:ffi`,
`dart:html`, `dart:js` or private `dart:_` library.

Next to list.txt, `setup` writes list-language-multi.txt (the programs of the `//#`
multitests, split as the SDK's test runner does), -static.txt (static-error
expectations), -platform.txt (imports of the libraries above) and -vm.txt
(`vm/`: their VM options only tune its compiler and heap, so most run anywhere), and
with `--suites language,corelib,lib,web` the same lists for each suite
(list-corelib.txt, list-corelib-multi.txt…); `setup --lists-only` rewrites them.

`kernel` runs `dart compile kernel` and `static` DartForge's front end over any of
the lists (`--list`), and compares only the static errors: the program the CFE
refuses must be refused, the one it accepts must be accepted. The errors
(file, line, column, message) stay in the results; the number of programs whose
error lines are the same is printed apart and is not a failure; `report` lists
the lines that only one of them has.

A compiler that ends with a message that is not about the program (a file
missing on the machine) gave no answer: `report` counts it apart, and when 100
programs end with the same one the run stops, state `failed`, exit 3.

usage:
  run-language-suite.py setup --checkout DIR [--tag 3.6.2] [--suites A,B] [--meta DIR] [--collection DIR]
  run-language-suite.py setup --packages-only [--checkout DIR] [--tag 3.6.2] [--meta DIR] [--collection DIR]
  run-language-suite.py vm|dartaot|ddc|dart2js|dart2wasm|forge|jsprod|wasm|native|jit|kernel|static [--jobs N] [--out NAME]
        [--list FILE] [--ref NAME] [--alt NAME] [--js-level -O0..-O4]
        [--stack-trace none|symbolic] [--limit N] [--timeout SECONDS]
        [--shard I/N] [--memory-limit GB] [--asserts] [--no-optimize] [--flag=FLAG]... [filter...]
  run-language-suite.py report NAME... [--ref NAME] [--alt NAME]
  run-language-suite.py compare [--forge|--native|--wasm|--dartaot] [--ref NAME] [--alt NAME] OLD NEW
        (by result name: regressions, fixes and the moves between "equal" and
         "rejected by both"; --wasm also accepts dart2wasm's results)

A tool's results go to <work>/results/<name>.json as {test: {code, out, err}};
the other tools compare against the VM's reference (`--ref`, default
`vm.json`; `--alt`, dart2wasm's for `wasm`, default `dart2wasm.json`) and
write <name>.fail.txt. With filters or `--list` only those programs run and
the results merge into an existing <name>.json. Each invocation writes a
<name>.journal.jsonl and <name>.run.json with its selected and completed counts;
the result snapshot is checkpointed every 50 completions. Failures return exit 1,
including VM compile/runtime failures; empty selections and invalid options are errors.
Stdout and stderr tails are retained. Identity hashes are not normalized.
An exit-zero asynchronous test must print `unittest-suite-success` after
requesting completion with `unittest-suite-wait-for-done`, as required by
the SDK test runner. An incomplete test fails without changing its raw status.

`--shard I/N` keeps every N-th program of the selection, from the I-th on: the N
shards cover it once (.github/workflows/language-suite.yml). `report` prints, for
finished results, only the programs that failed: the exit codes of the reference and
of the tool, the first line of the output that differs and the start of the error.
The differences with a reason in scripts/language-suite-known.txt are counted apart
and listed after the others, by name, while the rule of the file still holds.

`--limit N` runs at most N of the selected programs that `--out` does not have
yet, merges them and prints the counts over everything selected and present
(`--limit 0` only recounts): a long run is split into short batches by repeating
the same command until it stops printing `N remaining`. The run is `complete` only
when nothing remains. `--timeout` is the limit of the program's run (default 30 s).
`--memory-limit` is that of the memory the compiler or the program holds with its
descendants (default 4 GB). Programs ended by a limit are counted apart from the
failures and from each other, for the reference too: they still make the exit code 1.

`--asserts` runs the VM, dart2js, jsprod, dart2wasm, dartaot, native and jit with asserts
on; `vm --asserts --out vm-asserts` is the reference of the profiles that keep
them (`native --no-optimize`, the development profile of `dartforge aot`, and
`forge`, whose reference DDC always has them on). `--flag=FLAG` adds a flag to the
DartForge compiler. The flags and the DARTFORGE_* variables of the environment
are part of the recorded profile of the DartForge tools, so different modes never merge.

`jsprod` runs the separate production compiler (`JSPROD`, default
target/release/dartforge-jsprod), using its own SDK and checks enabled. Both
`jsprod` and `dart2js` use `--js-level` (default -O2). -O3 and -O4 remove
checks, so there only a dart2js reference of the same level is meaningful. A successful result equal to dart2js, but different from the VM,
is counted separately. A shared runtime failure is not accepted by that rule.
`native --stack-trace symbolic` explicitly enables symbolic traces; without
the option the CLI/environment default applies. Record profiles separately.

Packages: the suite's `.dart_tool/package_config.json` has `expect`,
`async_helper` and `tests`, and also `meta` (`pkg/meta`: the three
`type_promotion/closure_runtime*` tests) and `collection`
(`regress/regress14348`), at the versions the 3.6.2 SDK pins (PINNED below:
its `pkg/meta` is meta 1.16.0, and its DEPS `collection_rev` 24b75d85 is
collection 1.19.0). They come from the pub cache
(`$PUB_CACHE/hosted/pub.dev/<name>-<version>`) when it has them, else from the
pub.dev archive (`https://pub.dev/api/archives/<name>-<version>.tar.gz`);
`--meta DIR` and `--collection DIR` copy a package from a directory instead.
`--packages-only` adds the two packages and rewrites the package config
without extracting the suite again. A package's language version is the lower
bound of its pubspec's `sdk:` constraint, as pub writes it.

`jit` runs the program in DartForge's JIT (`dartforge run`, the LLVM ORC JIT
of the same native lowering, built with `--features jit`), with the test's
experiments, counted like `native`.

`dartaot` is the official AOT compiler: `dart compile exe` (with the test's
experiments), then the executable; a reference measurement, counted against
the VM like the DartForge tools.

Experiments: a test's `// SharedOptions=` and `// VMOptions=` lines may ask
for `--enable-experiment=a,b` (`variance`, `wildcard-variables`, `macros`…).
Every tool gets them: the VM (`dart --enable-experiment=…`), DDC, dart2wasm and
DartForge (`--language-version=3.6 --enable-experiment=…`, the per-program
language flags of `compile-js`, `compile-wasm` and `aot`: an experiment only
applies to a library at the tool's current version, and the suite's package
is at 3.6, the 3.6.2 VM's current version). An experiment DartForge does not
know is refused at the command line with a diagnostic that names it, so it
shows as a compile failure (a real, visible gap). No tool gets
`const-functions`, which Dart never released (UNRELEASED): its programs count
by what the CFE and DartForge say without it. The `-Dname=value` of
`// SharedOptions=` also go to every tool. Other VM options (optimization
thresholds) are not passed.

Counting, for every tool other than `vm`, each program is exactly one of:
  - equal: same exit code and same stdout as the VM (`vm.json`);
  - only dart2wasm (`wasm` only): equal to dart2wasm where the web platform
    makes it differ from the VM (cast messages read as the VM's, or the VM's
    output up to an uncaught error with dart2wasm's message);
  - DDC's divergence (`forge` only): DDC (`ddc.json`, `--alt`) differs from
    the VM on the program and the JS dev result departs from the VM the same
    way — DDC's exit code, and DDC's stdout or the first line that differs
    from the VM's at the same place (the closure's JS source after `from:`,
    the JS stack frames and the hashes there come from each one's generated
    code). The web platform, not a bug of ours; it is not a failure;
  - rejected by both: the VM refuses to compile it (exit 254) and DartForge
    refuses it too (compile failure, -1000) — a program with a static error
    the runner did not filter out; it is not a failure;
  - passes where the VM fails: the VM fails one of the test's `Expect` checks
    (255, `Unhandled exception:` then `Expect…`) and DartForge runs the whole
    test (exit 0, empty stderr, the VM's stdout up to its failure) — the 3.6.2
    VM does not implement what the test checks (the subtyping of the
    `variance` experiment); it is not a failure, and the list is printed;
  - failure: anything else (`<name>.fail.txt`), including a program the VM
    refuses and DartForge accepts.
The summary prints the numbers separately.

`native` compiles with `dartforge aot --optimize` (as `dart compile exe`: asserts
off, like the VM run) and runs the executable; a program the VM refuses (254)
that DartForge refuses too counts as rejected by both, as in `wasm`.

`wasm` compiles with `dartforge compile-wasm` (production, as `dart compile
wasm`) and runs the module in `dartforge-wasm-run` (Node through
runtime/wasm/run_node.mjs when it has a `dart:js_interop` companion). Like the
differential's `--wasm` (crates/differential/src/report.rs), a program also
passes when it matches dart2wasm.json where the web platform makes dart2wasm
differ from the VM: equal to dart2wasm (cast messages read as the VM's), or
the VM's output up to an uncaught error with dart2wasm's message; a program the
VM refuses to compile (254) that DartForge refuses too counts apart, as
rejected by both. `dart2wasm`
runs `dart compile wasm` through runtime/wasm/run_dart2wasm.mjs.

Environment: DARTFORGE_LANG_WORK (work directory, default
target/language-suite), DART_SDK (default: `dart` on PATH), NODE (default:
`node` on PATH), FORGE (default target/release/dartforge), WASM_RUN (default
dartforge-wasm-run next to FORGE).
"""
import ctypes, fnmatch, glob, json, os, re, signal, subprocess, sys, tempfile, hashlib, shutil, tarfile, io, time, concurrent.futures as cf

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
HERE = os.environ.get("DARTFORGE_LANG_WORK", os.path.join(ROOT, "target", "language-suite"))
SDK = os.path.join(HERE, "sdk")


def _dart_sdk():
    if os.environ.get("DART_SDK"):
        return os.environ["DART_SDK"]
    dart = shutil.which("dart")
    return os.path.dirname(os.path.dirname(os.path.realpath(dart))) if dart else ""


DART_SDK = _dart_sdk()
DART = os.path.join(DART_SDK, "bin", "dart")
NODE = os.environ.get("NODE") or shutil.which("node") or "node"
FORGE = os.environ.get("FORGE", os.path.join(ROOT, "target", "release", "dartforge"))
JSPROD = os.environ.get("JSPROD", os.path.join(ROOT, "target", "release", "dartforge-jsprod"))
JS_LEVEL = "-O2"
STACK_TRACE = None
ASSERTS = False
OPTIMIZE = True
EXTRA = []
WASM_RUN = os.environ.get("WASM_RUN", os.path.join(os.path.dirname(FORGE), "dartforge-wasm-run"))
WORK = os.path.join(HERE, "work")
RES = os.path.join(HERE, "results")
TIMEOUT = 30
MEMORY_LIMIT = 4.0
OVER_TIME, OVER_MEMORY = -999, -998
LIMIT_NAMES = {OVER_TIME: "timeout", OVER_MEMORY: "over the memory limit"}
EXCLUDED_IMPORTS = ("dart:io", "dart:isolate", "dart:mirrors", "dart:ffi", "dart:_", "dart:html", "dart:js")
STATIC_ERROR_MARKERS = ("//#", "// [analyzer", "// [cfe", "// [web]")
# The packages of the suite: name, directory under the work SDK, and the
# language version when the directory has no pubspec to read it from.
PACKAGES = (
    ("expect", "pkg/expect", "3.0"),
    ("async_helper", "pkg/async_helper", "3.0"),
    ("meta", "pkg/meta", None),
    ("collection", "third_party/pkg/collection", None),
    ("tests", "tests", "3.6"),
)


def pubspec_language_version(directory):
    """The lower bound of the pubspec's `sdk:` constraint as `x.y` (`^3.4.0`,
    `>=2.12.0 <4.0.0`), or None."""
    try:
        text = open(os.path.join(directory, "pubspec.yaml"), encoding="utf-8").read()
    except OSError:
        return None
    m = re.search(r"^\s+sdk:\s*['\"]?(?:\^|>=)\s*(\d+)\.(\d+)", text, re.M)
    return "%s.%s" % (m.group(1), m.group(2)) if m else None


def package_config(sdk):
    """The package config of the work SDK: every package of PACKAGES whose
    directory exists (`expect`, `async_helper` and `tests` keep the language
    versions they always had)."""
    entries = []
    for name, rel, version in PACKAGES:
        directory = os.path.join(sdk, rel)
        if not os.path.isdir(directory):
            continue
        version = version or pubspec_language_version(directory) or "3.0"
        entries.append('{"name":"%s","rootUri":"../%s","packageUri":"lib/","languageVersion":"%s"}'
                       % (name, rel, version))
    return '{"configVersion":2,"packages":[\n' + ",\n".join(entries) + "\n]}\n"

# What Node runs before a program: an uncaught error ends it as in the VM.
UNCAUGHT = """process.on('uncaughtException', (e) => {
  console.error('Unhandled exception:\\n' + e);
  process.exit(255);
});
"""

MAIN_MJS = """import {{ {exp} as m }} from './{mod}.js';
m.main();
"""


# Experiments that Dart gave up before a release. No tool gets their option: the front end of
# 3.6.2 knows the name, but no release has the feature, so what counts is the language without it.
UNRELEASED = {"const-functions"}


def experiments(test):
    """The `--enable-experiment=` names the test asks for in its
    `// SharedOptions=` and `// VMOptions=` lines, in order, without UNRELEASED."""
    names = []
    try:
        text = open(os.path.join(SDK, test), encoding="utf-8", errors="replace").read()
    except OSError:
        return names
    for line in text.splitlines():
        line = line.strip()
        for key in ("// SharedOptions=", "// VMOptions="):
            if line.startswith(key):
                for opt in line[len(key):].split():
                    if opt.startswith("--enable-experiment="):
                        for n in opt[len("--enable-experiment="):].split(","):
                            if n and n not in names and n not in UNRELEASED:
                                names.append(n)
    return names


def defines(test):
    """The `-Dname=value` of the test's `// SharedOptions=` lines, in order."""
    try:
        text = open(os.path.join(SDK, test), encoding="utf-8", errors="replace").read()
    except OSError:
        return []
    return [o for line in text.splitlines() if line.strip().startswith("// SharedOptions=")
            for o in line.strip()[len("// SharedOptions="):].split() if o.startswith("-D")]


def experiment_flags(test):
    names = experiments(test)
    return (["--enable-experiment=" + ",".join(names)] if names else []) + defines(test)


def forge_experiment_flags(test):
    """DartForge's flags for the test's experiments. An experiment only
    applies to a library whose default version is the tool's current one, and
    the suite's package is at 3.6, the current version of the 3.6.2 VM it is
    compared against: DartForge (current 3.13) gets `--language-version=3.6`
    with them, so the experiments apply as in the VM."""
    flags = experiment_flags(test)
    return (["--language-version=3.6"] if experiments(test) else []) + flags + EXTRA


def assert_flags():
    return ["--enable-asserts"] if ASSERTS else []


class Tree:
    """A started process and its descendants: the memory they hold (what the system charges
    them, compressed pages included) and their end. They stay in the group of this script."""

    def __init__(self, process):
        self.root = process
        self.job = None
        if sys.platform == "win32":
            self.system = ctypes.WinDLL("kernel32", use_last_error=True)
            self.system.CreateJobObjectW.restype = ctypes.c_void_p
            self.job = ctypes.c_void_p(self.system.CreateJobObjectW(None, None))
            self.system.AssignProcessToJobObject(self.job, ctypes.c_void_p(int(process._handle)))
        elif sys.platform == "darwin":
            self.system = ctypes.CDLL("/usr/lib/libproc.dylib", use_errno=True)

    def pids(self):
        found, todo = [], [self.root.pid]
        while todo:
            pid = todo.pop()
            found.append(pid)
            if sys.platform == "darwin":
                children = (ctypes.c_int * 256)()
                n = self.system.proc_listchildpids(pid, children, ctypes.sizeof(children))
                todo += children[:max(n, 0)]
            else:
                for path in glob.glob("/proc/%d/task/*/children" % pid):
                    try:
                        with open(path) as f:
                            todo += map(int, f.read().split())
                    except OSError:
                        pass
        return found

    def memory(self):
        """Bytes; on Windows, the most the processes committed together so far."""
        if self.job:
            info = (ctypes.c_uint64 * 18)()  # JOBOBJECT_EXTENDED_LIMIT_INFORMATION
            self.system.QueryInformationJobObject(self.job, 9, info, ctypes.sizeof(info), None)
            return info[17]
        total = 0
        for pid in self.pids():
            if sys.platform == "darwin":
                info = (ctypes.c_uint64 * 12)()  # rusage_info_v0: ri_phys_footprint
                if self.system.proc_pid_rusage(pid, 0, info) == 0:
                    total += info[9]
            else:
                try:
                    with open("/proc/%d/status" % pid) as f:
                        total += 1024 * sum(int(x) for x in re.findall(r"^(?:VmRSS|VmSwap):\s*(\d+)", f.read(), re.M))
                except OSError:
                    pass
        return total

    def kill(self):
        if self.job:
            self.system.TerminateJobObject(self.job, 1)
        else:
            for pid in self.pids():
                try:
                    os.kill(pid, signal.SIGKILL)
                except ProcessLookupError:
                    pass
        self.root.wait()

    def close(self):
        if self.job:
            self.system.CloseHandle(self.job)


def run(cmd, cwd, timeout=None):
    """Exit code, stdout and stderr; OVER_TIME or OVER_MEMORY for a process this script
    ended because it passed a limit. The time in which the script itself was suspended
    does not count."""
    with tempfile.TemporaryFile() as out, tempfile.TemporaryFile() as err:
        process = subprocess.Popen(cmd, cwd=cwd, stdin=subprocess.DEVNULL, stdout=out, stderr=err)
        tree, spent, before, ended = Tree(process), 0.0, time.monotonic(), None
        try:
            while ended is None:
                try:
                    process.wait(0.1)
                    break
                except subprocess.TimeoutExpired:
                    now = time.monotonic()
                    spent, before = spent + min(now - before, 1.0), now
                if tree.memory() > MEMORY_LIMIT * 1e9:
                    ended = OVER_MEMORY
                elif spent > (timeout or TIMEOUT):
                    ended = OVER_TIME
        finally:
            if process.poll() is None:
                tree.kill()
            tree.close()
        if ended is not None:
            return ended, "", LIMIT_NAMES[ended]
        # The Windows runs (`vm-win*.json`) are compared with `\n` endings.
        def text(f):
            f.seek(0)
            return f.read().decode("utf-8", "replace").replace("\r\n", "\n")
        return process.returncode, text(out), text(err)


def limit_reached(r):
    """The limit that ended the compiler or the program (OVER_TIME, OVER_MEMORY), or None."""
    code = r.get("compile_code", r["code"])
    return code if code in LIMIT_NAMES else None


def clip(text):
    """The start and the end of an error: the message comes before a long stack trace, and
    after the line of the source that Node prints, the whole program when it is minified."""
    text = "\n".join(line if len(line) <= 600 else line[:200] + " [...] " + line[-200:] for line in text.split("\n"))
    return text if len(text) <= 4000 else text[:2000] + "\n[...]\n" + text[-2000:]


def compile_failure(code, out, err):
    """Retain the actual compiler status, including crashes and timeouts."""
    return {"code": -1000, "compile_code": code, "out": "",
            "err": clip("[compile] %d " % code + out + err)}


# The host of both production compilers: `self` is the global object, as in a page
# or in d8, and a deferred part is a script evaluated in the global scope.
JS_PRELUDE = """const fs = require('fs'), path = require('path'), vm = require('vm');
globalThis.self = globalThis;
self.scheduleImmediate = (f) => { Promise.resolve().then(f); };
self.dartDeferredLibraryLoader = (uri, success, error) => {
  try {
    const file = path.join(__dirname, path.basename(String(uri)));
    vm.runInThisContext(fs.readFileSync(file, 'utf8'), { filename: file });
  } catch (e) {
    error(e);
    return;
  }
  success();
};
// dart2js finds its parts next to `document.currentScript`, read while it loads.
globalThis.document = { currentScript: { src: 'file://' + __dirname + '/main.js' } };
require('./main.js');
delete globalThis.document;
"""


def production_js(test, official=False):
    """Compile and run both production backends under the same Node host."""
    d = work_dir("dart2js" if official else "jsprod", test)
    js = os.path.join(d, "main.js")
    packages = os.path.join(SDK, ".dart_tool/package_config.json")
    if official:
        cmd = [DART, "compile", "js", JS_LEVEL, "--packages=" + packages]
        cmd += assert_flags() + experiment_flags(test) + [test, "-o", js]
    else:
        cmd = [JSPROD, test, "-o", js, JS_LEVEL, "--own-sdk", "--sdk",
               os.path.join(DART_SDK, "lib"), "--packages", packages]
        cmd += assert_flags() + forge_experiment_flags(test)
    c, o, e = run(cmd, SDK, 300)
    if c != 0 or not os.path.exists(js):
        return compile_failure(c, o, e)
    # CJS keeps browser shims out of generated source and supports async tests.
    with open(os.path.join(d, "run.cjs"), "w", encoding="utf-8") as f:
        f.write(UNCAUGHT + JS_PRELUDE)
    c, o, e = run([NODE, "run.cjs"], d)
    return {"code": c, "out": o, "err": clip(e)}


def dart2js(test):
    return production_js(test, official=True)


def jsprod(test):
    return production_js(test)


def exported_name(js):
    for line in js.splitlines():
        if line.startswith("export {"):
            inner = line[len("export {"):].rstrip(";").rstrip("}").strip()
            first = inner.split(",")[0].strip()
            return first.split(" as ")[1].strip() if " as " in first else first
    return None


def work_dir(tool, test):
    d = os.path.join(WORK, tool, hashlib.md5(test.encode()).hexdigest()[:12])
    shutil.rmtree(d, ignore_errors=True)
    os.makedirs(d)
    return d


def vm(test):
    c, o, e = run([DART] + assert_flags() + experiment_flags(test) + ["--packages=" + os.path.join(SDK, ".dart_tool/package_config.json"), test], SDK)
    return {"code": c, "out": o, "err": clip(e)}


def dartaot(test):
    # The official AOT compiler, as the Windows measurement's runner does it.
    d = work_dir("dartaot", test)
    exe = os.path.join(d, "main.exe")
    c, o, e = run([DART, "compile", "exe"] + assert_flags() + experiment_flags(test)
                  + ["--packages=" + os.path.join(SDK, ".dart_tool/package_config.json"), test, "-o", exe], SDK, 300)
    if c != 0 or not os.path.exists(exe):
        return compile_failure(c, o, e)
    c, o, e = run([exe], d)
    return {"code": c, "out": o, "err": clip(e)}


def run_module(d):
    """`main.mjs` of `d` in Node, after UNCAUGHT."""
    open(os.path.join(d, "uncaught.cjs"), "w").write(UNCAUGHT)
    return run([NODE, "-r", "./uncaught.cjs", "main.mjs"], d)


def forge(test):
    d = work_dir("forge", test)
    c, o, e = run([FORGE, "compile-js", test, "-o", d, "--packages", os.path.join(SDK, ".dart_tool/package_config.json")] + forge_experiment_flags(test), SDK, 120)
    if c != 0 or not os.path.exists(os.path.join(d, "main.mjs")):
        return compile_failure(c, o, e)
    c, o, e = run_module(d)
    return {"code": c, "out": o, "err": clip(e)}


def wasm(test):
    d = work_dir("wasm", test)
    module = os.path.join(d, "main.wasm")
    c, o, e = run([FORGE, "compile-wasm", test, "-o", module, "--packages", os.path.join(SDK, ".dart_tool/package_config.json")] + forge_experiment_flags(test), SDK, 300)
    if c != 0 or not os.path.exists(module):
        return compile_failure(c, o, e)
    if os.path.exists(os.path.join(d, "main.mjs")):
        c, o, e = run([NODE, os.path.join(ROOT, "runtime", "wasm", "run_node.mjs"), module], d)
    else:
        c, o, e = run([WASM_RUN, module], d)
    return {"code": c, "out": o, "err": clip(e)}


def jit(test):
    # `dartforge run`: the native lowering in the JIT, as `dart run` (asserts off,
    # like the VM run of vm.json, unless `--asserts`).
    # Loading LLVM and generating the code happen in this process.
    c, o, e = run([FORGE, "run"] + assert_flags() + ["--packages", os.path.join(SDK, ".dart_tool/package_config.json")]
                  + forge_experiment_flags(test) + [test], SDK, 300)
    return {"code": c, "out": o, "err": clip(e)}


def native(test):
    # As `dart compile exe`: asserts off, like the VM run of vm.json.
    d = work_dir("native", test)
    exe = os.path.join(d, "main.exe" if sys.platform == "win32" else "main")
    flags = ["--stack-trace", STACK_TRACE] if STACK_TRACE is not None else []
    flags += (["--optimize"] if OPTIMIZE else []) + (assert_flags() if OPTIMIZE else [])
    c, o, e = run([FORGE, "aot", test, exe, "--packages", os.path.join(SDK, ".dart_tool/package_config.json")] + flags + forge_experiment_flags(test), SDK, 300)
    if c != 0 or not os.path.exists(exe):
        return compile_failure(c, o, e)
    c, o, e = run([exe], d)
    return {"code": c, "out": o, "err": clip(e)}


ERROR_LINE = re.compile(r"^(?:error: )?(.+?\.dart):(\d+):(\d+): Error: (.*)$", re.M)


def static_errors(text, cwd):
    """The errors of the CFE's or DartForge's stderr as [file, line, column,
    message], files relative to the work SDK."""
    root = os.path.realpath(SDK) + os.sep
    found = []
    for name, line, column, message in ERROR_LINE.findall(text):
        path = os.path.realpath(os.path.join(cwd, name.replace("file://", "")))
        found.append([path[len(root):] if path.startswith(root) else name, int(line), int(column), message])
    return found


def check(cmd, output):
    c, o, e = run(cmd, SDK, 120)
    if os.path.exists(output):
        shutil.rmtree(output) if os.path.isdir(output) else os.remove(output)
    return {"code": c, "out": "", "errors": static_errors(o + "\n" + e, SDK), "err": clip(o + e)}


def kernel(test):
    """The oracle of the static errors: `dart compile kernel` (the CFE)."""
    output = os.path.join(work_dir("kernel", test), "main.dill")
    return check([DART, "compile", "kernel"] + experiment_flags(test)
                 + ["--packages=" + os.path.join(SDK, ".dart_tool/package_config.json"), test, "-o", output], output)


def static(test):
    """DartForge's front end and development emitter, only for the errors."""
    output = os.path.join(work_dir("static", test), "js")
    return check([FORGE, "compile-js", test, "-o", output, "--packages",
                  os.path.join(SDK, ".dart_tool/package_config.json")] + forge_experiment_flags(test), output)


VERDICT = re.compile(r"\bError: |language error: |compile error: |compilation error\(s\)|unsupported ")


def no_verdict(r):
    """The last message of a compiler that ended without a result and without an
    error of the program (a missing file, for example), or None. That is a
    failure of the run, not an answer about the program."""
    if r["code"] not in (1, -1000) or r.get("compile_code", 1) not in (1, 2) or r.get("errors"):
        return None
    lines = [line.strip() for line in r["err"].splitlines() if line.strip()]
    if r["code"] == 1 and "errors" not in r or any(VERDICT.search(line) for line in lines):
        return None
    return lines[-1] if lines and lines[-1].startswith("error: ") else None


# The same failure in this many programs is not about them: the run stops.
SAME_FAILURE_LIMIT = 100


class RunFailure(Exception):
    """The run cannot answer: what is missing is in the machine, not in the programs."""


def static_match(ref, r):
    """`refused` or `accepted` when the CFE and DartForge agree, else None. The
    CFE refuses with 254; a crash, a timeout or an end without a verdict on
    either side never agrees."""
    if ref["code"] not in (0, 254) or r["code"] not in (0, 1) or no_verdict(r):
        return None
    if (ref["code"] == 0) != (r["code"] == 0):
        return None
    return "accepted" if r["code"] == 0 else "refused"


def error_lines(r):
    return sorted({(e[0], e[1]) for e in r.get("errors", [])})


def dart2wasm(test):
    d = work_dir("dart2wasm", test)
    module = os.path.join(d, "main.wasm")
    c, o, e = run([DART, "compile", "wasm"] + assert_flags() + experiment_flags(test) + [test, "-o", module], SDK, 300)
    if c != 0:
        return compile_failure(c, o, e)
    c, o, e = run([NODE, os.path.join(ROOT, "runtime", "wasm", "run_dart2wasm.mjs"), os.path.join(d, "main.mjs"), module], d)
    return {"code": c, "out": o, "err": clip(e)}


def by_policy(r):
    """dart2wasm's result read as the VM's where only the message differs
    (crates/differential/src/report.rs, `dart2wasm_by_policy`)."""
    text = lambda t: t.replace("Type '", "type '").replace("JSStringImpl", "String")
    return {"code": r["code"], "out": text(r["out"]), "err": text(r["err"])}


def same(a, b):
    return a["code"] == b["code"] and a["out"] == b["out"]


def incomplete_async(r):
    """Detect exit-zero tests missing the SDK async-helper completion signal."""
    return (r["code"] == 0 and "unittest-suite-wait-for-done" in r["out"]
            and "unittest-suite-success" not in r["out"])


def fails_like(vm_r, d2w, r):
    """The VM's output up to an uncaught error dart2wasm also reports."""
    msg = lambda x: (x["err"].splitlines()[1:2] or [None])[0]
    return (r["code"] == 255 and d2w["code"] == 255 and r["err"].startswith("Unhandled exception:")
            and msg(r) is not None and msg(r) == msg(d2w) and vm_r["out"].startswith(r["out"]))


def default_alt(tool):
    """The web reference of a tool: dart2wasm for `wasm`, DDC for `forge`."""
    return {"wasm": "dart2wasm", "forge": "ddc", "jsprod": "dart2js"}.get(tool, "dart2wasm")


def first_difference(a, b):
    """The index of the first stdout line where `a` and `b` differ, or None."""
    x, y = a.splitlines(), b.splitlines()
    for k in range(max(len(x), len(y))):
        if (x[k] if k < len(x) else None) != (y[k] if k < len(y) else None):
            return k
    return None


def same_divergence(vm_r, ddc_r, r):
    """`r` departs from the VM where DDC does, the same way: DDC differs from
    the VM, and `r` has DDC's exit code, the same stdout or the first stdout
    line that differs from the VM's at the same place (the closure's JS source
    after `from:`, the JS stack frames and the hashes of that line may
    differ; DDC prints them from its own generated code)."""
    if same(ddc_r, vm_r) or r["code"] != ddc_r["code"]:
        return False
    if r["out"] == ddc_r["out"]:
        return True
    return first_difference(vm_r["out"], r["out"]) == first_difference(vm_r["out"], ddc_r["out"])


def vm_fails_expectation(vm_r, r):
    """The VM fails one of the test's `Expect` checks (255, the expectation's
    message) and `r` runs the whole test: exit 0, nothing on stderr, and the
    VM's stdout up to its failure."""
    lines = vm_r["err"].splitlines()
    return (vm_r["code"] == 255 and len(lines) > 1 and lines[0].startswith("Unhandled exception:")
            and lines[1].startswith("Expect") and r["code"] == 0 and not r["err"].strip()
            and r["out"].startswith(vm_r["out"]))


def matches(tool, test, r, ref, alt):
    """The kind of agreement (`static`: see static_match): `vm`, `dart2wasm` (`wasm`: only the web reference), `ddc` (`forge`: the
    same divergence from the VM as DDC's), `rejected` (a program the VM refuses
    to compile, 254, that the tool refuses too: `forge`, `wasm`, `native` and
    `dartaot`), `passes` (the test passes where the VM fails one of its
    expectations), or None (a failure)."""
    if tool == "static":
        return static_match(ref[test], r)
    if incomplete_async(r):
        return None
    if r["code"] < 0 or r.get("compile_code", 1) <= 0:
        # A compile refusal is considered below; infrastructure failures never match.
        if r["code"] != -1000 or r.get("compile_code", 1) <= 0:
            return None
    # A successful dart2js reference cannot be matched by a failing VM run.
    # Shared VM failures are not evidence for the production JS contract.
    if tool == "jsprod" and test in alt and alt[test]["code"] == 0 and r["code"] != 0:
        return None
    # -O3 and -O4 remove checks the VM makes: the contract is dart2js at that level.
    if (tool == "jsprod" and JS_LEVEL in ("-O3", "-O4") and test in alt and alt[test]["code"] >= 0
            and same(r, alt[test])):
        return "dart2js"
    if test in ref and ref[test]["code"] >= 0 and same(r, ref[test]):
        return "vm"
    if test in ref and vm_fails_expectation(ref[test], r):
        return "passes"
    if tool in ("forge", "wasm", "native", "jit", "dartaot", "dart2js", "jsprod", "ddc", "dart2wasm") and test in ref and ref[test]["code"] == 254 and r["code"] == -1000 and r.get("compile_code", 1) != 101:
        return "rejected"
    # `jit` compiles and runs in one process: a refusal exits like a compile
    # error of `dartforge` (1) with no output, after the VM refused too.
    if tool == "jit" and test in ref and ref[test]["code"] == 254 and r["code"] == 1 and not r["out"]:
        return "rejected"
    if tool == "wasm" and test in alt and test in ref:
        a = alt[test]
        if same(r, a) or same(r, by_policy(a)) or fails_like(ref[test], a, r):
            return "dart2wasm"
    if tool == "forge" and test in alt and test in ref and same_divergence(ref[test], alt[test], r):
        return "ddc"
    if tool == "jsprod" and test in alt and test in ref and r["code"] == 0 and not r["err"].strip() and same(r, alt[test]) and not alt[test]["err"].strip():
        return "dart2js"
    return None


def ddc(test):
    d = work_dir("ddc", test)
    mod = "t"
    js = os.path.join(d, mod + ".js")
    c, o, e = run([DART, os.path.join(DART_SDK, "bin/snapshots/dartdevc.dart.snapshot"),
                   "--modules=es6",
                   "--packages=" + os.path.join(SDK, ".dart_tool/package_config.json")]
                  + experiment_flags(test) + ["-o", js, test], SDK, 120)
    if c != 0:
        return compile_failure(c, o, e)
    sdkjs = os.path.join(ROOT, "runtime", "ddc", "dart_sdk.js")
    shutil.copy(sdkjs, os.path.join(d, "dart_sdk.js"))
    src = open(js).read().replace("from 'dart_sdk.js'", "from './dart_sdk.js'")
    open(js, "w").write(src)
    exp = exported_name(src)
    if exp is None:
        return {"code": -1000, "out": "", "err": "no export"}
    open(os.path.join(d, "main.mjs"), "w").write(MAIN_MJS.format(exp=exp, mod=mod))
    c, o, e = run_module(d)
    return {"code": c, "out": o, "err": clip(e)}


def copy_package(source, rel):
    """`source`'s `lib/` and pubspec into `rel` of the work SDK."""
    target = os.path.join(SDK, rel)
    shutil.rmtree(target, ignore_errors=True)
    shutil.copytree(os.path.join(source, "lib"), os.path.join(target, "lib"))
    if os.path.exists(os.path.join(source, "pubspec.yaml")):
        shutil.copy(os.path.join(source, "pubspec.yaml"), target)


# The versions of the packages the 3.6.2 SDK pins (see Packages above).
PINNED = {"meta": ("1.16.0", "pkg/meta"), "collection": ("1.19.0", "third_party/pkg/collection")}


def pub_cache():
    if os.environ.get("PUB_CACHE"):
        return os.environ["PUB_CACHE"]
    if sys.platform == "win32":
        return os.path.join(os.environ.get("LOCALAPPDATA", ""), "Pub", "Cache")
    return os.path.join(os.path.expanduser("~"), ".pub-cache")


def pinned_package(name):
    """The pinned version of `name`: its pub cache directory, or the pub.dev
    archive extracted into the work SDK's `.dart_tool/archives`."""
    version, _ = PINNED[name]
    cached = os.path.join(pub_cache(), "hosted", "pub.dev", "%s-%s" % (name, version))
    if os.path.isdir(os.path.join(cached, "lib")):
        return cached
    import urllib.request
    url = "https://pub.dev/api/archives/%s-%s.tar.gz" % (name, version)
    target = os.path.join(SDK, ".dart_tool", "archives", "%s-%s" % (name, version))
    shutil.rmtree(target, ignore_errors=True)
    os.makedirs(target)
    data = urllib.request.urlopen(url, timeout=60).read()
    with tarfile.open(fileobj=io.BytesIO(data), mode="r:gz") as tar:
        for member in tar.getmembers():
            # Only regular files and directories, inside the target.
            path = os.path.normpath(member.name)
            if path.startswith("..") or os.path.isabs(path) or not (member.isfile() or member.isdir()):
                continue
            tar.extract(member, target)
    return target


def install_packages(checkout, tag, meta, collection):
    """`meta` and `collection` into the work SDK (see Packages above), and the
    package config."""
    copy_package(meta or pinned_package("meta"), PINNED["meta"][1])
    copy_package(collection or pinned_package("collection"), PINNED["collection"][1])
    for name, rel in (("meta", "pkg/meta"), ("collection", "third_party/pkg/collection")):
        if not os.path.isdir(os.path.join(SDK, rel)):
            print("warning: no `%s` package (%s): the programs that import it are refused" % (name, rel))
    os.makedirs(os.path.join(SDK, ".dart_tool"), exist_ok=True)
    open(os.path.join(SDK, ".dart_tool", "package_config.json"), "w").write(package_config(SDK))


def setup(args):
    checkout, tag, meta, collection, only, lists = None, "3.6.2", None, None, False, False
    suites = ["language"]
    while args:
        a = args.pop(0)
        if a == "--checkout":
            checkout = args.pop(0)
        elif a == "--tag":
            tag = args.pop(0)
        elif a == "--meta":
            meta = args.pop(0)
        elif a == "--collection":
            collection = args.pop(0)
        elif a == "--packages-only":
            only = True
        elif a == "--lists-only":
            lists = True
        elif a == "--suites":
            suites = args.pop(0).split(",")
        else:
            raise ValueError("unknown setup option: " + a)
    if only:
        return install_packages(checkout, tag, meta, collection)
    if lists:
        return write_lists(suites)
    if not checkout:
        sys.exit("setup needs --checkout <Dart SDK source checkout>")
    shutil.rmtree(SDK, ignore_errors=True)
    os.makedirs(SDK)
    archive = subprocess.run(
        ["git", "-C", checkout, "archive", tag] + ["tests/" + suite for suite in suites]
        + ["pkg/expect", "pkg/async_helper"], check=True, capture_output=True).stdout
    tarfile.open(fileobj=io.BytesIO(archive)).extractall(SDK)
    install_packages(checkout, tag, meta, collection)
    write_lists(suites)


MULTITEST_OUTCOMES = ("ok", "syntax error", "compile-time error", "runtime error", "static type warning")


def split_multitest(text, name):
    """The programs of a `//#` multitest as {key: source}, as the SDK's
    pkg/test_runner/lib/src/multitest.dart splits them: the unmarked lines plus
    the lines of the key, the others left empty so that positions do not move."""
    newline = "\r\n" if "\r\n" in text.split("\n", 1)[0] + "\n" else "\n"
    lines = text.split(newline)
    if lines and not lines[-1]:
        lines.pop()
    programs, outcomes = {"none": []}, {"none": {"ok"}}
    for line in lines:
        parts = [x.strip() for x in line.split("//#")[1].split(":")] if "//#" in line else []
        parts = [x for x in parts if x]
        if len(parts) <= 1:
            for program in programs.values():
                program.append(line)
            continue
        key, rest = parts[0], parts[1]
        programs.setdefault(key, list(programs["none"]))
        for k, program in programs.items():
            program.append(line if k == key else "")
        found = outcomes.setdefault(key, set())
        if rest != "continued":
            found.update(o for o in (x.strip() for x in rest.split(",")) if o in MULTITEST_OUTCOMES)
    end = "// Test created from multitest named %s." % name
    return {k: newline.join(v + [end, ""]) for k, v in programs.items() if outcomes[k]}


def imports_of(text, libraries):
    """The libraries of `libraries` (prefixes) that a directive of `text` names."""
    uris = re.findall(r"""^\s*(?:import|export)\s*(['"])(.*?)\1""", text, re.M)
    uris += re.findall(r"""^\s*(?:import|export)\b[^;]*?\bif\s*\([^)]*\)\s*(['"])(.*?)\1""", text, re.M)
    return sorted({uri for _, uri in uris if uri.startswith(libraries)})


def test_kind(rel, text):
    """The list a program of the suite goes to: `vm` (VM-only tests), `multi`,
    `static` (static-error expectations), `platform` (imports a library only
    some targets have) or `plain`."""
    if "/vm/" in rel:
        return "vm"
    if "//#" in text:
        return "multi"
    if any(m in text for m in STATIC_ERROR_MARKERS):
        return "static"
    return "platform" if imports_of(text, EXCLUDED_IMPORTS) else "plain"


def write_lists(suites):
    """list.txt (the plain programs of `language`) and list-<suite>[-<kind>].txt for the
    rest; a multitest is replaced by its programs, written next to it."""
    for suite in suites:
        lists = {"plain": [], "multi": [], "static": [], "platform": [], "vm": []}
        for d, _, files in os.walk(os.path.join(SDK, "tests", suite)):
            for f in sorted(files):
                if not f.endswith("_test.dart"):
                    continue
                path = os.path.join(d, f)
                rel = os.path.relpath(path, SDK).replace(os.sep, "/")
                with open(path, encoding="utf-8", errors="replace", newline="") as source:
                    text = source.read()
                kind_ = test_kind(rel, text)
                if "//#" not in text:
                    lists[kind_].append(rel)
                    continue
                for key, program in split_multitest(text, rel).items():
                    name = "%s_%s.dart" % (rel[:-len(".dart")], re.sub(r"[^A-Za-z0-9_]", "_", key))
                    with open(os.path.join(SDK, name), "w", encoding="utf-8", newline="") as out:
                        out.write(program)
                    lists[kind_].append(name)
        for kind_, tests in lists.items():
            name = "list" + ("" if suite == "language" and kind_ == "plain" else
                             "-" + suite + ("" if kind_ == "plain" else "-" + kind_)) + ".txt"
            with open(os.path.join(HERE, name), "w") as f:
                f.write("".join(t + "\n" for t in sorted(tests)))
            print("%s: %d %s programs" % (name, len(tests), kind_))


def kind(tool, test, results, ref, alt):
    """`equal` (the VM, or dart2wasm for `wasm`), `ddc` (`forge`: DDC's
    divergence), `rejected` (by both), `failure`, or None when `results` lacks
    the program."""
    if test not in results:
        return None
    m = matches(tool, test, results[test], ref, alt)
    if m is None:
        return "failure"
    return m if m in ("rejected", "ddc", "passes") else "equal"


def compare(old, new, tool="forge", ref_name="vm", alt_name=None):
    """Each program present in both result files, by its kind in each: a
    regression goes from equal or rejected to a failure, a fix the other way;
    a move between equal and rejected by both (the VM's reference or a
    refusal changed) is listed apart."""
    vm = json.load(open(os.path.join(RES, ref_name + ".json")))
    a = json.load(open(os.path.join(RES, old + ".json")))
    b = json.load(open(os.path.join(RES, new + ".json")))
    alt_path = os.path.join(RES, (alt_name or default_alt(tool)) + ".json")
    alt = json.load(open(alt_path)) if tool in ("wasm", "forge", "jsprod") and os.path.exists(alt_path) else {}
    moves = {}
    for t in vm:
        ka, kb = kind(tool, t, a, vm, alt), kind(tool, t, b, vm, alt)
        if ka is None or kb is None or ka == kb:
            continue
        moves.setdefault((ka, kb), []).append(t)
    print("regressions:", sorted(moves.get(("equal", "failure"), []) + moves.get(("rejected", "failure"), [])
                                 + moves.get(("ddc", "failure"), []) + moves.get(("passes", "failure"), [])))
    n = lambda k: len(moves.get(("failure", k), []))
    print("fixed:", n("equal") + n("rejected") + n("ddc") + n("passes"),
          "(%d now equal, %d now rejected by both, %d now DDC's divergence, %d now passing where the VM fails)" % (
              n("equal"), n("rejected"), n("ddc"), n("passes")))
    for (ka, kb), ts in sorted(moves.items()):
        if "failure" not in (ka, kb):
            print("%s -> %s: %s" % (ka, kb, sorted(ts)))


def outcome(r):
    """The end of a run in a few words: its exit code, the compiler's or the limit."""
    limit = limit_reached(r)
    if limit is not None:
        return LIMIT_NAMES[limit]
    return "does not compile (%s)" % r.get("compile_code") if r["code"] == -1000 else "exit %s" % r["code"]


KNOWN = os.path.join(os.path.dirname(os.path.abspath(__file__)), "language-suite-known.txt")
KNOWN_RULES = ("dart2js", "text", "numbers", "passes", "stack", "crash", "refused", "thrown", "accepted", "apart")


def known_differences(path=KNOWN):
    """The lines of language-suite-known.txt: (targets, program, rule, reason)."""
    found = []
    with open(path, encoding="utf-8") as f:
        for number, line in enumerate(f, 1):
            if not line.strip() or line.startswith("#"):
                continue
            fields = [x.strip() for x in line.split("|")]
            rule, _, words = fields[2].partition(":") if len(fields) == 4 else ("", "", "")
            if len(fields) != 4 or not all(fields) or rule not in KNOWN_RULES or (rule in ("refused", "thrown", "apart")) != bool(words.strip()) or (rule == "apart" and " // " not in words):
                raise ValueError("%s:%d: expected `targets | program | rule | reason`" % (path, number))
            found.append(tuple(fields))
    return found


def error_messages(r):
    """The messages of a refusal or of an uncaught error, without place, prefix or
    the integer literals they cite (the compilers may stop at another one)."""
    found = set()
    lines = r["err"].splitlines()
    # Node prints first the line of the source that threw, with a mark under it. The mark
    # of a refusal is under its message.
    mark = -1 if r["code"] == -1000 else next(
        (i for i, line in enumerate(lines[:6]) if line.strip() and not line.strip(" ^")), -1)
    for line in lines[mark + 1:]:
        line = line.strip()
        if r["code"] == -1000:
            quoted = re.search(r"(The integer literal .* can't be represented exactly in JavaScript"
                               r"|Only JS interop members may be 'external')", line)
            line = quoted[1] if quoted else (re.split(r"\bError: ", line, maxsplit=1)[1:] or [""])[0]
            line = re.sub(r"(integer literal) \S+", r"\1", line)
        else:
            # dart2js: the message alone, or after the class; its stack frames start with `at`.
            line = "" if line.startswith(("at ", "node:", "/", "Node.js v")) or line == "Unhandled exception:" else line
            # An error that reaches itself through its fields has a number before it.
            line = re.sub(r"^<ref \*\d+> ", "", line)
            # An error with a cause is printed as an object: `a: 'the message',`.
            quoted = re.match(r"""(?:dartException: \w+ \{ )?a: (['"])(.*)\1,?""", line)
            line = quoted[2] if quoted else re.sub(r"^(Uncaught )?Error: ", "", line)
        if len(line) > 8:
            found.add(line)
    return found


def known_reason(tool, test, r, vm_r, web_r, known, level=None):
    """Why the difference of `test` is not a defect, or None: the reason of its
    line in language-suite-known.txt, if the line's rule still holds."""
    target = {"jsprod": "js"}.get(tool, tool)
    names = {target, target + (level or "")}
    if tool == "jit":
        names.add("native")
    for targets, program, rule, reason in known:
        if not names & set(targets.split()) or not fnmatch.fnmatchcase(test, program):
            continue
        if limit_reached(r) is not None or vm_r is None:
            continue
        differs = web_r is not None and not same(web_r, vm_r) and limit_reached(web_r) is None
        failed = lambda x: x["code"] == -1000 or x["code"] > 0
        if rule.startswith("refused:"):
            words = rule.partition(":")[2].strip()
            said = [e[3] for e in r.get("errors", [])] or [line for line in r["err"].splitlines() if line.startswith("error: ")]
            holds = vm_r["code"] == 0 and r["code"] in (1, -1000) and said and all(words in m for m in said)
        elif rule.startswith("thrown:"):
            holds = vm_r["code"] == 0 and r["code"] > 0 and rule.partition(":")[2].strip() in r["err"]
        elif rule == "accepted":
            holds = tool == "static" and vm_r["code"] == 254 and r["code"] == 0
        elif rule == "dart2js":
            holds = (differs and failed(r) and failed(web_r) and (r["code"] == -1000) == (web_r["code"] == -1000)
                     and error_messages(r) & error_messages(web_r))
        elif rule.startswith("apart:"):
            ours, theirs = [x.strip() for x in rule.partition(":")[2].split(" // ")]
            holds = (differs and failed(web_r) and theirs in web_r["err"]
                     and (r["code"] == 0 if ours == "passes" else failed(r) and ours in r["err"]))
        elif rule == "stack":
            words = lambda x: {re.sub(r"\d+", "0", m) for m in error_messages(x)}
            holds = differs and r["code"] > 0 and web_r["code"] > 0 and words(r) & words(web_r)
        elif rule == "text":
            holds = r["code"] == vm_r["code"] and (web_r is None or differs)
        elif rule == "numbers":
            holds = r["code"] == vm_r["code"] and re.sub(r"\d+", "0", r["out"]) == re.sub(r"\d+", "0", vm_r["out"])
        elif rule == "passes":
            holds = r["code"] == 0 and vm_r["code"] == 255
        else:
            holds = vm_r["code"] in (252, 253)
        if holds:
            return "%s: %s" % (rule, reason)
    return None


def report(name, ref_name="vm", alt_name=None):
    """The failures of a finished result, each with what differs from the reference."""
    status = read_json(os.path.join(RES, name + ".run.json"))
    tool = status["profile"]["tool"]
    results = read_json(os.path.join(RES, name + ".json"))
    if tool == "static" and ref_name == "vm":
        ref_name = "kernel"
    ref = read_json(os.path.join(RES, ref_name + ".json")) if tool not in ("vm", "kernel") else {}
    alt_path = os.path.join(RES, (alt_name or default_alt(tool)) + ".json")
    alt = read_json(alt_path) if tool in ("wasm", "forge", "jsprod") and os.path.exists(alt_path) else {}
    bad = [t for t in status["selected"] if t in status.get("failures", ())]
    known = known_differences()
    reasons = {t: known_reason(tool, t, results[t], ref.get(t), alt.get(t), known,
                              status["profile"].get("jsLevel")) for t in bad}
    bad, accepted = [t for t in bad if not reasons[t]], [t for t in bad if reasons[t]]
    lost = [t for t in bad if no_verdict(results[t])]
    bad = [t for t in bad if t not in lost]
    print("== %s: %s, %d programs, %d known, %d without an answer, %d differ" % (
        name, status["state"], len(status["selected"]), len(accepted), len(lost), len(bad)))
    if status.get("message"):
        print(status["message"])
    for t in bad:
        r, others = results[t], [("reference", ref.get(t)), (default_alt(tool), alt.get(t))]
        print("%s: %s" % (t, ", ".join([outcome(r)] + ["%s %s" % (n, outcome(o)) for n, o in others if o])))
        o = ref.get(t)
        k = first_difference(o["out"], r["out"]) if o and r["code"] >= 0 else None
        if k is not None:
            for sign, text in (("-", o["out"]), ("+", r["out"])):
                lines = text.splitlines()
                print("  %s %s" % (sign, lines[k][:200] if k < len(lines) else "(end)"))
        for line in [x for x in r["err"].splitlines() if x.strip()][:3]:
            print("  | " + line[:200])
    if accepted:
        print("-- %s: %d known, no defect of DartForge" % (name, len(accepted)))
        for t in accepted:
            print("%s: %s" % (t, reasons[t]))
    if lost:
        print("-- %s: %d without an answer, the run failed and not the program" % (name, len(lost)))
        for t in lost:
            print("%s: %s" % (t, no_verdict(results[t])[:200]))
    if tool == "static":
        report_lines(name, status["selected"], results, ref)


def report_lines(name, tests, results, ref):
    """The programs that both refuse with errors on other lines: each line that
    only one of them has, with its first message."""
    moved = [t for t in tests if t in results and static_match(ref[t], results[t]) == "refused"
             and error_lines(results[t]) != error_lines(ref[t])]
    print("-- %s: %d refused by both with errors on other lines" % (name, len(moved)))
    for t in moved:
        print(t)
        for title, one, other in (("CFE", ref[t], results[t]), ("DartForge", results[t], ref[t])):
            places = set(map(tuple, error_lines(other)))
            shown = set()
            for file, line, _, message in one.get("errors", []):
                if (file, line) not in places and (file, line) not in shown:
                    shown.add((file, line))
                    print("  only %s: %s%d: %s" % (title, "" if file == t else file + ":", line, message[:160]))


def write_json(path, value):
    """Replace a checkpoint only after its complete JSON has been written."""
    temporary = path + ".tmp"
    with open(temporary, "w", encoding="utf-8") as f:
        json.dump(value, f, indent=0, sort_keys=True)
    os.replace(temporary, path)


def read_json(path):
    with open(path, encoding="utf-8") as f:
        return json.load(f)


def file_hash(path):
    """Hash an available input without requiring unrelated backend tools."""
    if not os.path.isfile(path):
        return None
    digest = hashlib.sha256()
    with open(path, "rb") as f:
        for block in iter(lambda: f.read(1024 * 1024), b""):
            digest.update(block)
    return digest.hexdigest()


def main(argv=None):
    global JS_LEVEL, STACK_TRACE, ASSERTS, OPTIMIZE, EXTRA, TIMEOUT, MEMORY_LIMIT
    JS_LEVEL, STACK_TRACE, ASSERTS, OPTIMIZE, EXTRA, TIMEOUT, MEMORY_LIMIT = "-O2", None, False, True, [], 30, 4.0
    limit = None
    args = list(sys.argv[1:] if argv is None else argv)
    if not args:
        raise ValueError("expected a tool or setup/compare")
    tool = args.pop(0)
    if tool == "setup":
        return setup(args)
    ref_name, alt_name = "vm", None
    rest = []
    while args:
        a = args.pop(0)
        if a == "--ref":
            ref_name = args.pop(0)
        elif a == "--alt":
            alt_name = args.pop(0)
        else:
            rest.append(a)
    args = rest
    if tool == "report":
        if not args:
            raise ValueError("report expects at least one result name")
        for name in args:
            report(name, ref_name, alt_name)
        return 0
    if tool == "compare":
        kind_ = "forge"
        if args[0] in ("--forge", "--native", "--wasm", "--dartaot", "--jit", "--jsprod", "--dart2js"):
            kind_ = args.pop(0)[2:]
        return compare(args[0], args[1], kind_, ref_name, alt_name)
    jobs = 8
    lst = os.path.join(HERE, "list.txt")
    listed = False
    out = tool
    filters = []
    shard = None
    while args:
        a = args.pop(0)
        if a == "--jobs":
            jobs = int(args.pop(0))
        elif a == "--list":
            lst = args.pop(0)
            listed = True
        elif a == "--out":
            out = args.pop(0)
        elif a == "--js-level":
            JS_LEVEL = args.pop(0)
            if JS_LEVEL not in ("-O0", "-O1", "-O2", "-O3", "-O4") or tool not in ("jsprod", "dart2js"):
                raise ValueError("--js-level requires jsprod/dart2js and -O0 to -O4")
        elif a == "--shard":
            m = re.fullmatch(r"([1-9][0-9]*)/([1-9][0-9]*)", args.pop(0))
            shard = (int(m[1]), int(m[2])) if m else (1, 0)
            if shard[0] > shard[1]:
                raise ValueError("--shard expects I/N, with I from 1 to N")
        elif a == "--limit":
            limit = int(args.pop(0))
        elif a == "--timeout":
            TIMEOUT = int(args.pop(0))
        elif a == "--memory-limit":
            MEMORY_LIMIT = float(args.pop(0))
        elif a == "--asserts":
            if tool not in ("vm", "dartaot", "dart2js", "dart2wasm", "jsprod", "native", "jit"):
                raise ValueError("--asserts does not apply to " + tool)
            ASSERTS = True
        elif a == "--no-optimize":
            if tool != "native":
                raise ValueError("--no-optimize requires native")
            OPTIMIZE = False
        elif a.startswith("--flag="):
            if tool not in ("forge", "wasm", "native", "jit", "jsprod"):
                raise ValueError("--flag requires a DartForge tool")
            EXTRA = EXTRA + [a[len("--flag="):]]
        elif a == "--stack-trace":
            STACK_TRACE = args.pop(0)
            if STACK_TRACE not in ("none", "symbolic") or tool != "native":
                raise ValueError("--stack-trace requires native and none or symbolic")
        elif a.startswith("-"):
            raise ValueError("unknown option: " + a)
        else:
            filters.append(a)
    with open(lst, encoding="utf-8") as f:
        tests = [l.strip() for l in f if l.strip()]
    if filters:
        tests = [t for t in tests if any(f in t for f in filters)]
    if shard:
        tests = tests[shard[0] - 1::shard[1]]
    if jobs < 1 or not tests or len(tests) != len(set(tests)):
        raise ValueError("expected positive jobs and a nonempty list of unique tests")
    fn = {"vm": vm, "dartaot": dartaot, "ddc": ddc, "forge": forge, "wasm": wasm, "native": native,
          "dart2wasm": dart2wasm, "jit": jit, "kernel": kernel, "static": static, "dart2js": dart2js, "jsprod": jsprod}[tool]
    os.makedirs(RES, exist_ok=True)
    path = os.path.join(RES, out + ".json")
    results = read_json(path) if os.path.exists(path) and (filters or listed or limit is not None) else {}
    if tool == "static" and ref_name == "vm":
        ref_name = "kernel"
    oracle = tool in ("vm", "kernel")
    if not oracle and not os.path.exists(os.path.join(RES, ref_name + ".json")):
        raise ValueError("no reference result named " + ref_name)
    ref = read_json(os.path.join(RES, ref_name + ".json")) if not oracle else {}
    alt_path = os.path.join(RES, (alt_name or default_alt(tool)) + ".json")
    alt = read_json(alt_path) if tool in ("wasm", "forge", "jsprod") and os.path.exists(alt_path) else {}
    if not oracle and any(t not in ref for t in tests):
        raise ValueError("the VM reference does not cover the selected tests")
    if tool == "jsprod" and any(t not in alt for t in tests):
        raise ValueError("jsprod requires a complete dart2js reference (--alt)")
    ours = tool in ("forge", "wasm", "native", "jit", "jsprod", "static")
    compiler = (JSPROD if tool == "jsprod" else FORGE) if ours else None
    profile = {"tool": tool, "jsLevel": JS_LEVEL if tool in ("jsprod", "dart2js") else None,
               "stackTrace": STACK_TRACE or os.environ.get("DARTFORGE_STACK_TRACE") if tool == "native" else None,
               "dart": DART, "dartHash": file_hash(DART),
               "asserts": ASSERTS, "optimize": OPTIMIZE if tool == "native" else None,
               "flags": EXTRA, "timeout": TIMEOUT, "memoryLimit": MEMORY_LIMIT,
               "environment": {k: v for k, v in os.environ.items() if ours and k.startswith("DARTFORGE_")
                               and k not in ("DARTFORGE_LANG_WORK", "DARTFORGE_CACHE_DIR")},
               "compiler": compiler, "compilerHash": file_hash(compiler) if ours else None,
               "node": NODE, "nodeHash": file_hash(shutil.which(NODE) or NODE),
               "runnerHash": file_hash(__file__),
               "packagesHash": file_hash(os.path.join(SDK, ".dart_tool/package_config.json")),
               "referenceHash": file_hash(os.path.join(RES, ref_name + ".json")) if not oracle else None,
               "alternateHash": file_hash(alt_path) if alt else None}
    if tool == "jsprod":
        alt_status_path = os.path.join(RES, (alt_name or default_alt(tool)) + ".run.json")
        alt_status = read_json(alt_status_path) if os.path.exists(alt_status_path) else {}
        alt_profile = alt_status.get("profile", {})
        fields = ("jsLevel", "dartHash", "nodeHash", "packagesHash")
        if (alt_status.get("state") != "complete" or alt_profile.get("tool") != "dart2js"
                or any(alt_profile.get(key) != profile[key] for key in fields)
                or alt_status.get("resultHash") != file_hash(alt_path)):
            raise ValueError("dart2js reference must be complete and use the same SDK, host and JS level")
    status_path = os.path.join(RES, out + ".run.json")
    if results:
        previous = read_json(status_path) if os.path.exists(status_path) else {}
        if previous.get("profile") != profile:
            raise ValueError("refusing to merge different or unrecorded profiles; choose a new --out")
    todo = tests if limit is None else [t for t in tests if t not in results][:limit]
    status = {"state": "running", "profile": profile, "selected": tests, "completed": [],
              "started": time.time(), "jobs": jobs}
    write_json(status_path, status)
    try:
        with open(os.path.join(RES, out + ".journal.jsonl"), "a" if limit is not None else "w", encoding="utf-8") as journal:
            with cf.ThreadPoolExecutor(jobs) as ex:
                pending = {ex.submit(fn, t): t for t in todo}
                failures = {}
                try:
                    for future in cf.as_completed(pending):
                        t = pending[future]
                        r = future.result()
                        results[t] = r
                        status["completed"].append(t)
                        journal.write(json.dumps({"test": t, "result": r}) + "\n")
                        journal.flush()
                        failure = no_verdict(r) if ours else None
                        if failure:
                            failure = failure.replace(os.path.basename(t), "<program>").replace(t, "<program>")
                            failures[failure] = failures.get(failure, 0) + 1
                            if failures[failure] == SAME_FAILURE_LIMIT:
                                raise RunFailure("%s: stopped, %d programs ended with the same failure, which is not about them: %s" % (
                                    tool, SAME_FAILURE_LIMIT, failure))
                        if matches(tool, t, r, ref, alt):
                            shutil.rmtree(os.path.join(WORK, tool, hashlib.md5(t.encode()).hexdigest()[:12]), ignore_errors=True)
                        if len(status["completed"]) % 50 == 0:
                            write_json(path, results)
                            write_json(status_path, status)
                            print("%s: %d/%d completed" % (tool, len(status["completed"]), len(todo)), flush=True)
                except BaseException:
                    # Without this, the pool would run what is left and record none of it.
                    ex.shutdown(wait=False, cancel_futures=True)
                    raise
    except BaseException as error:
        status["state"] = "failed" if isinstance(error, RunFailure) else "interrupted"
        if isinstance(error, RunFailure):
            status["message"] = str(error)
        write_json(path, results)
        write_json(status_path, status)
        raise
    write_json(path, results)
    remaining = [t for t in tests if t not in results]
    selected, tests = tests, [t for t in tests if t in results]
    if remaining:
        print("%s: %d remaining" % (tool, len(remaining)))
    bad = [t for t in tests if results[t]["code"] != 0 or incomplete_async(results[t])] if tool == "vm" else []
    if tool == "kernel":
        bad = [t for t in tests if results[t]["code"] not in (0, 254)]
        print("kernel: %d accepted, %d refused, %d crashes or limits" % (
            len([t for t in tests if results[t]["code"] == 0]), len([t for t in tests if results[t]["code"] == 254]), len(bad)))
    elif tool == "static":
        bad = [t for t in tests if not matches(tool, t, results[t], ref, alt)]
        refused = [t for t in tests if t not in bad and results[t]["code"] != 0]
        lines = [t for t in refused if error_lines(results[t]) == error_lines(ref[t])]
        print("static: %d accepted by both, %d refused by both (%d with errors on the same lines)" % (
            len(tests) - len(bad) - len(refused), len(refused), len(lines)))
        print("static: %d refused by the CFE and accepted here, %d accepted by the CFE and refused here, %d other failures" % (
            len([t for t in bad if ref[t]["code"] == 254 and results[t]["code"] == 0]),
            len([t for t in bad if ref[t]["code"] == 0 and results[t]["code"] == 1]),
            len([t for t in bad if results[t]["code"] not in (0, 1) or ref[t]["code"] not in (0, 254)])))
        with open(os.path.join(RES, out + ".fail.txt"), "w") as f:
            f.writelines(t + "\n" for t in bad)
    elif tool != "vm":
        kinds = {t: matches(tool, t, results[t], ref, alt) for t in tests}
        ok = [t for t in tests if kinds[t]]
        bad = [t for t in tests if t not in ok]
        count = lambda k: len([t for t in ok if kinds[t] == k])
        print("%s: %d/%d equal to the VM" % (tool, count("vm"), len(tests)))
        if tool == "wasm":
            print("%s: %d only equal to dart2wasm" % (tool, count("dart2wasm")))
        if tool == "forge":
            print("%s: %d with DDC's own divergence from the VM" % (tool, count("ddc")))
        if tool == "jsprod":
            print("%s: %d only equal to successful dart2js" % (tool, count("dart2js")))
        if tool in ("forge", "wasm", "native", "dartaot", "jit", "jsprod", "dart2js"):
            print("%s: %d rejected by both (the VM refuses them too)" % (tool, count("rejected")))
        print("%s: %d passing where the VM fails an expectation" % (tool, count("passes")))
        for t in tests:
            if kinds[t] == "passes":
                print("  passes:", t)
        print("%s: %d failures" % (tool, len([t for t in bad if not limit_reached(results[t])])))
        with open(os.path.join(RES, out + ".fail.txt"), "w") as f:
            for t in bad:
                f.write(t + "\n")
        if filters:
            for t in bad:
                print("FAIL", t, results[t]["code"], ref.get(t, {}).get("code"), (results[t]["err"] or "").strip().splitlines()[:1])
    else:
        print("vm: %d/%d complete successfully; %d compile/runtime/protocol failures" % (len(tests) - len(bad), len(tests), len([t for t in bad if not limit_reached(results[t])])))
    limited = {}
    for who, found in ((tool, results), (ref_name, ref), ("the web reference", alt)):
        for code, name in LIMIT_NAMES.items():
            names = [t for t in tests if t in found and limit_reached(found[t]) == code]
            if names:
                limited["%s: %s" % (who, name)] = names
                print("%s: %d %s: %s" % (who, len(names), name, " ".join(names)))
    status.update(state="partial" if remaining else "complete", finished=time.time(), failures=bad, limited=limited, exitCode=1 if bad else 0,
                  resultHash=file_hash(path))
    write_json(status_path, status)
    return status["exitCode"]

if __name__ == "__main__":
    try:
        sys.exit(main())
    except RunFailure as error:
        print(error, flush=True)
        sys.exit(3)
    except (ValueError, IndexError, KeyError) as error:
        sys.exit("invalid invocation: " + str(error))
