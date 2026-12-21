#!/usr/bin/env python3
"""Tests of the accounts harness's own rules (spec 26 section 12): how a
reply is read, when a password counts as refused, when an interruption
counts. Run with `python3 -m unittest test_harness` in os/tests; nothing
here starts a machine.

Written after the second crash-consistency review (finding 9), which
reproduced each case below against the harness by mocking the client."""

import importlib.util
import json
import os
import sys
import unittest

sys.dont_write_bytecode = True

HERE = os.path.dirname(os.path.abspath(__file__))


def load(name, file):
    spec = importlib.util.spec_from_file_location(name, os.path.join(HERE, file))
    m = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(m)
    return m


guest = load("accounts_guest", "accounts-guest.py")
host = load("accounts_host", "accounts.py")
sys.path.insert(0, HERE)  # integrity.py imports integrity_groups from its own folder
integ = load("integrity_host", "integrity.py")


class Replies(unittest.TestCase):
    def test_a_refused_password(self):
        r = guest.parse_reply('{"ok": false, "error": "BadPassword: no key slot of u1 accepts it"}', 1)
        self.assertTrue(guest.wrong_password(r))

    def test_a_truncated_reply_is_not_a_refusal(self):
        # The case the review reproduced: the text contains BadPassword but
        # is not a whole answer.
        r = guest.parse_reply('{"ok": false, "error": "BadPassword: no key sl', 1)
        self.assertFalse(r.get("parsed"))
        self.assertIn("BadPassword", r["error"])
        self.assertFalse(guest.wrong_password(r))

    def test_an_io_error_is_not_a_refusal(self):
        r = guest.parse_reply('{"ok": false, "error": "open /dev/loop3: Input/output error (os error 5)"}', 1)
        self.assertFalse(guest.wrong_password(r))

    def test_bad_password_inside_another_error_is_not_a_refusal(self):
        r = guest.parse_reply('{"ok": false, "error": "NoDiskSpace: after BadPassword: retry"}', 1)
        self.assertFalse(guest.wrong_password(r))

    def test_not_an_answer(self):
        for out in ['["BadPassword: x"]', '{"error": "BadPassword: x"}', '{"ok": "no", "error": "BadPassword: x"}',
                    '{"ok": false}', "", "BadPassword: x"]:
            r = guest.parse_reply(out, 1)
            self.assertFalse(guest.wrong_password(r), out)

    def test_success(self):
        r = guest.parse_reply('{"ok": true, "seconds": 1.2}', 0)
        self.assertTrue(r.get("parsed"))
        self.assertFalse(guest.wrong_password(r))


class NoTpmWaits(unittest.TestCase):
    """D3's limit on the waits (integrity.py, no_tpm_waits_ok)."""

    def test_the_start_that_makes_the_area_may_take_its_time(self):
        # Base run 50729738121: the first start, with no wait for a TPM,
        # took 2.55 s in the area's unit because it made the area.
        self.assertTrue(integ.no_tpm_waits_ok({"wait-id": 0.04, "wait-area": 2.55}))

    def test_a_slow_runner_is_not_a_wait(self):
        # Base run 50761201774: later starts that waited for nothing took
        # 2.02 and 2.12 s on a loaded runner.
        self.assertTrue(integ.no_tpm_waits_ok({"wait-id": 0.04, "wait-area": 2.12}))
        self.assertTrue(integ.no_tpm_waits_ok({"wait-id": 1.9, "wait-area": 0.56}))

    def test_a_wait_for_a_tpm_fails_at_any_start(self):
        # What the image did before: 5 s in the machine ID's step, 10 s in the area's.
        self.assertFalse(integ.no_tpm_waits_ok({"wait-id": 5.03, "wait-area": 0.5}))
        self.assertFalse(integ.no_tpm_waits_ok({"wait-id": 0.04, "wait-area": 12.1}))
        self.assertFalse(integ.no_tpm_waits_ok({"wait-id": 0.04, "wait-area": 10.2}))

    def test_a_wait_that_was_not_measured_fails(self):
        self.assertFalse(integ.no_tpm_waits_ok({"wait-id": None, "wait-area": 0.5}))
        self.assertFalse(integ.no_tpm_waits_ok({"wait-id": 0.04}))


