#!/usr/bin/env python3
"""Tests of request_times.py (task T1117): a slow request of any kind fails
its part, and nothing is left out silently. Run with
`python3 -m unittest test_request_times` in os/tests; nothing here starts a
machine."""
import json
import os
import re
import sys
import tempfile
import unittest
from unittest import mock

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
                          "ok": True, "seconds": seconds, "limit": request_times.limit(op) if op in KINDS else None,
                          "steps": {"committing": round(seconds * 0.9, 3), "sync": 0.01}})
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
        self.box.add({**json.loads(json.dumps(guest.cmd_requests(self.box.next))), "unsaid": []})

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

    def test_the_service_has_the_same_limits(self):
        # os/accounts/src/slow.rs: its journal names what fails here.
        with open(os.path.join(os.path.dirname(os.path.abspath(__file__)), "../accounts/src/slow.rs")) as f:
            text = f.read()
        table = re.search(r"const LIMITS: .*?\n\];", text, re.S)[0]
        self.assertEqual(dict(re.findall(r'\("([a-z-]+)", (\d+)\)', table)),
                         {kind: str(s) for (kind, condition), (s, _) in request_times.LIMITS.items() if not condition})
        self.assertEqual(re.search(r"const GIVEN: u64 = (\d+);", text)[1], str(request_times.LIMITS["signout", request_times.GIVEN][0]))

    def test_a_time_over_its_limit_says_how_fast_the_machine_was(self):
        host = {"before": 0.4, "after": 0.8, "steal": 3.5}
        slow = [{"part": "X", "boot": 1, "t": 1, "op": "signin", "user": "u1", "ok": True, "seconds": 40.0, "error": ""}]
        bad, lines = request_times.judge(slow, host=host)
        said = f"the machine's fixed computing took {0.8 / request_times.USUAL:.1f} times its usual time, 3.5 % of its time taken away"
        self.assertEqual(len(bad), 1)
        self.assertIn(said, bad[0])
        self.assertEqual(lines[-1], said)
        # The machine's speed changes no verdict.
        fast = [dict(slow[0], seconds=1.0)]
        self.assertEqual(request_times.judge(fast, host=host)[0], [])

    def test_the_machine_is_read_before_and_after(self):
        self.addCleanup(setattr, request_times, "BEFORE", None)
        request_times.BEFORE = None
        self.assertIsNone(request_times.host_end())
        request_times.host_begin()
        host = request_times.host_end()
        self.assertGreater(host["before"], 0)
        self.assertGreater(host["after"], 0)
        with tempfile.TemporaryDirectory() as d:
            stat = os.path.join(d, "stat")
            with open(stat, "w") as f:
                f.write("cpu  10 0 10 70 0 0 0 10 5 0\ncpu0 1\n")
            self.assertEqual(request_times.ticks(stat), (10, 100))
            self.assertIsNone(request_times.ticks(stat + "-none"))

    def probe(self, writes, fault=None):
        """A probe that has made `writes`, (began, seconds): no thread."""
        disk = request_times.Disk("/nowhere")
        disk.writes, disk.fault = writes, fault
        return disk

    def test_a_time_over_its_limit_says_what_the_disk_did(self):
        slow = [{"part": "X", "boot": 1, "t": 1, "op": "signin", "user": "u1", "ok": True, "seconds": 40.0, "error": "",
                 "at": 1000.0}]
        # The second of the four stood still from just before the request into
        # it; the first and the last are outside its seconds.
        disk = self.probe([(980.0, 9.0), (996.5, 12.3), (1020.0, 0.004), (1041.0, 8.0)])
        bad, lines = request_times.judge(slow, disk=disk)
        self.assertEqual(len(bad), 1)
        self.assertIn("the slowest of 2 small writes to the disk in those seconds and 3 s before took 12.300 s", bad[0])
        self.assertEqual(lines[-1], "the disk under the test machines: 4 small writes, the middle one 9.000 s, the slowest 12.300 s")
        # What the disk did changes no verdict, either way.
        self.assertEqual(request_times.judge([dict(slow[0], seconds=1.0)], disk=disk)[0], [])
        self.assertEqual(len(request_times.judge(slow, disk=self.probe([(1001.0, 0.003)]))[0]), 1)

    def test_a_disk_that_was_not_read_is_said(self):
        r = {"at": 1000.0, "seconds": 40.0}
        self.assertIn("not known, no small write was made in those seconds (No space left)",
                      self.probe([], "No space left").beside(r))
        self.assertIn("not matched", self.probe([]).beside({"seconds": 40.0}))
        self.assertEqual(self.probe([]).summary(), "the disk under the test machines: not known")

    def test_a_write_that_the_disk_still_holds_counts(self):
        disk = self.probe([])
        now = request_times.time.time()
        disk.busy = (now - 20, request_times.time.monotonic() - 20)
        self.assertRegex(disk.beside({"at": now - 15, "seconds": 14.0}), r"of 1 small writes .* took over 2\d\.\d{3} s")

    def test_the_probe_writes_beside_the_disks_and_never_raises(self):
        with tempfile.TemporaryDirectory() as d:
            disk = request_times.Disk(d, every=0.01).start()
            end = request_times.time.monotonic() + 10
            while len(disk.seen()) < 3 and request_times.time.monotonic() < end:
                request_times.time.sleep(0.01)
            disk.stop()
            self.assertGreaterEqual(len(disk.writes), 3)
            self.assertIsNone(disk.fault)
            self.assertEqual(os.path.getsize(os.path.join(d, "disk-probe")), 4096)
            gone = request_times.Disk(os.path.join(d, "none")).start()
            gone.stop()
            self.assertIn("No such file", gone.summary())

    def test_a_request_is_placed_on_the_runners_clock(self):
        self.write(log((5_000_000_000, "signin", "u1", 40.0)))
        res = {**guest.cmd_requests(self.box.next), "unsaid": [], "now": 50_000_000_000}
        self.box.add(res, read=1000.0)
        self.assertEqual(self.box.requests[0]["at"], 955.0)

    def test_a_slow_request_is_named_with_its_steps_and_so_is_the_slowest_sign_in(self):
        self.write(log((1, "signin", "u1", 40.0), (2, "signin", "u2", 3.0), (3, "signin", "u3", 4.0), (4, "create", "u3", 6.0)))
        self.read()
        self.assertIn(": committing 36.00 s, other 3.99 s", self.judged()[0])
        requests = [r for r in self.box.requests if r["user"] != "u1"]
        lines = request_times.judge(requests)[1]
        self.assertEqual([x for x in lines if x.startswith("the slowest")],
                         ["the slowest sign-in, of u3 (X, boot 1), 4.00 s: committing 3.60 s, other 0.39 s"])

    def test_the_journal_says_which_requests_were_slow_and_no_others(self):
        ops = log((1, "signin", "u1", 1.1), (2, "create", "u2", 34.12), (3, "signout", "u1", 5.04), (4, "signout", "u1", 0.1))
        create = '"create" "u2": slow, 34.1 s (limit 7 s): waiting for the space lock 30.6 s, other 3.5 s'
        signout = '"signout" "u1": slow, 5.0 s (limit 5 s): ending the programs 5.0 s, other 0.0 s'
        self.assertEqual(guest.differ(ops, [create, signout]), [])
        self.assertEqual(guest.differ(ops, [create]), ['not in the journal: "signout" "u1": slow, 5.0 s (limit 5 s)'])
        self.assertEqual(guest.differ(ops, [create, signout, signout]), ['in the journal only: "signout" "u1": slow, 5.0 s (limit 5 s)'])

    def test_a_request_that_ends_between_the_two_readings_is_no_fault(self):
        self.write(log((1, "create", "u2", 34.12), (2, "signin", "u1", 40.0))[:-1])  # the last line is still being written
        said = ['"create" "u2": slow, 34.1 s (limit 7 s): other 34.1 s']
        missing = ['not in the journal: "create" "u2": slow, 34.1 s (limit 7 s)']
        for readings, result in ([said], []), ([[], [], [], said], []), ([[]] * 4, missing):
            with self.subTest(readings), mock.patch.object(guest.time, "sleep"), \
                    mock.patch.object(guest, "journal_of_slow", side_effect=readings) as journal:
                self.assertEqual(guest.unsaid(), result)
                self.assertEqual(journal.call_count, len(readings))

    def test_a_journal_that_cannot_be_read_is_not_an_empty_one(self):
        d = os.path.dirname(guest.OPS_LOG)
        with open(f"{d}/journalctl", "w") as f:
            f.write("#!/bin/sh\n[ $1 = --sync ] || { echo no journal >&2; exit 1; }\n")
        os.chmod(f"{d}/journalctl", 0o755)
        with mock.patch.object(guest.time, "sleep"), mock.patch.dict(os.environ, PATH=f"{d}:{os.environ['PATH']}"):
            wrong = guest.unsaid()
        self.assertEqual(len(wrong), 1)
        self.assertIn("no journal", wrong[0])

    def test_what_the_journal_does_not_say_fails(self):
        self.write(log((1, "signin", "u1", 1.1)))
        self.read()
        self.box.unsaid = ["not in the journal: x"]
        self.assertEqual(self.judged(), ["boot 1: not in the journal: x"])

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
