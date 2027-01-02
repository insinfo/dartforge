#!/usr/bin/env python3
"""Regression checks for production-suite execution and trustworthy status files."""
import contextlib
import importlib.util
import io
import json
import shutil
from pathlib import Path
import tempfile
import unittest
from unittest.mock import patch


SPEC = importlib.util.spec_from_file_location(
    "language_suite", Path(__file__).with_name("run-language-suite.py"))
suite = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(suite)


def result(code=0, out="ok\n", err=""):
    return {"code": code, "out": out, "err": err}


class ClassificationTests(unittest.TestCase):
    def test_timeouts_and_crashes_never_match(self):
        for code in (-999, -11, -1001):
            r = result(code)
            self.assertIsNone(suite.matches("native", "a", r, {"a": r}, {}))
        for code in (-999, -11, 101, 0):
            r = suite.compile_failure(code, "", "compiler failed")
            self.assertIsNone(suite.matches("native", "a", r, {"a": result(254)}, {}))

    def test_mutual_refusal_is_separate_from_execution(self):
        refused, unsupported = (suite.compile_failure(code, "", "error: a") for code in (254, 1))
        vm = {"a": result(254, "")}
        for tool in ("native", "wasm"):
            self.assertEqual(suite.matches(tool, "a", refused, vm, {}), "rejected")
            self.assertIsNone(suite.matches(tool, "a", unsupported, vm, {"a": unsupported}))
        for tool in ("jsprod", "dart2js"):
            self.assertEqual(suite.matches(tool, "a", unsupported, vm, {}), "rejected")
        self.assertEqual(suite.matches("jit", "a", result(254, "", "error: a"), vm, {}), "vm")
        self.assertIsNone(suite.matches("jit", "a", result(1, "", "error: a"), vm, {}))

    def test_production_reference_only_accepts_success(self):
        ref = {"a": result(out="VM type\n")}
        web = result(out="minified type\n")
        self.assertEqual(suite.matches("jsprod", "a", web, ref, {"a": web}), "dart2js")
        failed = result(1, "", "TypeError")
        self.assertIsNone(suite.matches("jsprod", "a", failed, ref, {"a": failed}))
        self.assertIsNone(suite.matches("jsprod", "a", dict(web, err="warning"), ref, {"a": web}))

    def test_identity_hash_output_is_not_erased(self):
        self.assertIsNone(suite.matches("native", "a", result(out="123\n"), {"a": result(out="456\n")}, {}))

    def test_shared_incomplete_async_output_never_passes(self):
        incomplete = result(out="unittest-suite-wait-for-done\n")
        for tool in ("native", "jit", "forge", "wasm", "jsprod", "dart2js", "dartaot"):
            with self.subTest(tool=tool):
                self.assertIsNone(suite.matches(tool, "a", incomplete,
                                               {"a": incomplete}, {"a": incomplete}))
        complete = result(out=incomplete["out"] + "unittest-suite-success\n")
        self.assertEqual(suite.matches("native", "a", complete, {"a": complete}, {}), "vm")


