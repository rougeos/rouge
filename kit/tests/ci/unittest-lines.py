#!/usr/bin/env python3
"""Runs a file of Python unit tests and prints one line per test in the suites' form (PASS or
FAIL, then a name; UNJUDGED with its reason for one that is skipped), so the CI summary (summary.py) counts them; a failure's traceback follows
the lines. Exits 1 when a test failed.

    kit/tests/ci/unittest-lines.py PREFIX FILE      e.g. tools.task ../tools/task_test.py
"""
import importlib.util, os, sys, unittest

prefix, path = sys.argv[1], os.path.abspath(sys.argv[2])
sys.path.insert(0, os.path.dirname(path))
spec = importlib.util.spec_from_file_location("tests_under_run", path)
module = importlib.util.module_from_spec(spec)
spec.loader.exec_module(module)


class Lines(unittest.TestResult):
    def addSuccess(self, test):
        super().addSuccess(test)
        print(f"PASS {prefix}.{test._testMethodName}", flush=True)

    def addSkip(self, test, reason):
        super().addSkip(test, reason)
        print(f"UNJUDGED {prefix}.{test._testMethodName}: {reason}", flush=True)

    def _failed(self, test, err):
        last = self._exc_info_to_string(err, test).strip().splitlines()[-1]
        print(f"FAIL {prefix}.{test._testMethodName}: {last}", flush=True)

    def addFailure(self, test, err):
        super().addFailure(test, err)
        self._failed(test, err)

    def addError(self, test, err):
        super().addError(test, err)
        self._failed(test, err)


result = Lines()
unittest.defaultTestLoader.loadTestsFromModule(module).run(result)
for test, trace in result.failures + result.errors:
    print(f"\n{test}\n{trace}", flush=True)
print(f"{result.testsRun} tests, {len(result.failures) + len(result.errors)} failed")
sys.exit(0 if result.wasSuccessful() else 1)
