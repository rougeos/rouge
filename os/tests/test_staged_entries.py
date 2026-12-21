#!/usr/bin/env python3
"""Unit tests of os/files/bootc/rouge-staged-entries (task T270): what it
removes from a folder laid out as the EFI partition, what it leaves, and
when it does nothing at all. In a VM: os/tests/updates.py, P-clean. The
state where loader/entries and loader/entries.staged are one folder was
built on a real FAT image (its two directory entries edited to one
cluster): the cleaner leaves it, by its contents and by FIBMAP; here the
same rule is checked with two folders holding the same files.

    python3 -I os/tests/test_staged_entries.py
"""
import errno
import importlib.machinery
import importlib.util
import os
import tempfile
import unittest
from unittest import mock

TOOL = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "files", "bootc", "rouge-staged-entries")
_loader = importlib.machinery.SourceFileLoader("staged_entries", TOOL)
S = importlib.util.module_from_spec(importlib.util.spec_from_loader("staged_entries", _loader))
_loader.exec_module(S)

UKI = "EFI/Linux/bootc/bootc_composefs-aaaa.efi"
# open(O_DIRECTORY | O_NOFOLLOW) on a link to a folder: ENOTDIR (Linux and
# macOS alike).
LINK_ERRNO = errno.ENOTDIR
LIVE = f"title Rouge\nversion 1\nefi /{UKI}\n".encode()


def touch(path, data=b""):
    os.makedirs(os.path.dirname(path), exist_ok=True)
    with open(path, "wb") as f:
        f.write(data)


def tree(t):
    """{relative path: bytes} of every file under T, links as 'LINK -> target'."""
    out = {}
    for d, dirs, files in os.walk(t):
        for n in dirs + files:
            p = os.path.join(d, n)
            rel = os.path.relpath(p, t)
            if os.path.islink(p):
                out[rel] = f"LINK -> {os.readlink(p)}".encode()
            elif os.path.isfile(p):
                out[rel] = open(p, "rb").read()
    return out


class Base(unittest.TestCase):
    def setUp(self):
        self.t = tempfile.mkdtemp()
        self.addCleanup(lambda: __import__("shutil").rmtree(self.t))
        touch(f"{self.t}/{UKI}", b"MZ" + b"u" * 100)
        touch(f"{self.t}/loader/entries/bootc_rouge-1.conf", LIVE)
        touch(f"{self.t}/loader/loader.conf", b"timeout 3\n")
        self.sync = mock.patch.object(S, "sync_partition").start()
        self.addCleanup(mock.patch.stopall)

    def clean(self):
        top = os.open(self.t, os.O_RDONLY | os.O_DIRECTORY)
        try:
            S.clean(top)
        finally:
            os.close(top)

    def kept(self, before, but=()):
        """Everything but the paths in BUT is byte for byte as before."""
        after = tree(self.t)
        want = {k: v for k, v in before.items() if not any(k == b or k.startswith(b + "/") for b in but)}
        self.assertEqual({k: v for k, v in after.items() if k in want or k not in before}, want)


class Removes(Base):
    def test_a_torn_staged_folder(self):
        touch(f"{self.t}/loader/entries.staged/bootc_rouge-2.conf")
        touch(f"{self.t}/loader/entries.staged/f3e10489-aa77-444b-81eb-2c15fef99812", b"x" * 282)
        before = tree(self.t)
        self.clean()
        self.assertFalse(os.path.lexists(f"{self.t}/loader/entries.staged"))
        self.kept(before, but=("loader/entries.staged",))
        self.sync.assert_called_once()

    def test_an_empty_staged_folder(self):
        os.makedirs(f"{self.t}/loader/entries.staged")
        before = tree(self.t)
        self.clean()
        self.assertFalse(os.path.lexists(f"{self.t}/loader/entries.staged"))
        self.kept(before, but=("loader/entries.staged",))


class Nothing(Base):
    def test_no_staged_folder(self):
        before = tree(self.t)
        self.clean()
        self.kept(before)
        self.sync.assert_not_called()

    def test_no_loader(self):
        __import__("shutil").rmtree(f"{self.t}/loader")
        before = tree(self.t)
        self.clean()
        self.kept(before)


