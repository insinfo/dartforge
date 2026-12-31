#!/usr/bin/env python3
"""The programs of a Dart SDK suite that a configuration runs, by the suite's own
status files (`tests/<suite>/*.status`), for run-language-suite.py.

usage:
  suite-status.py --sdk DIR --out FILE --skipped FILE NAME=VALUE... -- LIST...

DIR has the suites (`tests/corelib`, `tests/lib`…), and each LIST has one program
a line, as `run-language-suite.py setup` writes them. NAME=VALUE is the
configuration, with the names of the status files: compiler=dart2js runtime=d8
mode=release arch=x64 system=linux jscl=true. --out gets the programs to run and
--skipped one line for each of the others: the program, the expectation (Skip,
SkipByDesign or SkipSlow) and the comment of its line. A name that a status file
uses and nobody knows is an error, not false.

The format is that of the SDK's pkg/status_file: sections `[ condition ]`, lines
`pattern: expectations # comment`; each part of a pattern between `/` is a
regular expression in which `*` is any text, and a pattern shorter than the name
of the test takes everything below it.
"""
import collections, glob, os, re, sys

# Of pkg/test_runner's configurations: the text ones and the flags.
TEXT = {"compiler", "runtime", "mode", "arch", "system", "builder_tag", "nnbd", "sanitizer"}
FLAGS = {"checked", "csp", "jscl", "simulator", "hot_reload", "hot_reload_rollback", "minified",
         "host_checked", "enable_asserts", "use_sdk", "isolate", "fasta", "ddc", "browser", "d8", "unchecked"}
TOKEN = re.compile(r"\s*(\$[a-z0-9_]+|&&|\|\||==|!=|!|\(|\)|[A-Za-z0-9_\-]+)")


def holds(condition, values):
    """Does `$compiler == dart2js && !$csp` hold for `values`?"""
    tokens, at = [], 0
    text = condition.strip()
    while at < len(text):
        m = TOKEN.match(text, at)
        if not m:
            raise ValueError("cannot read the condition: " + condition)
        tokens.append(m[1])
        at = m.end()
    tokens.append(None)
    place = [0]

    def peek():
        return tokens[place[0]]

    def take(expected=None):
        token = tokens[place[0]]
        if token is None or expected is not None and token != expected:
            raise ValueError("cannot read the condition: " + condition)
        place[0] += 1
        return token

    def either():
        value = both()
        while peek() == "||":
            take()
            other = both()
            value = value or other
        return value

    def both():
        value = one()
        while peek() == "&&":
            take()
            other = one()
            value = value and other
        return value

    def one():
        if peek() == "!":
            take()
            return not one()
        if peek() == "(":
            take()
            value = either()
            take(")")
            return value
        token = take()
        if not token.startswith("$"):
            raise ValueError("cannot read the condition: " + condition)
        name = token[1:]
        if name not in TEXT | FLAGS:
            raise ValueError("unknown name in a condition: " + token)
        if peek() in ("==", "!="):
            equal = take() == "=="
            return (values.get(name, "") == take()) == equal
        if name not in FLAGS:
            raise ValueError("%s is not a flag: %s" % (token, condition))
        return values.get(name) == "true"

    value = either()
    if peek() is not None:
        raise ValueError("cannot read the condition: " + condition)
    return value


def entries(text, values):
    """(pattern, expectations, comment) of the sections that hold for `values`."""
    active = True
    for line in text.splitlines():
        body, _, comment = line.partition("#")
        body = body.strip()
        if not body:
            continue
        if body.startswith("["):
            active = holds(body[1:body.rindex("]")], values)
            continue
        pattern, colon, expected = body.partition(": ")
        if not colon:
            raise ValueError("cannot read the line: " + line)
        if active:
            yield pattern.strip(), {e.strip() for e in expected.split(",")}, comment.strip()


def takes(pattern, name):
    parts, names = pattern.split("/"), name.split("/")
    return len(parts) <= len(names) and all(
        re.fullmatch(p.replace("*", ".*"), n) for p, n in zip(parts, names))


def test_name(sdk, program):
    """(suite, name) of `tests/lib/js/a_test.dart`; the program `a_test_01.dart`
    of the multitest `a_test.dart` is `js/a_test/01`."""
    _, suite, rest = program.split("/", 2)
    rest = rest[:-len(".dart")]
    if not rest.endswith("_test") or re.search(r"_test_\w*_test$", rest):
        for m in reversed(list(re.finditer(r"_test_", rest))):
            whole = rest[:m.start()] + "_test"
            if os.path.exists(os.path.join(sdk, "tests", suite, whole + ".dart")):
                return suite, whole + "/" + rest[m.end():]
    return suite, rest


def main(args):
    at = args.index("--")
    options, lists = args[:at], args[at + 1:]
    values, named = {}, {}
    while options:
        option = options.pop(0)
        if option in ("--sdk", "--out", "--skipped"):
            named[option] = options.pop(0)
            continue
        name, equal, value = option.partition("=")
        if not equal or name not in TEXT | FLAGS:
            raise ValueError("expected NAME=VALUE: " + option)
        values[name] = value
    sdk, found = named["--sdk"], {}
    run, skipped = [], []
    for path in lists:
        with open(path, encoding="utf-8") as f:
            programs = [line.strip() for line in f if line.strip()]
        for program in programs:
            suite, name = test_name(sdk, program)
            if suite not in found:
                files = sorted(glob.glob(os.path.join(sdk, "tests", suite, "*.status")))
                if not files:
                    raise ValueError("no status file for " + suite)
                found[suite] = [e for p in files for e in entries(open(p, encoding="utf-8").read(), values)]
            why = [(e, comment) for pattern, expected, comment in found[suite]
                   for e in sorted(expected) if e.startswith("Skip") and takes(pattern, name)]
            if why:
                skipped.append((program,) + why[0])
            else:
                run.append(program)
    with open(named["--out"], "w", encoding="utf-8") as f:
        f.writelines(p + "\n" for p in run)
    with open(named["--skipped"], "w", encoding="utf-8") as f:
        f.writelines("\t".join(s) + "\n" for s in skipped)
    print("%s: %d to run, %d skipped by the status files" % (named["--out"], len(run), len(skipped)))
    groups = collections.Counter(("/".join(p.split("/")[1:3]) if p.count("/") > 2 else p.split("/")[1], e, c)
                                 for p, e, c in skipped)
    for (folder, expectation, comment), n in sorted(groups.items(), key=lambda g: (-g[1], g[0])):
        print("  %4d %s: %s %s" % (n, folder, expectation, comment))
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
