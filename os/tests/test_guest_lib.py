"""os/tests/guest_lib.py's wait_for: it judges one reading and returns it, it
ends, and it says what was there instead. Over a made-up clock."""
import contextlib
import io
import os
import sys
import unittest
from unittest import mock

sys.path.insert(0, os.path.dirname(os.path.realpath(__file__)))
import guest_lib  # noqa: E402


class WaitFor(unittest.TestCase):
    def setUp(self):
        self.now = 0.0
        self.reads = 0
        for name, fake in (("monotonic", lambda: self.now), ("sleep", self.sleep)):
            patched = mock.patch.object(guest_lib.time, name, fake)
            patched.start()
            self.addCleanup(patched.stop)

    def sleep(self, seconds):
        self.now += seconds

    def reader(self, *states):
        """Gives the states one after another, then the last one for good."""
        def read():
            self.reads += 1
            return states[min(self.reads, len(states)) - 1]
        return read

    def wait(self, *args, **kw):
        said = io.StringIO()
        with contextlib.redirect_stderr(said):
            waited = guest_lib.wait_for(*args, **kw)
        return waited, said.getvalue()

    def test_returns_the_reading_it_judged(self):
        # The first sign is not enough; a later reading would be wrong again.
        read = self.reader(("run", "tty1"), ("run", "tty1"), ("run", "tty9"), ("gone", "tty1"))
        waited, said = self.wait(read, lambda s: s == ("run", "tty9"))
        self.assertTrue(waited)
        self.assertEqual(waited.state, ("run", "tty9"))
        self.assertEqual(self.reads, 3)
        self.assertAlmostEqual(waited.seconds, 0.4)
        self.assertEqual(said, "")

    def test_ends_and_says_what_was_there(self):
        waited, said = self.wait(self.reader("starting", "failed"), lambda s: s == "active", seconds=5, every=1)
        self.assertFalse(waited)
        self.assertEqual(waited.state, "failed")
        self.assertEqual(waited.seconds, 5)
        self.assertEqual(str(waited), "NOT seen after 5.0 s: 'failed'")
        self.assertIn(str(waited), said)

    def test_without_a_judge_the_reading_is_true_or_not(self):
        waited, _ = self.wait(self.reader([], [], [7]))
        self.assertEqual((bool(waited), waited.state), (True, [7]))

    def test_no_time_left_still_reads_once(self):
        waited, _ = self.wait(self.reader(""), seconds=0)
        self.assertEqual((bool(waited), self.reads), (False, 1))

    def test_a_long_reading_keeps_its_end(self):
        waited, _ = self.wait(self.reader("a" * 5000 + "why"), lambda s: False, seconds=0)
        self.assertLess(len(str(waited)), 700)
        self.assertTrue(str(waited).endswith("why'"))


if __name__ == "__main__":
    unittest.main()
