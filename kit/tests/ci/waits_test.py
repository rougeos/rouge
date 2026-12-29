#!/usr/bin/env python3
"""A wait that runs out says so, and the job's summary counts it (tests/lib/waits.py, T419). And a
checkout does not wait for a connection that stands still (T1394).

    python3 kit/tests/ci/unittest-lines.py ci.waits kit/tests/ci/waits_test.py
"""
import contextlib, glob, io, os, re, subprocess, sys, tempfile, unittest

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(HERE, "..", "lib"))
from waits import at_rest, wait_until  # noqa: E402


def said(f):
    """What `f()` gave, and what it printed: kept here, or the job would count it."""
    out = io.StringIO()
    with contextlib.redirect_stdout(out):
        r = f()
    return r, out.getvalue()


class Waits(unittest.TestCase):
    def test_in_time_says_nothing(self):
        n = iter([0, None, "third"])
        self.assertEqual(said(lambda: wait_until("x.count", lambda: next(n), 5, 0.001)), ("third", ""))
        self.assertEqual(said(lambda: at_rest("x.idle", lambda: {})), (True, ""))

    def test_ran_out_says_so(self):
        r, out = said(lambda: wait_until("x.never", lambda: [], 0.03, 0.005, "it never came"))
        self.assertEqual(r, [])
        self.assertRegex(out, r"^WAIT x\.never \d+ ms: it never came\n$")

    def test_not_at_rest_says_so(self):
        def idle():
            raise RuntimeError("idle: not at rest")
        r, out = said(lambda: at_rest("x.idle", idle))
        self.assertIs(r, False)
        self.assertRegex(out, r"^WAIT x\.idle \d+ ms: idle: not at rest\n$")

    def test_summary_counts_them(self):
        with tempfile.TemporaryDirectory() as d:
            with open(os.path.join(d, "stages.tsv"), "w") as f:
                f.write("one\t0\t61\ntwo\t0\t2\n")
            with open(os.path.join(d, "one.log"), "w") as f:
                f.write("PASS a: 1\nWAIT x.never 30 ms: it never came\nkit-canvas: WAIT x.never 30 ms\nWAITING for it\n")
            with open(os.path.join(d, "two.log"), "w") as f:
                f.write("PASS b: 1\n")
            env = {k: v for k, v in os.environ.items() if k != "GITHUB_STEP_SUMMARY"}
            out = subprocess.run([sys.executable, os.path.join(HERE, "summary.py"), d, "t"], env=env, capture_output=True, text=True, check=True).stdout
        self.assertIn("| stage | result | time | PASS | FAIL | KNOWN | FIXED | UNJUDGED | WAIT |", out)
        self.assertIn("| one | passed | 1m01s | 1 | 0 | 0 | 0 | 0 | 1 |", out)
        self.assertIn("| two | passed | 0m02s | 1 | 0 | 0 | 0 | 0 | 0 |", out)
        self.assertIn("[one] WAIT x.never 30 ms: it never came", out)


class Checkouts(unittest.TestCase):
    def test_no_wait_for_a_silent_connection(self):
        flows = [f for n in ("kit*.yml", "desktop.yml") for f in glob.glob(os.path.join(HERE, "../../../.github/workflows", n))]
        self.assertGreaterEqual(len(flows), 5)
        for f in flows:
            with open(f) as t:
                top = re.search(r"^env:\n((?:  .*\n)+)", t.read(), re.M)
            for name in ("LIMIT: 1000", "TIME: 30"):
                self.assertIn(f"  GIT_HTTP_LOW_SPEED_{name}\n", top[1] if top else "", os.path.basename(f))


if __name__ == "__main__":
    unittest.main()