class SelectionTests(unittest.TestCase):
    def test_multitest_splits_as_the_sdk_test_runner(self):
        text = "a\nb //# 01: compile-time error\nc //# 01: continued\nd //# 02: ok\ne\n"
        programs = suite.split_multitest(text, "x_test.dart")
        end = "// Test created from multitest named x_test.dart."
        self.assertEqual(programs, {
            "none": "\n".join(["a", "", "", "", "e", end, ""]),
            "01": "\n".join(["a", "b //# 01: compile-time error", "c //# 01: continued", "", "e", end, ""]),
            "02": "\n".join(["a", "", "", "d //# 02: ok", "e", end, ""])})

    def test_kinds_of_programs(self):
        for text, kind, rel in (("main() {}", "plain", "tests/language/a_test.dart"),
                                ("x //# 01: ok", "multi", "tests/language/a_test.dart"),
                                ("// [cfe] error", "static", "tests/language/a_test.dart"),
                                ("import 'dart:io';", "platform", "tests/language/a_test.dart"),
                                ("main() {}", "vm", "tests/language/vm/a_test.dart")):
            with self.subTest(kind=kind):
                self.assertEqual(suite.test_kind(rel, text), kind)

    def test_an_unreleased_experiment_reaches_no_tool(self):
        with tempfile.TemporaryDirectory() as sdk, patch.object(suite, "SDK", sdk):
            for name, options, expected in (
                ("a", "const-functions", []),
                ("b", "const-functions,variance", ["--enable-experiment=variance"])):
                Path(sdk, name).write_text("// SharedOptions=--enable-experiment=%s\nvoid main() {}\n" % options)
                self.assertEqual(suite.experiment_flags(name), expected)
                self.assertEqual(suite.forge_experiment_flags(name), (["--language-version=3.6"] if expected else []) + expected)

    def test_front_ends_agree_only_on_the_same_verdict(self):
        refused, accepted, crashed = result(254), result(0), result(101)
        ours = lambda code, err="": {"code": code, "out": "", "err": err, "errors": []}
        self.assertIsNone(suite.matches("static", "a", ours(1, "error: dart_sdk.js: No such file or directory\n"), {"a": refused}, {}))
        self.assertEqual(suite.matches("static", "a", ours(1), {"a": refused}, {}), "refused")
        self.assertEqual(suite.matches("static", "a", ours(0), {"a": accepted}, {}), "accepted")
        for reference, code in ((refused, 0), (accepted, 1), (crashed, 1), (refused, 101), (refused, suite.OVER_TIME)):
            self.assertIsNone(suite.matches("static", "a", ours(code), {"a": reference}, {}))

    def test_memory_limit_ends_the_program_with_its_own_result(self):
        import sys
        with patch.object(suite, "MEMORY_LIMIT", 0.05):
            code, _, err = suite.run([sys.executable, "-c", "x = bytearray(300 * 10**6)\nimport time\ntime.sleep(20)"], ".")
        self.assertEqual((code, err), (suite.OVER_MEMORY, "over the memory limit"))
        code, _, err = suite.run([sys.executable, "-c", "import time\ntime.sleep(20)"], ".", 0.3)
        self.assertEqual((code, err), (suite.OVER_TIME, "timeout"))


