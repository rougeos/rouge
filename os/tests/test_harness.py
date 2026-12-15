#!/usr/bin/env python3
"""Tests of the accounts harness's own rules (spec 26 section 12): how a
reply is read, when a password counts as refused, when an interruption
counts. Run with `python3 -m unittest test_harness` in os/tests; nothing
here starts a machine.

Written after the second crash-consistency review (finding 9), which
reproduced each case below against the harness by mocking the client."""

import importlib.util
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


class Landing(unittest.TestCase):
    def kill(self, ns, delivered=True):
        return {"ns": ns, "done_ns": ns + 1, "delivered": delivered}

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

    def test_a_power_cut_after_a_reply_does_not_count(self):
        text = b"AGMARK 1 OP START Ppower-1 passwd u1\nAGMARK 2 OP CUT Ppower-1\nAGMARK 3 OP END Ppower-1 ok 4.8\n"
        self.assertFalse(host.power_landed(text, "Ppower-1"))

    def test_a_power_cut_with_no_reply(self):
        text = b"AGMARK 1 OP START Ppower-1 passwd u1\nAGMARK 2 OP CUT Ppower-1\n"
        self.assertTrue(host.power_landed(text, "Ppower-1"))
        # Another request's reply does not count against it.
        self.assertTrue(host.power_landed(text + b"AGMARK 3 OP END Ppower-10 ok 1\n", "Ppower-1"))

    def test_no_cut_asked_for(self):
        self.assertFalse(host.power_landed(b"AGMARK 1 OP START Ppower-1 passwd u1\n", "Ppower-1"))


if __name__ == "__main__":
    unittest.main()