class Leaves(Base):
    def leaves(self, why):
        before = tree(self.t)
        with self.assertRaises(S.Leave) as cm:
            self.clean()
        self.assertIn(why, str(cm.exception))
        self.kept(before)
        self.sync.assert_not_called()

    def staged(self):
        touch(f"{self.t}/loader/entries.staged/bootc_rouge-2.conf", b"title Rouge\nversion 2\n")

    def test_same_files_as_the_live_set(self):
        touch(f"{self.t}/loader/entries.staged/bootc_rouge-1.conf", LIVE)
        self.leaves("same files")

    def test_a_shared_first_block(self):
        self.staged()
        with mock.patch.object(S, "first_block", return_value=2838):
            self.leaves("starts on a block")

    def test_the_staged_folder_cannot_be_opened(self):
        # As a folder truncated by fsck.fat -a: opening it gives EIO.
        self.staged()
        real = os.open

        def eio(path, flags, *a, **kw):
            if path == "entries.staged":
                raise OSError(errno.EIO, "Input/output error", path)
            return real(path, flags, *a, **kw)
        with mock.patch.object(S.os, "open", side_effect=eio):
            self.leaves("cannot open loader/entries.staged")

    def test_no_live_conf(self):
        os.unlink(f"{self.t}/loader/entries/bootc_rouge-1.conf")
        self.staged()
        self.leaves("no .conf")

    def test_an_empty_live_conf(self):
        touch(f"{self.t}/loader/entries/bootc_rouge-0.conf")
        self.staged()
        self.leaves("empty or names nothing")

    def test_a_live_conf_naming_an_empty_uki(self):
        touch(f"{self.t}/{UKI}")
        self.staged()
        self.leaves("missing, empty or behind a link")

    def test_a_live_conf_naming_a_missing_uki(self):
        os.unlink(f"{self.t}/{UKI}")
        self.staged()
        self.leaves("missing, empty or behind a link")

    def test_a_live_conf_whose_uki_is_behind_a_link(self):
        touch(f"{self.t}/elsewhere/real.efi", b"MZ" + b"u" * 100)
        os.unlink(f"{self.t}/{UKI}")
        os.symlink(f"{self.t}/elsewhere/real.efi", f"{self.t}/{UKI}")
        self.staged()
        self.leaves("missing, empty or behind a link")

    def test_no_live_folder(self):
        __import__("shutil").rmtree(f"{self.t}/loader/entries")
        self.staged()
        self.leaves("cannot open loader/entries")

    def test_a_link_in_the_staged_folder(self):
        touch(f"{self.t}/elsewhere/keep.conf", b"keep")
        touch(f"{self.t}/loader/entries.staged/a.conf", b"x")
        os.symlink(f"{self.t}/elsewhere/keep.conf", f"{self.t}/loader/entries.staged/b.conf")
        self.leaves("not a regular file")

    def test_a_subfolder_in_the_staged_folder(self):
        touch(f"{self.t}/loader/entries.staged/sub/x.conf", b"x")
        touch(f"{self.t}/loader/entries.staged/a.conf", b"x")
        self.leaves("not a regular file")


class Links(Base):
    def test_the_staged_folder_is_a_link(self):
        touch(f"{self.t}/elsewhere/keep.conf", b"keep")
        os.symlink(f"{self.t}/elsewhere", f"{self.t}/loader/entries.staged")
        before = tree(self.t)
        with self.assertRaises(S.Leave) as cm:
            self.clean()
        self.assertIn("cannot open loader/entries.staged", str(cm.exception))
        self.assertIn(f"[Errno {LINK_ERRNO}]", str(cm.exception))
        self.kept(before)

    def test_loader_is_a_link(self):
        os.rename(f"{self.t}/loader", f"{self.t}/real-loader")
        touch(f"{self.t}/real-loader/entries.staged/a.conf", b"x")
        os.symlink(f"{self.t}/real-loader", f"{self.t}/loader")
        before = tree(self.t)
        with self.assertRaises(OSError) as cm:
            self.clean()
        self.assertEqual(cm.exception.errno, LINK_ERRNO)
        self.kept(before)


