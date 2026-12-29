#!/usr/bin/env python3
"""What the stick says when its screen cannot be shown (task T2512,
os/files/test-install/installer/rouge-setup-screen-failed): every sentence about
the computer must follow from what the installer's service said."""
import importlib.machinery
import importlib.util
import json
import os
import unittest
from unittest import mock

PATH = os.path.join(os.path.dirname(__file__), "..", "files", "test-install", "installer", "rouge-setup-screen-failed")
loader = importlib.machinery.SourceFileLoader("screen_failed", PATH)
failed = importlib.util.module_from_spec(importlib.util.spec_from_loader(loader.name, loader))
loader.exec_module(failed)


def state(name, untouched=True, windows=False, note=None):
    return {"state": name, "disk_untouched": untouched, "start_windows": windows,
            "note": note and {"code": "copying", "names": {}, "sentence": note}}


def text(s):
    return " ".join(failed.said(s))


class Said(unittest.TestCase):
    def test_nothing_began(self):
        self.assertIn("Nothing on it was changed.", text(state("idle")))

    def test_running(self):
        for untouched in (True, False):
            said = text(state("running", untouched))
            self.assertIn("Leave the computer on.", said)
            self.assertNotIn("changed", said)

    def test_no_answer(self):
        said = text(None)
        self.assertIn("not known", said)
        self.assertNotIn("changed", said)

    def test_installed(self):
        self.assertIn("The system was installed.", text(state("installed", False)))

    def test_failed(self):
        self.assertIn("Nothing on the disk was changed.", text(state("failed")))
        said = text(state("failed", False, note="Copying failed."))
        self.assertIn("is not installed", said)
        self.assertIn("Copying failed.", said)
        self.assertNotIn("Nothing", said)

    def test_windows(self):
        for name in ("installed", "failed"):
            self.assertIn("start Windows once", text(state(name, windows=True)))
            self.assertNotIn("Windows", text(state(name)))


def calls(*answers):
    """In place of varlinkctl: each call prints the next answer's records. The
    real one prints `{}` when its service goes away."""
    children = [mock.Mock(stdout=[f"\x1e{json.dumps(r)}\n" for r in a]) for a in answers]
    return mock.patch.object(failed.subprocess, "Popen", side_effect=children)


class Lost(unittest.TestCase):
    def test_the_service_ends_under_the_watcher(self):
        ended = state("failed", False)
        with calls([state("running"), {}], [ended]), mock.patch.object(failed.time, "sleep"):
            self.assertEqual(failed.end(), ended)

    def test_no_service(self):
        with calls([{}], [{}], [{}], [{}]), mock.patch.object(failed.time, "sleep"):
            self.assertIsNone(failed.now())

    def test_asked_again_while_the_service_starts_anew(self):
        with calls([{}], [{}], [state("idle")]), mock.patch.object(failed.time, "sleep") as sleep:
            self.assertEqual(failed.now(), state("idle"))
        self.assertEqual([c.args[0] for c in sleep.call_args_list], [1, 2])

    def test_a_call_that_took_long_is_not_made_again(self):
        with calls([{}]), mock.patch.object(failed.time, "monotonic", side_effect=[0, 180]):
            self.assertIsNone(failed.now())

    def test_each_loss_of_the_watch_has_its_own_tries(self):
        ended = state("failed", False)
        lost = [[state("running")], [{}], [{}]]
        with calls(*lost, *lost, [ended]), mock.patch.object(failed.time, "sleep"):
            self.assertEqual(failed.end(), ended)


if __name__ == "__main__":
    unittest.main()
