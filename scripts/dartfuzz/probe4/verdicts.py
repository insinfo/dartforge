"""verdicts.py: small programs with a constant number in a constant collection: who refuses each one, on the web and off it."""
import os, re, subprocess, tempfile
B = ["const int i = 1; %s", "const num i = 1; %s", "const num i = 1.0; %s", "const dynamic i = 1; %s", "const double i = 1; %s", "const Object i = 1; %s", "const int i = 1; const List<int> l = [i]; %s"]
U = {"<double>[i]": "const <double>[i]", "<double>{i}": "const <double>{i}", "<double, int>{i: 1}": "const <double, int>{i: 1}", "<int, double>{1: i}": "const <int, double>{1: i}", "<int>[i]": "const <int>[i]", "<int>{i}": "const <int>{i}",
     "spread": "const <double>[...[i]]", "spread int": "const <double>[...<int>[1]]", "if": "const <double>[if (true) i]", "if not": "const <double>[if (false) i]", "else": "const <double>[if (false) 0.5 else i]", "null aware": "const <double>[?i]", "as": "const <double>[i as double]", "record": "const <(double,)>[(i,)]", "parentheses": "const <double>[(i)]", "negated": "const <double>[-(1)]", "sum": "const <double>[1 + 1]", "list of lists": "const <List<double>>[[i]]", "future or": "const <FutureOr<double>>[i]", "future or set": "const <FutureOr<double>>{i}", "map spread": "const <double, int>{...{i: 1}}", "map spread value": "const <int, double>{...<int, num>{1: i}}", "spread num": "const <int>[...<num>[i]]", "set spread": "const <double>{...<int>{1}}", "plain": "<double>[i]", "plain future or": "<FutureOr<double>>[i]", "plain spread": "<double>[...<int>[1]]", "function": "const <void Function()>[i]", "object": "const <Object>[i]", "callable": "<void Function()>[E()]", "callable const": "const <void Function()>[E()]", "callable future or": "<FutureOr<void Function()>>[E()]", "generic function": "const <int Function(int)>[same]", "generic future or": "const <FutureOr<int Function(int)>>[same]", "null": "const <int?>[null]", "null spread": "const <int>[...?null]", "argument": "const D(i)", "argument negated": "const D(-(1))"}
D14, D36, F, J = os.environ["D14"], os.environ["DART_SDK"], os.environ["FORGE"], os.environ["JSPROD"]


def errors(cmd, d):
    p = subprocess.run(cmd, cwd=d, capture_output=True, text=True, timeout=240)
    t = p.stdout + p.stderr
    return sorted(set(re.findall(r"p\.dart:(\d+):\d+:?\s*(?:Error|error)", t))) if p.returncode else [], t


with tempfile.TemporaryDirectory() as d:
    lines, names = ["import 'dart:async'; class D { final double v; const D(this.v); } class E { const E(); void call() {} } T same<T>(T v) => v;"], [None]
    for b in B:
        for n, u in U.items():
            k = len(lines)
            pre, _, _ = b.partition(" %s")
            tops = [s.strip() for s in pre.split(";") if s.strip()]
            text = " ".join(s + ";" for s in tops) + " const v = " + u + ";"
            for name in ("i", "l", "v"):
                text = re.sub(r"\b%s\b(?!=)" % name, "%s%d" % (name, k), text) if name != "v" else text.replace("const v =", ("const v%d =" if u.startswith("const") else "final v%d =") % k)
            lines.append(text); names.append(n)
    lines.append("void main() { print('ran'); }")
    open(os.path.join(d, "p.dart"), "w").write("\n".join(lines) + "\n")
    runs = {"web36": [D36 + "/bin/dart", "compile", "js", "-o", "a.js", "p.dart"], "web314": [D14 + "/bin/dart", "compile", "js", "-o", "b.js", "p.dart"], "vm36": [D36 + "/bin/dart", "p.dart"], "vm314": [D14 + "/bin/dart", "p.dart"],
            "oursweb": [J, "p.dart", "-o", "c.js", "-O2", "--own-sdk", "--sdk", D36 + "/lib"], "oursdev": [F, "compile-js", "p.dart", "-o", "dev", "--sdk", D36 + "/lib"], "oursvm": [F, "aot", "p.dart", "x.exe", "--sdk", D36 + "/lib"]}
    got = {n: errors(c, d) for n, c in runs.items()}
    for n, (e, t) in got.items():
        print("==", n, len(e)); print(t[:300] if n.startswith("ours") else "")
    refused = {n: {int(x) for x in e} for n, (e, t) in got.items()}
    for k in range(2, len(lines)):
        row = ["R" if k in refused[n] else "." for n in runs]
        bad = row[0] != row[4] or row[0] != row[5] or row[2] != row[6]
        print(" ".join(row), "DIFFERENT" if bad else "", lines[k - 1])
