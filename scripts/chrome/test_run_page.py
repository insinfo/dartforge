#!/usr/bin/env python3
"""Tests of run-page.mjs (Chrome and Node): what counts as an answer of a page."""
import json
import os
import subprocess
import sys
import tempfile
import unittest

HERE = os.path.dirname(os.path.abspath(__file__))
START = "window.dartMainRunner(() => { %s });"


def page(text, name="main.js", args=("run.cjs",), limit="4"):
    with tempfile.TemporaryDirectory() as d:
        if text is not None:
            with open(os.path.join(d, name), "w") as f:
                f.write(text)
        r = subprocess.run([os.path.join(HERE, "node-chrome.sh"), *args], cwd=d, capture_output=True, text=True, timeout=60,
                           env={**os.environ, "PAGE_LIMIT": limit})
        return {"code": r.returncode, "out": r.stdout, "err": r.stderr}


def verdict(ours, reference):
    with tempfile.TemporaryDirectory() as d:
        for name, result in (("ours", ours), ("reference", reference)):
            with open(os.path.join(d, name + ".json"), "w") as f:
                json.dump({"t": result}, f)
        r = subprocess.run([sys.executable, os.path.join(HERE, "check-pages.py"), os.path.join(d, "ours.json"), os.path.join(d, "reference.json")],
                           capture_output=True, text=True)
        return r.returncode


class Page(unittest.TestCase):
    def test_a_page_that_ends(self):
        r = page(START % "dartPrint('a')")
        self.assertEqual((r["code"], r["out"]), (0, "a\npage: done\n"), r)
        self.assertEqual(verdict(r, r), 0)

    def test_a_page_without_output(self):
        r = page(START % "")
        self.assertEqual((r["code"], r["out"]), (0, "page: done\n"), r)

    def test_a_module_after_the_options_of_node(self):
        r = page("window.dartPrint('m');", "main.mjs", ("-r", "./uncaught.cjs", "main.mjs"))
        self.assertEqual((r["code"], r["out"]), (0, "m\npage: done\n"), r)

    def test_a_page_that_never_ends(self):
        for text in (START % "dartPrint('unittest-suite-wait-for-done')", "", START % "for (;;);"):
            a, b = page(text), page(text)
            self.assertEqual((a["code"], b["code"]), (124, 124), text)
            self.assertNotIn("page: done", a["out"])
            self.assertNotEqual(a["out"], b["out"], "two pages without an answer are not equal")
            self.assertEqual(verdict(a, b), 1)

    def test_an_error(self):
        r = page(START % "dartPrint('a'); throw new Error('b')")
        self.assertEqual((r["code"], r["out"]), (255, "a\n"), r)
        self.assertIn("b", r["err"])

    def test_an_error_after_main(self):
        for late in ("setTimeout(() => { throw new Error('late') }, 1500)",
                     "setTimeout(() => Promise.reject(new Error('late')), 700)",
                     "requestAnimationFrame(() => setTimeout(() => { throw new Error('late') }, 300))",
                     "fetch('test.html').then((r) => r.text()).then(() => { throw new Error('late') })",
                     "dartPrint('unittest-suite-wait-for-done'); dartPrint('unittest-suite-success');"
                     " setTimeout(() => { throw new Error('late') }, 600)"):
            r = page(START % late, limit="15")
            self.assertEqual(r["code"], 255, (late, r))
            self.assertIn("late", r["err"])
            self.assertNotIn("page: done", r["out"])
            self.assertEqual(verdict({**r, "code": 0}, r), 1)

    def test_work_after_main(self):
        r = page(START % "setTimeout(() => setTimeout(() => dartPrint('b'), 800), 800); clearTimeout(setTimeout(() => {}, 60000))", limit="15")
        self.assertEqual((r["code"], r["out"]), (0, "b\npage: done\n"), r)

    def test_work_that_never_ends(self):
        r = page(START % "(function again() { setTimeout(again, 10); })()")
        self.assertEqual(r["code"], 124, r)
        self.assertEqual(verdict(r, r), 1)

    def test_the_echo_of_web_sockets(self):
        r = page(START % "dartPrint('unittest-suite-wait-for-done'); const s = new WebSocket('ws://' + location.host + '/ws');"
                 " s.onopen = () => s.send('hello!'); s.onmessage = (e) => { dartPrint(e.data); s.send('close-with-error'); };"
                 " s.onerror = () => dartPrint('unittest-suite-success')", limit="15")
        self.assertEqual((r["code"], r["out"]), (0, "unittest-suite-wait-for-done\nhello!\nunittest-suite-success\npage: done\n"), r)

    def test_no_program(self):
        r = page(None)
        self.assertEqual(r["code"], 125, r)
        self.assertEqual(verdict(r, r), 1)

    def test_empty_results_are_no_answer(self):
        empty = {"code": 0, "out": "", "err": ""}
        self.assertEqual(verdict(empty, empty), 1)


if __name__ == "__main__":
    unittest.main()