class Landing(unittest.TestCase):
    def kill(self, ns, delivered=True, sent=None):
        return {"ns": ns, "sent_ns": ns + 1 if sent is None else sent, "done_ns": ns + 2, "delivered": delivered}

    def test_a_kill_during_a_request_that_then_failed(self):
        self.assertTrue(guest.landed("kill", 100, 200, self.kill(150), ok=False))

    def test_a_kill_after_an_early_failure_does_not_count(self):
        # The order the review saw: START, END fail, KILL.
        self.assertFalse(guest.landed("kill", 100, 200, self.kill(250), ok=False))

    def test_a_kill_before_the_request_does_not_count(self):
        self.assertFalse(guest.landed("kill", 100, 200, self.kill(50), ok=False))

    def test_a_kill_that_failed_does_not_count(self):
        self.assertFalse(guest.landed("kill", 100, 200, self.kill(150, delivered=False), ok=False))

    def test_a_kill_not_carried_out_does_not_count(self):
        self.assertFalse(guest.landed("kill", 100, 200, {"ns": 150}, ok=False))

    def test_a_request_that_succeeded_despite_the_kill_does_not_count(self):
        self.assertFalse(guest.landed("kill", 100, 200, self.kill(150), ok=True))

    def test_a_restart_during_a_request_counts_whatever_the_request_did(self):
        self.assertTrue(guest.landed("restart", 100, 200, self.kill(150), ok=True))
        self.assertFalse(guest.landed("restart", 100, 200, self.kill(250), ok=True))
        self.assertFalse(guest.landed("restart", 100, 200, self.kill(150, delivered=False), ok=True))

    def test_a_kill_sent_after_the_request_ended_does_not_count(self):
        # Chosen during the request, the signal sent after it ended.
        self.assertFalse(guest.landed("kill", 100, 200, self.kill(150, sent=250), ok=False))
        self.assertFalse(guest.landed("kill", 100, 200, {"ns": 150, "done_ns": 160, "delivered": True}, ok=False))

    def cut(self, inflight, froze, opid="Ppower-1"):
        return f"AGMARK 1 OP START {opid} passwd u1\nAGMARK 2 OP CUT {opid} inflight={inflight} froze={froze}\n".encode()

    def test_a_power_cut_after_a_reply_does_not_count(self):
        text = self.cut(1, 1) + b"AGMARK 3 OP END Ppower-1 ok 4.8\n"
        self.assertFalse(host.power_landed(text, "Ppower-1"))

    def test_a_power_cut_with_the_request_in_flight(self):
        text = self.cut(1, 1)
        self.assertTrue(host.power_landed(text, "Ppower-1"))
        # Another request's reply does not count against it.
        self.assertTrue(host.power_landed(text + b"AGMARK 3 OP END Ppower-10 ok 1\n", "Ppower-1"))

    def test_a_power_cut_after_the_service_answered_does_not_count(self):
        # The service had written its end (and replied); the guest had not
        # yet written OP END.
        self.assertFalse(host.power_landed(self.cut(0, 1), "Ppower-1"))

    def test_a_power_cut_before_the_request_reached_the_service_does_not_count(self):
        self.assertFalse(host.power_landed(self.cut(0, 1), "Ppower-1"))

    def test_a_power_cut_without_a_freeze_does_not_count_and_is_noted(self):
        text = self.cut(1, 0)
        self.assertFalse(host.power_landed(text, "Ppower-1"))
        self.assertEqual([e["kind"] for e in host.cut_events(True, text, "Ppower-1")], ["info-freeze-failed"])
        self.assertEqual([e["kind"] for e in host.cut_events(True, self.cut(0, 1), "Ppower-1")], ["info-cut-not-in-flight"])
        self.assertEqual(host.cut_events(True, self.cut(1, 1), "Ppower-1"), [])
        self.assertEqual([e["kind"] for e in host.cut_events(False, b"", "Ppower-1")], ["harness-no-cut-mark"])

    def test_what_a_random_cut_says_about_the_password(self):
        ended = b"AGMARK 3 OP END Ppower-1 ok 4.8\n"
        # The change was answered "done" before the cut: the new password
        # must open, whatever the mark says.
        for mark in (self.cut(1, 1), self.cut(0, 1), self.cut(0, 0)):
            self.assertEqual(host.expect_after_random_cut(True, mark + ended, "Ppower-1"), "new")
        # In flight and frozen: either password may be the one that opens.
        self.assertEqual(host.expect_after_random_cut(True, self.cut(1, 1), "Ppower-1"), "either")
        # Frozen and not in flight, with no answer seen: the request had
        # ended, or had not reached the service yet. Not known which.
        self.assertEqual(host.expect_after_random_cut(True, self.cut(0, 1), "Ppower-1"), "either")
        # The freeze failed: the service went on running until the cut, so
        # nothing is known about where the change was (base run 50715503741
        # expected the new password here, and the old one opened).
        self.assertEqual(host.expect_after_random_cut(True, self.cut(1, 0), "Ppower-1"), "either")
        # No mark, or a mark that cannot be read: nothing is known.
        self.assertEqual(host.expect_after_random_cut(False, b"", "Ppower-1"), "either")
        self.assertEqual(host.expect_after_random_cut(True, b"", "Ppower-1"), "either")
        # A change answered "failed", and another request's answer, say nothing.
        self.assertEqual(host.expect_after_random_cut(True, self.cut(0, 1) + b"AGMARK 3 OP END Ppower-1 fail 4.8\n",
                                                      "Ppower-1"), "either")
        self.assertEqual(host.expect_after_random_cut(True, self.cut(0, 1) + b"AGMARK 3 OP END Ppower-10 ok 1\n",
                                                      "Ppower-1"), "either")

    def test_another_requests_cut_mark_is_not_this_ones(self):
        self.assertFalse(host.power_landed(self.cut(1, 1, "Ppower-10"), "Ppower-1"))
        self.assertIsNone(host.cut_mark(self.cut(1, 1, "Ppower-10"), "Ppower-1"))

    def test_no_cut_asked_for(self):
        self.assertFalse(host.power_landed(b"AGMARK 1 OP START Ppower-1 passwd u1\n", "Ppower-1"))


