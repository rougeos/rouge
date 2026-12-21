#!/usr/bin/env python3
"""Unit tests of os/files/bootc/rouge-staged-entries (task T270): what it
removes from a folder laid out as the EFI partition, and what it leaves.
In a VM: os/tests/updates.py, P-clean (a planted torn folder, a real
staged update).

    python3 -I os/tests/test_staged_entries.py
"""
import importlib.machinery
import importlib.util
import os
import tempfile
import unittest

TOOL = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "files", "bootc", "rouge-staged-entries")
_loader = importlib.machinery.SourceFileLoader("staged_entries", TOOL)
S = importlib.util.module_from_spec(importlib.util.spec_from_loader("staged_entries", _loader))
_loader.exec_module(S)


def touch(path, data=b""):
    os.makedirs(os.path.dirname(path), exist_ok=True)
    with open(path, "wb") as f:
        f.write(data)


class Clean(unittest.TestCase):
    def esp(self, t):
        touch(t + "/loader/entries/bootc_rouge-0.1-1.conf", b"title x\n")
        touch(t + "/loader/loader.conf", b"#\n")
        touch(t + "/EFI/Linux/bootc/bootc_composefs-x.efi", b"uki")

    def kept(self, t):
        for p in ("loader/entries/bootc_rouge-0.1-1.conf", "loader/loader.conf", "EFI/Linux/bootc/bootc_composefs-x.efi"):
            self.assertTrue(os.path.isfile(os.path.join(t, p)), p)

    def test_removes_the_folder_and_its_files(self):
        with tempfile.TemporaryDirectory() as t:
            self.esp(t)
            touch(t + "/loader/entries.staged/bootc_rouge-0.1-1.conf")
            touch(t + "/loader/entries.staged/f3e10489-aa77-444b-81eb-2c15fef99812", b"x" * 282)
            S.clean(t)
            self.assertFalse(os.path.exists(t + "/loader/entries.staged"))
            self.kept(t)

    def test_nothing_to_do(self):
        with tempfile.TemporaryDirectory() as t:
            self.esp(t)
            S.clean(t)
            self.kept(t)

    def test_no_link_followed(self):
        with tempfile.TemporaryDirectory() as t:
            self.esp(t)
            touch(t + "/elsewhere/keep.conf")
            os.symlink(t + "/elsewhere", t + "/loader/entries.staged")
            with self.assertRaises(OSError):
                S.clean(t)
            self.assertTrue(os.path.isfile(t + "/elsewhere/keep.conf"))
        with tempfile.TemporaryDirectory() as t:
            self.esp(t)
            touch(t + "/elsewhere/keep.conf")
            touch(t + "/loader/entries.staged/a.conf")
            os.symlink(t + "/elsewhere/keep.conf", t + "/loader/entries.staged/b.conf")
            S.clean(t)
            self.assertTrue(os.path.isfile(t + "/elsewhere/keep.conf"))
            self.assertEqual(os.listdir(t + "/loader/entries.staged"), ["b.conf"])

    def test_a_subfolder_is_left(self):
        with tempfile.TemporaryDirectory() as t:
            self.esp(t)
            touch(t + "/loader/entries.staged/sub/x.conf")
            touch(t + "/loader/entries.staged/a.conf")
            S.clean(t)
            self.assertEqual(sorted(os.listdir(t + "/loader/entries.staged")), ["sub"])
            self.assertTrue(os.path.isfile(t + "/loader/entries.staged/sub/x.conf"))

    def test_staged_means_nothing_done(self):
        with tempfile.TemporaryDirectory() as t:
            S.STAGED = t + "/staged-deployment"
            touch(S.STAGED, b"{}")
            self.assertEqual(S.main(), 0)


if __name__ == "__main__":
    unittest.main(verbosity=1)
