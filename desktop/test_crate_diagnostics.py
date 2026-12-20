"""Synthetic Cargo reports only. No compiler, model or live services."""
import unittest

import crate_runner as runner


class Diagnostics(unittest.TestCase):
    def test_named_failures_only(self):
        for names, parse in (
            (runner.DEPENDENCY_TESTS, lambda out: runner.dependency_verdict(101, out, 21)),
            (runner.EXPECTED, lambda out: runner.verdict(101, out)),
        ):
            for name in names:
                with self.subTest(name=name):
                    report = parse(f"test {name} ... FAILED\nprivate panic text")
                    self.assertFalse(report["ok"])
                    self.assertEqual(report["reason"], ("Failed tests: " if names is runner.DEPENDENCY_TESTS else "Failed ") + name)

    def test_multiple_failures_and_unknown_output(self):
        names = runner.DEPENDENCY_TESTS[:2]
        out = "\n".join(f"test {name} ... FAILED" for name in names)
        report = runner.dependency_verdict(101, out, 21)
        self.assertEqual(report["reason"], "Failed tests: " + ", ".join(names))
        with self.assertRaises(RuntimeError):
            runner.dependency_verdict(101, "private panic text", 21)


if __name__ == "__main__":
    unittest.main()