class Main(unittest.TestCase):
    """main(): nothing is opened or removed unless every condition holds."""

    def setUp(self):
        self.t = tempfile.mkdtemp()
        self.addCleanup(lambda: __import__("shutil").rmtree(self.t))
        self.clean = mock.patch.object(S, "clean").start()
        self.addCleanup(mock.patch.stopall)

    def test_an_update_is_staged(self):
        marker = f"{self.t}/staged-deployment"
        touch(marker, b'{"deployment": "x"}')
        touch(f"{self.t}/esp/loader/entries.staged/bootc_rouge-2.conf", b"staged")
        before = tree(self.t)
        mount = mock.patch.object(S, "boot_mount").start()
        with mock.patch.object(S, "STAGED", marker):
            self.assertEqual(S.main(), 0)
        self.clean.assert_not_called()
        mount.assert_not_called()
        self.assertEqual(tree(self.t), before)

    def mountinfo(self, line):
        p = f"{self.t}/mountinfo"
        touch(p, ("22 1 0:21 / / rw - btrfs /dev/vda3 rw\n" + line).encode())
        return p

    def test_boot_mount(self):
        rw = "40 22 252:1 / /boot rw,nosuid,nodev,noexec - vfat /dev/vda1 rw,fmask=0077\n"
        ro = "40 22 252:1 / /boot ro,nosuid,nodev,noexec - vfat /dev/vda1 ro,fmask=0077\n"
        ext = "40 22 252:1 / /boot rw - ext4 /dev/vda1 rw\n"
        self.assertEqual(S.boot_mount(self.mountinfo(rw)), (True, ""))
        self.assertFalse(S.boot_mount(self.mountinfo(ro))[0])
        self.assertFalse(S.boot_mount(self.mountinfo(ext))[0])
        self.assertFalse(S.boot_mount(self.mountinfo(""))[0])
        # An autofs mount under the real one: the last one listed is on top.
        auto = "39 22 0:40 / /boot rw - autofs systemd-1 rw\n"
        self.assertEqual(S.boot_mount(self.mountinfo(auto + rw)), (True, ""))
        self.assertFalse(S.boot_mount(self.mountinfo(auto))[0])

    def test_not_mounted(self):
        with mock.patch.object(S, "STAGED", f"{self.t}/none"), \
                mock.patch.object(S, "boot_mount", return_value=(False, "/boot is not mounted")):
            self.assertEqual(S.main(), 0)
        self.clean.assert_not_called()

    def test_a_bootc_command_holds_the_repository(self):
        import fcntl
        repo = f"{self.t}/composefs"
        os.makedirs(repo)
        held = os.open(repo, os.O_RDONLY | os.O_DIRECTORY)
        fcntl.flock(held, fcntl.LOCK_SH)
        try:
            with mock.patch.object(S, "STAGED", f"{self.t}/none"), mock.patch.object(S, "REPO", repo), \
                    mock.patch.object(S, "boot_mount", return_value=(True, "")):
                self.assertEqual(S.main(), 0)
        finally:
            os.close(held)
        self.clean.assert_not_called()

    def test_the_repository_free(self):
        repo = f"{self.t}/composefs"
        os.makedirs(repo)
        os.makedirs(f"{self.t}/boot")
        with mock.patch.object(S, "STAGED", f"{self.t}/none"), mock.patch.object(S, "REPO", repo), \
                mock.patch.object(S, "BOOT", f"{self.t}/boot"), \
                mock.patch.object(S, "boot_mount", return_value=(True, "")):
            self.assertEqual(S.main(), 0)
        self.clean.assert_called_once()

    def test_a_leave_is_logged_and_never_fails(self):
        repo = f"{self.t}/composefs"
        os.makedirs(repo)
        os.makedirs(f"{self.t}/boot")
        self.clean.side_effect = S.Leave("doubt")
        with mock.patch.object(S, "STAGED", f"{self.t}/none"), mock.patch.object(S, "REPO", repo), \
                mock.patch.object(S, "BOOT", f"{self.t}/boot"), \
                mock.patch.object(S, "boot_mount", return_value=(True, "")), \
                mock.patch.object(S, "say") as say:
            self.assertEqual(S.main(), 0)
        say.assert_called_with("left loader/entries.staged as it is: doubt", 3)


if __name__ == "__main__":
    unittest.main(verbosity=1)