class RunnerTests(unittest.TestCase):
    def setUp(self):
        self.directory = tempfile.TemporaryDirectory()
        self.addCleanup(self.directory.cleanup)
        self.root = Path(self.directory.name)
        (self.root / "sdk/.dart_tool").mkdir(parents=True)
        (self.root / "sdk/.dart_tool/package_config.json").write_text("{}")
        (self.root / "results").mkdir()
        (self.root / "list.txt").write_text("a.dart\nb.dart\n")
        for name, value in (("HERE", str(self.root)), ("SDK", str(self.root / "sdk")),
                            ("RES", str(self.root / "results")), ("WORK", str(self.root / "work"))):
            p = patch.object(suite, name, value)
            p.start()
            self.addCleanup(p.stop)
        self.addCleanup(setattr, suite, "JS_LEVEL", "-O2")
        self.addCleanup(setattr, suite, "STACK_TRACE", None)

    def read(self, name):
        return json.loads((self.root / "results" / name).read_text())

    def reference(self, name="vm", value=None, level="-O2"):
        path = self.root / "results" / (name + ".json")
        path.write_text(json.dumps(
            {"a.dart": value or result(), "b.dart": value or result()}))
        if name == "dart2js":
            profile = {"tool": "dart2js", "jsLevel": level, "dartHash": suite.file_hash(suite.DART),
                       "nodeHash": suite.file_hash(shutil.which(suite.NODE) or suite.NODE),
                       "packagesHash": suite.file_hash(str(self.root / "sdk/.dart_tool/package_config.json"))}
            (self.root / "results/dart2js.run.json").write_text(json.dumps(
                {"state": "complete", "profile": profile, "resultHash": suite.file_hash(str(path))}))

    def test_complete_vm_status_and_journal(self):
        with patch.object(suite, "vm", return_value=result()):
            self.assertEqual(suite.main(["vm", "--jobs", "1"]), 0)
        status = self.read("vm.run.json")
        self.assertEqual(status["state"], "complete")
        self.assertCountEqual(status["selected"], status["completed"])
        self.assertEqual(status["resultHash"], suite.file_hash(str(self.root / "results/vm.json")))
        records = (self.root / "results/vm.journal.jsonl").read_text().splitlines()
        self.assertEqual(len(records), 2)

    def test_vm_failure_returns_nonzero_without_losing_results(self):
        with patch.object(suite, "vm", return_value=result(255, err="Expect failed")):
            self.assertEqual(suite.main(["vm"]), 1)
        self.assertEqual(len(self.read("vm.run.json")["failures"]), 2)
        self.assertEqual(len(self.read("vm.json")), 2)

    def test_vm_async_protocol_failure_preserves_exit_zero_and_journal(self):
        incomplete = result(out="unittest-suite-wait-for-done\n")
        with patch.object(suite, "vm", return_value=incomplete):
            self.assertEqual(suite.main(["vm"]), 1)
        self.assertEqual(len(self.read("vm.run.json")["failures"]), 2)
        self.assertEqual(self.read("vm.json")["a.dart"]["code"], 0)
        records = (self.root / "results/vm.journal.jsonl").read_text().splitlines()
        self.assertTrue(all(json.loads(row)["result"]["code"] == 0 for row in records))

    def test_backend_divergence_returns_nonzero(self):
        self.reference()
        with patch.object(suite, "native", return_value=result(out="wrong\n")):
            self.assertEqual(suite.main(["native"]), 1)
        self.assertEqual(self.read("native.run.json")["exitCode"], 1)

    def test_runner_exception_cannot_write_complete_status(self):
        with patch.object(suite, "vm", side_effect=FileNotFoundError("missing Dart")):
            with self.assertRaises(FileNotFoundError):
                suite.main(["vm"])
        self.assertEqual(self.read("vm.run.json")["state"], "interrupted")

    def test_error_stops_the_programs_that_did_not_start(self):
        (self.root / "list.txt").write_text("".join("t%d.dart\n" % i for i in range(200)))
        ran = []
        def vm(test):
            ran.append(test)
            raise MemoryError()
        with patch.object(suite, "vm", side_effect=vm), self.assertRaises(MemoryError):
            suite.main(["vm", "--jobs", "1"])
        self.assertLess(len(ran), 200)
        self.assertEqual(self.read("vm.run.json")["state"], "interrupted")

    def test_shards_cover_the_selection_once(self):
        names = ["t%d.dart" % i for i in range(10)]
        (self.root / "list.txt").write_text("".join(n + "\n" for n in names))
        seen = []
        with patch.object(suite, "vm", return_value=result()):
            for i in (1, 2, 3):
                self.assertEqual(suite.main(["vm", "--shard", "%d/3" % i, "--out", "vm%d" % i]), 0)
                seen += self.read("vm%d.run.json" % i)["selected"]
            for bad in ("0/3", "4/3", "1", "a/b"):
                with self.subTest(shard=bad), self.assertRaises(ValueError):
                    suite.main(["vm", "--shard", bad])
        self.assertCountEqual(seen, names)

    def test_batches_continue_until_nothing_remains(self):
        with patch.object(suite, "vm", return_value=result()) as vm:
            suite.main(["vm", "--limit", "1"])
            self.assertEqual(self.read("vm.run.json")["state"], "partial")
            suite.main(["vm", "--limit", "1"])
            self.assertEqual(self.read("vm.run.json")["state"], "complete")
            suite.main(["vm", "--limit", "1"])
        self.assertEqual(vm.call_count, 2)

    def test_report_shows_only_what_differs(self):
        self.reference(value=result(out="1\n2\n"))
        ours = {"a.dart": result(out="1\n2\n"), "b.dart": result(out="1\n3\n", err="some error\n")}
        with patch.object(suite, "native", side_effect=ours.get):
            suite.main(["native"])
        text = io.StringIO()
        with contextlib.redirect_stdout(text):
            self.assertEqual(suite.main(["report", "native"]), 0)
        self.assertEqual(text.getvalue().splitlines(), [
            "== native: complete, 2 programs, 0 known, 0 without an answer, 1 differ", "b.dart: exit 0, reference exit 0",
            "  - 2", "  + 3", "  | some error"])

    def test_failure_that_is_not_of_the_program_stops_the_run(self):
        names = ["t%d.dart" % i for i in range(500)]
        (self.root / "list.txt").write_text("".join(n + "\n" for n in names))
        self.reference("kernel")
        (self.root / "results/kernel.json").write_text(json.dumps({n: result() for n in names}))
        missing = "warning: %s is long\nerror: runtime/dart_sdk.js: No such file or directory\n"
        located = "%s:1:2: Error: Undefined name 'x'.\nerror: 1 compilation error(s)\n"
        answer = lambda err: lambda test: dict(result(1, "", err % test), errors=[])
        with patch.object(suite, "static", side_effect=answer(missing)):
            with self.assertRaisesRegex(suite.RunFailure, "100 programs .*dart_sdk.js: No such file"):
                suite.main(["static", "--jobs", "1"])
        status = self.read("static.run.json")
        self.assertEqual((status["state"], len(status["completed"])), ("failed", 100))
        self.assertIn("dart_sdk.js", status["message"])
        # A refusal of the same program text many times is an answer.
        with patch.object(suite, "static", side_effect=answer(located)):
            self.assertEqual(suite.main(["static", "--out", "refusals"]), 1)
        self.assertEqual(self.read("refusals.run.json")["state"], "complete")

    def test_report_separates_answers_from_failures_of_the_run(self):
        error = lambda line: ["a.dart", line, 1, "message %d" % line]
        refused = lambda *lines: dict(result(254, "", ""), errors=[error(n) for n in lines])
        (self.root / "results/kernel.json").write_text(json.dumps({"a.dart": refused(3, 5), "b.dart": result()}))
        ours = {"a.dart": dict(refused(3, 9), code=1), "b.dart": dict(result(1, "", "error: no such file\n"), errors=[])}
        with patch.object(suite, "static", side_effect=ours.get):
            suite.main(["static"])
        text = io.StringIO()
        with contextlib.redirect_stdout(text):
            suite.main(["report", "static"])
        self.assertEqual(text.getvalue().splitlines(), [
            "== static: complete, 2 programs, 0 known, 1 without an answer, 0 differ",
            "-- static: 1 without an answer, the run failed and not the program", "b.dart: error: no such file",
            "-- static: 1 refused by both with errors on other lines", "a.dart",
            "  only CFE: 5: message 5", "  only DartForge: 9: message 9"])

    def test_known_differences_keep_their_rule(self):
        known = [("js", "a*.dart", "dart2js", "r"), ("js", "t.dart", "text", "r"),
                 ("js native", "c.dart", "crash", "r"), ("js", "s.dart", "stack", "r")]
        why = lambda test, r, vm_r, web_r, tool="jsprod": suite.known_reason(tool, test, r, vm_r, web_r, known)
        thrown = lambda text, code=255: result(code, "", "Unhandled exception:\nError: %s\n" % text)
        web = lambda text: result(1, "", "main.js:9\nthrow A.a(x)\n\n%s\n    at Object.a (main.js:9:1)\n" % text)
        refused = lambda text: suite.compile_failure(1, "", "a.dart:1:2: Error: %s\n" % text)
        big = "The integer literal %s can't be represented exactly in JavaScript.%s"
        self.assertEqual(why("a.dart", thrown("Expect.equals(1, 2) fails."), result(), web("Expect.equals(1, 2) fails.")), "dart2js: r")
        self.assertEqual(why("a.dart", refused(big % (7, " Try another.")), result(), refused(big % (8, ""))), "dart2js: r")
        # Another message, a program that dart2js runs, the VM's own failure, a limit and another target.
        self.assertIsNone(why("a.dart", thrown("Expect.equals(1, 3) fails."), result(), web("Expect.equals(1, 2) fails.")))
        self.assertIsNone(why("a.dart", thrown("TypeError: x"), result(), result()))
        self.assertIsNone(why("a.dart", refused("Undefined name 'x'."), result(), refused("Undefined name 'y'.")))
        self.assertIsNone(why("a.dart", thrown("same message"), result(), refused("same message")))
        self.assertIsNone(why("a.dart", result(-999), result(), web("same message")))
        self.assertIsNone(why("a.dart", thrown("same message"), result(), web("same message"), "native"))
        self.assertIsNone(why("b.dart", thrown("same message"), result(), web("same message")))
        self.assertEqual(why("t.dart", result(out="f1\n"), result(), result(out="f2\n")), "text: r")
        self.assertIsNone(why("t.dart", result(1, "f1\n"), result(), result(out="f2\n")))
        self.assertIsNone(why("t.dart", result(out="f1\n"), result(), result()))
        same_text = [("native", "n.dart", "numbers", "r"), ("native", "p.dart", "passes", "r")]
        native = lambda test, r, vm_r: suite.known_reason("native", test, r, vm_r, None, same_text)
        self.assertEqual(native("n.dart", result(out="hash 12 a\n"), result(out="hash 7 a\n")), "numbers: r")
        self.assertIsNone(native("n.dart", result(out="hash 12 b\n"), result(out="hash 7 a\n")))
        self.assertIsNone(native("n.dart", result(1, "hash 12 a\n"), result(out="hash 7 a\n")))
        self.assertEqual(native("p.dart", result(), result(255)), "passes: r")
        self.assertIsNone(native("p.dart", result(1), result(255)))
        self.assertIsNone(native("p.dart", result(), result()))
        self.assertEqual(why("s.dart", thrown("RangeError: 23: 23"), result(), web("RangeError: 11: 11")), "stack: r")
        words = [("static", "a.dart", "refused: unknown experiment", "r")]
        for err, expected in (("error: unknown experiment 'x'\n", "refused: unknown experiment: r"), ("error: another\n", None)):
            r = dict(result(1, "", err), errors=[])
            self.assertEqual(suite.known_reason("static", "a.dart", r, result(), None, words), expected)
        library = [("static", "a.dart", "accepted", "r")]
        for reference, expected in ((254, "accepted: r"), (0, None)):
            self.assertEqual(suite.known_reason("static", "a.dart", result(), result(reference), None, library), expected)
        # Two points of one program: each tool keeps its own words, and only at the level of the line.
        apart = [("js-O4", "a.dart", "apart: got String // Did not throw", "r"), ("js-O4", "b.dart", "apart: passes // Did not throw", "r")]
        at = lambda test, r, web_r, level="-O4": suite.known_reason("jsprod", test, r, result(255), web_r, apart, level)
        self.assertEqual(at("a.dart", thrown("got String."), web("Did not throw")), "apart: got String // Did not throw: r")
        self.assertIsNone(at("a.dart", thrown("got String."), web("Did not throw"), "-O2"))
        self.assertIsNone(at("a.dart", thrown("got int."), web("Did not throw")))
        self.assertIsNone(at("a.dart", thrown("got String."), web("another")))
        self.assertIsNone(at("a.dart", result(), web("Did not throw")))
        self.assertEqual(at("b.dart", result(), web("Did not throw")), "apart: passes // Did not throw: r")
        self.assertIsNone(at("b.dart", thrown("got String."), web("Did not throw")))
        # The message of an error with a cause, and the start of a long error.
        nested = result(1, "", "  dartException: aj {\n    a: 'Expect.equals(<42>, <x>) fails.',\n    b: ''\n  },\nNode.js v24.0.0\n")
        self.assertIn("Expect.equals(<42>, <x>) fails.", suite.error_messages(nested))
        self.assertFalse({m for m in suite.error_messages(nested) if m.startswith("Node.js")})
        self.assertEqual(suite.clip("start" + "x" * 9000 + "end")[:5] + suite.clip("start" + "x" * 9000 + "end")[-3:], "startend")
        # Node prints the line that threw first: of a minified program it is the whole program.
        for program in ("x" * 90000, "throw new (dart.DartError)(exception);"):
            shown = result(1, "", suite.clip("/w/main.js:1\n%s\n   ^\n\n<ref *1> DartError: Expect.fail('a')\n    at b (/w/main.js:1:2)\n" % program))
            self.assertEqual(suite.error_messages(shown), {"DartError: Expect.fail('a')"})
        # A refusal shows its line of the source under the message.
        refusal = result(-1000, "", "a.dart:3:9: Error: The integer literal 9223372036854775807 can't be represented exactly in JavaScript.\n  x = 9223372036854775807;\n      ^\n")
        self.assertEqual(suite.error_messages(refusal), {"The integer literal can't be represented exactly in JavaScript"})
        self.assertEqual(why("c.dart", refused("x"), result(252), None, "native"), "crash: r")
        self.assertEqual(why("c.dart", refused("x"), result(252), None, "jit"), "crash: r")
        self.assertIsNone(why("c.dart", refused("x"), result(254), None, "native"))

    def test_a_thrown_error_is_known_by_its_words(self):
        known = [("native", "a.dart", "thrown: no mirrors", "r")]
        why = lambda r, vm_r: suite.known_reason("native", "a.dart", r, vm_r, None, known)
        self.assertEqual(why(result(255, err="no mirrors here\n"), result()), "thrown: no mirrors: r")
        for r, vm_r in ((result(255, err="another\n"), result()), (result(255, err="no mirrors\n"), result(255)), (result(0, err="no mirrors\n"), result())):
            self.assertIsNone(why(r, vm_r))

    def test_known_differences_of_the_repository_are_valid(self):
        self.assertTrue(suite.known_differences())
        path = Path(self.enterContext(tempfile.TemporaryDirectory())) / "known.txt"
        path.write_text("js | a.dart | no-such-rule | reason\n")
        with self.assertRaisesRegex(ValueError, "known.txt:1"):
            suite.known_differences(path)
        path.write_text("js | a.dart | refused | reason\n")
        with self.assertRaisesRegex(ValueError, "known.txt:1"):
            suite.known_differences(path)

    def test_production_requires_all_reference_results(self):
        self.reference()
        with self.assertRaisesRegex(ValueError, "complete dart2js"):
            suite.main(["jsprod"])
        self.reference("dart2js", level="-O1")
        with patch.object(suite, "jsprod", return_value=result()):
            self.assertEqual(suite.main(["jsprod", "--js-level", "-O1"]), 0)
        self.assertEqual(self.read("jsprod.run.json")["profile"]["jsLevel"], "-O1")
        with self.assertRaisesRegex(ValueError, "same SDK, host and JS level"):
            suite.main(["jsprod", "a.dart"])
        with patch.object(suite, "JSPROD", "different-compiler"), self.assertRaisesRegex(ValueError, "different.*profiles"):
            suite.main(["jsprod", "--js-level", "-O1", "a.dart"])

    def test_invalid_selections_and_unsafe_profiles_are_errors(self):
        for args in (["vm", "no-such-test"], ["vm", "--jobs", "0"],
                     ["jsprod", "--js-level", "-O4"], ["vm", "--unknown"],
                     ["jsprod", "--stack-trace", "symbolic"]):
            with self.subTest(args=args), self.assertRaises(ValueError):
                suite.main(args)

    def test_both_js_backends_use_same_async_host_and_pinned_level(self):
        calls = []
        def fake_run(cmd, cwd, timeout=suite.TIMEOUT):
            calls.append(cmd)
            if "-o" in cmd:
                Path(cmd[cmd.index("-o") + 1]).write_text("console.log('ok')")
            return 0, "ok\n", ""
        with patch.object(suite, "run", side_effect=fake_run):
            for official in (False, True):
                self.assertEqual(suite.production_js("a.dart", official), result())
        compiles = calls[::2]
        self.assertTrue(all("-O2" in cmd for cmd in compiles))
        self.assertIn("--own-sdk", compiles[0])
        self.assertTrue(any(arg.startswith("--packages=") for arg in compiles[1]))
        hosts = list((self.root / "work").rglob("run.cjs"))
        self.assertEqual(len(hosts), 2)
        self.assertEqual(hosts[0].read_text(), hosts[1].read_text())

    def test_native_symbolic_option_reaches_compiler(self):
        suite.STACK_TRACE = "symbolic"
        with patch.object(suite, "run", return_value=(1, "", "refused")) as run:
            suite.native("a.dart")
        cmd = run.call_args.args[0]
        self.assertEqual(cmd[cmd.index("--stack-trace") + 1], "symbolic")


if __name__ == "__main__":
    unittest.main()
