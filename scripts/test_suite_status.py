#!/usr/bin/env python3
"""Tests of suite-status.py. Usage: python3 scripts/test_suite_status.py"""
import importlib.util, os, tempfile, unittest

HERE = os.path.dirname(os.path.abspath(__file__))
spec = importlib.util.spec_from_file_location("suite_status", os.path.join(HERE, "suite-status.py"))
status = importlib.util.module_from_spec(spec)
spec.loader.exec_module(status)

JS = {"compiler": "dart2js", "runtime": "d8", "jscl": "true"}


class Conditions(unittest.TestCase):
    def test_and_binds_more_than_or(self):
        self.assertTrue(status.holds("$runtime == d8 || $runtime == vm && $simulator", JS))
        self.assertFalse(status.holds("($runtime == d8 || $runtime == vm) && $simulator", JS))
        self.assertTrue(status.holds("$compiler != ddc && !$csp && $jscl", JS))

    def test_what_nobody_knows_is_an_error(self):
        for text in ("$compilr == dart2js", "$compiler", "$jscl ||", "$jscl )", "jscl"):
            with self.assertRaises(ValueError, msg=text):
                status.holds(text, JS)


class Lines(unittest.TestCase):
    def test_sections(self):
        text = "a_test: Pass, Slow # note\n[ $compiler == dart2js ]\njs/*: SkipByDesign # why\n[ $csp ]\nb_test: Skip\n"
        self.assertEqual(list(status.entries(text, JS)),
                         [("a_test", {"Pass", "Slow"}, "note"), ("js/*", {"SkipByDesign"}, "why")])

    def test_patterns(self):
        self.assertTrue(status.takes("html/*", "html/canvas/arc_test"))
        self.assertTrue(status.takes("bigint_test", "bigint_test/03"))
        self.assertFalse(status.takes("bigint_test/03", "bigint_test"))
        self.assertFalse(status.takes("bigint_test", "bigint_js_test"))
        self.assertFalse(status.takes("js/(?!export|static)*", "js/export/a_test"))
        self.assertTrue(status.takes("js/(?!export|static)*", "js/other/a_test"))

    def test_names_of_multitests(self):
        with tempfile.TemporaryDirectory() as sdk:
            os.makedirs(os.path.join(sdk, "tests/lib/async"))
            open(os.path.join(sdk, "tests/lib/async/a_test.dart"), "w").close()
            name = lambda p: status.test_name(sdk, "tests/lib/async/" + p)
            self.assertEqual(name("a_test_01.dart"), ("lib", "async/a_test/01"))
            self.assertEqual(name("a_test_none.dart"), ("lib", "async/a_test/none"))
            self.assertEqual(name("a_test.dart"), ("lib", "async/a_test"))
            self.assertEqual(name("b_test_x_test.dart"), ("lib", "async/b_test_x_test"))


if __name__ == "__main__":
    unittest.main()