class InFlight(unittest.TestCase):
    """The guest's reading of the service's ops.log, frozen."""

    def log(self, *events):
        return "\n".join(json.dumps(e) for e in events) + "\n"

    def test_started_not_ended(self):
        text = self.log({"t": "150", "event": "start", "op": "passwd", "user": "u1"})
        self.assertTrue(guest.inflight(text, "passwd", "u1", 100))

    def test_ended_before_the_cut(self):
        text = self.log({"t": "150", "event": "start", "op": "passwd", "user": "u1"},
                        {"t": "180", "started": "150", "event": "end", "op": "passwd", "user": "u1", "ok": True})
        self.assertFalse(guest.inflight(text, "passwd", "u1", 100))

    def test_not_yet_received(self):
        # Only an earlier request of the same kind, ended.
        text = self.log({"t": "50", "event": "start", "op": "passwd", "user": "u1"},
                        {"t": "60", "started": "50", "event": "end", "op": "passwd", "user": "u1"})
        self.assertFalse(guest.inflight(text, "passwd", "u1", 100))

    def test_an_earlier_request_left_unended_does_not_count(self):
        # Started before this request (its service was killed).
        text = self.log({"t": "50", "event": "start", "op": "passwd", "user": "u1"})
        self.assertFalse(guest.inflight(text, "passwd", "u1", 100))

    def test_another_user_or_op(self):
        text = self.log({"t": "150", "event": "start", "op": "passwd", "user": "u2"},
                        {"t": "160", "event": "start", "op": "signin", "user": "u1"})
        self.assertFalse(guest.inflight(text, "passwd", "u1", 100))

    def test_a_torn_last_line_is_ignored(self):
        text = self.log({"t": "150", "event": "start", "op": "passwd", "user": "u1"}) + '{"t": "190", "started": "15'
        self.assertTrue(guest.inflight(text, "passwd", "u1", 100))


if __name__ == "__main__":
    unittest.main()
