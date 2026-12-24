#!/usr/bin/env python3
"""Tests of request_times.py (task T1117): a slow request of any kind fails
its part, and nothing is left out silently. Run with
`python3 -m unittest test_request_times` in os/tests; nothing here starts a
machine."""
import json
import os
import sys
import tempfile
import unittest

sys.dont_write_bytecode = True
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import request_times  # noqa: E402
from test_harness import guest  # noqa: E402

KINDS = sorted({kind for kind, _ in request_times.LIMITS})


def log(*requests):
    """The service's log of `requests`: (started, op, user, seconds or None
    when it never ended)."""
    lines = []
    for t, op, user, seconds in requests:
        lines.append({"t": str(t), "event": "start", "op": op, "user": user})
        if seconds is not None:
            lines.append({"t": str(t + int(seconds * 1e9)), "started": str(t), "event": "end", "op": op, "user": user,
                          "ok": True, "seconds": seconds})
    return "".join(json.dumps(x) + "\n" for x in lines)


class Machine(unittest.TestCase):
    """The log is read by the guest's own code, in a folder of the test's."""

    def setUp(self):
        d = tempfile.TemporaryDirectory()
        self.addCleanup(d.cleanup)
        guest.OPS_LOG, guest.NOTES = f"{d.name}/ops.log", f"{d.name}/request-notes"
        self.box = request_times.Box("X")

    def write(self, text, mode="a"):
        with open(guest.OPS_LOG, mode) as f:
            f.write(text)

    def read(self):
        self.box.add(json.loads(json.dumps(guest.cmd_requests(self.box.next))))

    def judged(self):
        self.box.end()
        return request_times.judge(self.box.requests, self.box.faults)[0]

    def test_ordinary_requests_pass(self):
        self.write(log((1, "signin", "u1", 1.1), (2, "signout", "u1", 0.1)))
        self.read()
        self.assertEqual(self.judged(), [])

    def test_a_slow_request_of_each_kind_fails(self):
        self.assertTrue(KINDS)
        for kind in KINDS:
            with self.subTest(kind):
                limit = request_times.LIMITS[kind, ""][0]
                requests = [{"part": "X", "boot": 1, "t": i, "op": kind, "user": "u1", "ok": True, "seconds": s, "error": ""}
                            for i, s in enumerate([limit / 2] * 20 + [limit + 0.1])]
                self.assertEqual(request_times.judge(requests[:-1])[0], [])
                self.assertEqual(len(request_times.judge(requests)[0]), 1)

    def test_a_refused_request_is_judged_too(self):
        # T1107: a sign-in refused with Busy, after half a minute.
        bad, _ = request_times.judge([{"part": "X", "boot": 1, "t": 1, "op": "signin", "user": "u1", "ok": False,
                                       "seconds": 30.0, "error": "Busy: try again"}])
        self.assertIn("refused: Busy", bad[0])

    def test_no_times_at_all_fails(self):
        self.read()
        self.assertEqual(self.judged(), ["no request's time was collected"])

    def test_only_requests_left_out_fails(self):
        self.box.end(cut=("signin", "u1"))
        self.assertEqual(self.judged(), ["no request's time was collected"])

    def test_a_kind_with_no_limit_fails(self):
        self.write(log((1, "signin", "u1", 1.1), (2, "newkind", "u1", 0.1)))
        self.read()
        self.assertEqual(self.judged(), ["newkind: a kind of request with no limit"])

    def test_a_request_that_never_ended_fails_unless_the_test_stopped_it(self):
        self.write(log((1, "signin", "u1", 1.1), (5, "passwd", "u1", None)))
        self.read()
        self.assertEqual(self.judged(), ["boot 1: passwd of u1 began and never ended"])

    def test_a_held_or_killed_request_is_left_out_and_counted(self):
        self.write(log((1, "signin", "u1", 1.1)))
        t0 = guest.time.time_ns()
        self.write(log((t0 + 1, "passwd", "u1", None), (t0 + 2, "update", "u1", None), (t0 + 3, "create", "u2", 99.0)))
        guest.note(t0, op="passwd", user="u1", what="killed")
        guest.note(t0, op="update", user="u1", what="held at step 1")
        guest.note(t0, op="create", user="u2", what="held at step 1")
        self.read()
        self.assertEqual(self.judged(), [])
        lines = "\n".join(request_times.judge(self.box.requests)[1])
        self.assertIn("1 killed", lines)
        self.assertEqual(lines.count("1 held at step 1"), 2)

    def test_a_request_that_ended_before_the_kill_is_judged(self):
        t0 = guest.time.time_ns()
        self.write(log((t0 + 1, "signin", "u1", 40.0)))
        guest.note(t0, op="signin", user="u1", what="killed")
        self.read()
        self.assertEqual(len(self.judged()), 1)

    def test_what_was_read_before_a_cut_is_kept_and_nothing_is_read_twice(self):
        self.write(log((1, "signin", "u1", 40.0)))
        self.read()
        self.write(log((2, "signout", "u1", 0.1)))
        self.write('{"t": "3", "event": "sta')
        self.read()
        self.box.end(cut=("passwd", "u1"))
        self.box.start()
        self.write(log((9, "signin", "u1", 1.0)), "w")
        self.read()
        bad = self.judged()
        self.assertEqual([r["op"] for r in self.box.requests], ["signin", "signout", "passwd", "signin"])
        self.assertEqual(len(bad), 1)
        self.assertIn("boot 1", bad[0])

    def test_two_entries_written_at_once_are_both_read(self):
        a, b = log((1, "signin", "u1", 40.0)).splitlines(), log((2, "create", "u2", 41.0)).splitlines()
        self.write(f"{a[0]}{b[0]}\n\n{b[1]}\n{a[1]}\n")
        self.read()
        self.assertEqual(len(self.judged()), 2)

    def test_a_line_that_cannot_be_read_fails(self):
        self.write(log((1, "signin", "u1", 1.0)) + '{"event": "end", "op": "cre\n')
        self.read()
        self.assertEqual(self.judged(), ["a line that cannot be read: a kind of request with no limit"])

    def test_a_request_that_ends_after_a_reading(self):
        self.write(log((1, "signin", "u1", 1.0), (2, "create", "u2", None)))
        self.read()
        self.write(json.dumps({"t": "9", "started": "2", "event": "end", "op": "create", "user": "u2", "ok": True, "seconds": 60}) + "\n")
        self.read()
        self.assertEqual(len(self.judged()), 1)

    def test_a_condition_has_its_own_row_or_the_plain_one(self):
        with guest.condition("programs that do not end when asked"):
            t = guest.time.time_ns()
        with guest.condition("a condition with no row"):
            t2 = guest.time.time_ns()
        self.write(log((t, "signout", "u1", 5.3), (t2, "signin", "u1", 1.0)))
        self.read()
        self.assertEqual(self.judged(), [])
        self.assertEqual(request_times.row(self.box.requests[0], request_times.LIMITS), ("signout", "programs that do not end when asked"))
        self.assertEqual(request_times.row(self.box.requests[1], request_times.LIMITS), ("signin", ""))

    def test_a_limit_above_10_s_is_a_row_of_its_own_with_its_reason(self):
        for (kind, condition), (seconds, why) in request_times.LIMITS.items():
            self.assertTrue(why, kind)
            if seconds > 10:
                self.assertTrue(condition, kind)
                self.assertLess(request_times.LIMITS[kind, ""][0], seconds)

    def test_main_is_beside_and_not_judged(self):
        one = {"part": "X", "boot": 1, "t": 1, "op": "signin", "user": "u1", "ok": True, "seconds": 1.0, "error": ""}
        bad, lines = request_times.judge([one], main=[{**one, "seconds": 99.0}])
        self.assertEqual(bad, [])
        self.assertIn("99.00", lines[1])


if __name__ == "__main__":
    unittest.main()
