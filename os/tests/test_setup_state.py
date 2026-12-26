#!/usr/bin/env python3
"""Unit tests of os/files/setup-rights/rouge-setup-state (task T1757): what of
the installer stick's file is offered to the setup, how that file is read, and
what goes once there is an account. Everything it touches is in a temporary
folder.

    python3 -I os/tests/test_setup_state.py
"""
import contextlib
import json
import os
import shutil
import tempfile
import types
import unittest

FILES = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "files")


def load(path, name):
    m = types.ModuleType(name)
    with open(os.path.join(FILES, path), encoding="utf-8") as f:
        exec(compile(f.read(), path, "exec"), m.__dict__)
    return m


class Case(unittest.TestCase):
    def setUp(self):
        self.tmp = tempfile.mkdtemp(prefix="rouge-setup-state-test.")
        self.addCleanup(shutil.rmtree, self.tmp)
        self.s = load("setup-rights/rouge-setup-state", "rouge_setup_state")
        self.s.log = lambda *a: None
        for name in ("FETCHED", "SUGGESTIONS", "PROGRESS", "COMPUTER", "ACCOUNTS", "EFIVARS"):
            setattr(self.s, name, os.path.join(self.tmp, name.lower()))
        self.esp = os.path.join(self.tmp, "esp")
        os.makedirs(os.path.join(self.esp, "loader", "rouge"))
        self.stick = os.path.join(self.esp, "loader", "rouge", "setup.json")

        @contextlib.contextmanager
        def esp():
            yield self.esp

        self.s.esp_mounted = esp

        # The image's own lists, made up.
        self.checks = load("computer/rouge-computer", "rouge_computer")
        self.checks.ZONES = os.path.join(self.tmp, "zoneinfo")
        self.checks.SYMBOLS = os.path.join(self.tmp, "symbols")
        self.checks.charset = lambda name: "UTF-8" if name in ("de_DE.UTF-8", "fr_FR.UTF-8") else None
        for zone in ("Europe/Berlin", "Etc/UTC"):
            os.makedirs(os.path.join(self.checks.ZONES, os.path.dirname(zone)), exist_ok=True)
            with open(os.path.join(self.checks.ZONES, zone), "wb") as f:
                f.write(b"TZif2")
        os.mkdir(self.checks.SYMBOLS)
        for layout, variant in (("de", "nodeadkeys"), ("us", "intl")):
            with open(os.path.join(self.checks.SYMBOLS, layout), "w") as f:
                f.write(f'partial xkb_symbols "{variant}" {{}};\n')

    def offered(self, said):
        data = said if isinstance(said, bytes) else json.dumps(said).encode()
        return self.s.suggestions(data, self.checks)

    def test_what_the_stick_was_told_is_offered(self):
        said = {"version": 1, "language": "de_DE.UTF-8", "keyboard": {"layout": "de,us", "variant": "nodeadkeys"},
                "timeZone": "Etc/UTC", "accessibility": {"largerText": True, "moreContrast": False}}
        self.assertEqual(self.offered(said), said)
        self.assertEqual(self.offered({"version": 1, "keyboard": {"layout": "us"}}),
                         {"version": 1, "keyboard": {"layout": "us", "variant": ""}})

    def test_each_value_stands_alone(self):
        for key, value in (("language", "xx_XX.UTF-8"), ("language", "de_DE.UTF-8\nLC_ALL=x"), ("language", 7),
                           ("language", "a" * 65), ("keyboard", {"layout": "zz", "variant": ""}), ("keyboard", "de"),
                           ("keyboard", {"layout": "de", "variant": "nope"}), ("keyboard", {"variant": ""}),
                           ("timeZone", "../../etc/passwd"), ("timeZone", "Mars/Base"), ("timeZone", None)):
            said = {"version": 1, "language": "fr_FR.UTF-8", "timeZone": "Europe/Berlin", key: value}
            got = self.offered(said)
            self.assertEqual(got, {k: v for k, v in said.items() if k != key}, f"{key}: {value!r}")

    def test_no_free_text_and_no_other_key(self):
        self.assertEqual(self.offered({"version": 1, "hostname": "x", "network": {"psk": "y"}, "note": "z",
                                       "accessibility": {"largerText": "yes", "lessMotion": 1, "say": "hello"}}),
                         {"version": 1})

    def test_a_file_that_is_not_one_is_nothing(self):
        for data in (b"", b"[1]", b'{"version":2,"timeZone":"Etc/UTC"}', b'{"timeZone":"Etc/UTC"}', b"\xff\xfe", b"{",
                     b'{"version":1,"a":{"b":{"c":{}}},"timeZone":"Etc/UTC"}', b"[" * 4096):
            self.assertEqual(self.offered(data), {"version": 1}, data[:40])
        self.assertEqual(self.s.depth('{"a":"[[[[","b":{"c":1}}'), 2)

    def read(self):
        self.s.fetch()
        try:
            with open(self.s.FETCHED, "rb") as f:
                return f.read()
        except FileNotFoundError:
            return None

    def test_only_a_small_regular_file_with_one_name_is_read(self):
        self.assertIsNone(self.read())
        with open(self.stick, "wb") as f:
            f.write(b"x" * 4096)
        self.assertEqual(self.read(), b"x" * 4096)
        with open(self.stick, "ab") as f:
            f.write(b"x")
        self.assertIsNone(self.read())
        os.unlink(self.stick)
        other = os.path.join(self.tmp, "other")
        with open(other, "w") as f:
            f.write("{}")
        for make in (lambda: os.symlink(other, self.stick), lambda: os.link(other, self.stick),
                     lambda: os.mkfifo(self.stick), lambda: os.mkdir(self.stick)):
            make()  # each needs the name free
            self.assertIsNone(self.read())
            (os.rmdir if os.path.isdir(self.stick) and not os.path.islink(self.stick) else os.unlink)(self.stick)
        # Nor a folder on the way that is a link.
        os.rename(os.path.join(self.esp, "loader"), os.path.join(self.tmp, "real"))
        os.symlink(os.path.join(self.tmp, "real"), os.path.join(self.esp, "loader"))
        with open(os.path.join(self.tmp, "real", "rouge", "setup.json"), "w") as f:
            f.write("{}")
        self.assertIsNone(self.read())

    def test_something_is_always_written(self):
        self.s.computers_checks = lambda: self.checks
        self.s.suggest()
        with open(self.s.SUGGESTIONS) as f:
            self.assertEqual(json.load(f), {"version": 1})

    def test_only_an_account_empties_the_setup(self):
        os.makedirs(os.path.join(self.s.PROGRESS, "a"))
        outside = os.path.join(self.tmp, "outside")
        os.mkdir(outside)
        with open(os.path.join(outside, "kept"), "w") as f:
            f.write("x")
        for name in (os.path.join(self.s.PROGRESS, "progress.json"), self.s.SUGGESTIONS, self.stick):
            with open(name, "w") as f:
                f.write("{}")
        os.symlink(outside, os.path.join(self.s.PROGRESS, "link"))
        for state in ("new", "no-account", "unavailable"):
            self.s.computer = lambda: state
            self.s.over()
            self.assertEqual(sorted(os.listdir(self.s.PROGRESS)), ["a", "link", "progress.json"], state)
            self.assertTrue(os.path.exists(self.stick), state)
        self.s.computer = lambda: "not-new"
        self.s.over()
        self.assertEqual(os.listdir(self.s.PROGRESS), [])
        self.assertFalse(os.path.exists(self.stick))
        self.assertFalse(os.path.exists(self.s.SUGGESTIONS))
        self.assertEqual(os.listdir(outside), ["kept"])
        self.s.over()

    def test_what_the_service_cannot_say_is_unavailable(self):
        self.assertEqual(self.s.computer(), "unavailable")
        for answer, word in (('{"ok":true,"computer":"new"}', "new"), ('{"ok":false}', "unavailable"), ("x", "unavailable")):
            with open(self.s.ACCOUNTS, "w") as f:
                f.write(f"#!/bin/sh\necho '{answer}'\n")
            os.chmod(self.s.ACCOUNTS, 0o755)
            self.assertEqual(self.s.computer(), word, answer)


if __name__ == "__main__":
    unittest.main()
