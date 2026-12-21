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
import fcntl
import importlib.machinery
import importlib.util
import os
import struct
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
REAL_IOCTL = fcntl.ioctl


def fibmap_by_inode(fd, req, arg, *rest):
    """FIBMAP as on vfat, faked: each file starts on a block of its own (its
    inode number); empty files on none (0). Other requests go through."""
    if req != 1:
        return REAL_IOCTL(fd, req, arg, *rest)
    st = os.fstat(fd)
    return struct.pack("i", (st.st_ino & 0x7FFFFFFF) or 1 if st.st_size else 0)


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
                with open(p, "rb") as f:
                    out[rel] = f.read()
    return out


class Base(unittest.TestCase):
    def setUp(self):
        self.t = tempfile.mkdtemp()
        self.addCleanup(lambda: __import__("shutil").rmtree(self.t))
        touch(f"{self.t}/{UKI}", b"MZ" + b"u" * 100)
        touch(f"{self.t}/loader/entries/bootc_rouge-1.conf", LIVE)
        touch(f"{self.t}/loader/loader.conf", b"timeout 3\n")
        self.sync = mock.patch.object(S, "sync_partition").start()
        self.ioctl = mock.patch.object(S.fcntl, "ioctl", side_effect=fibmap_by_inode).start()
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
        self.assertEqual(self.sync.call_count, 2)

    def test_the_partition_is_synced_before_the_first_removal(self):
        # C1: what was decided on is what is on the disk before anything is
        # freed: a sync, then the removals, then a sync.
        touch(f"{self.t}/loader/entries.staged/bootc_rouge-2.conf", b"title Rouge\nversion 2\n")
        events = []
        self.sync.side_effect = lambda fd: events.append("sync")
        unlink, rmdir = os.unlink, os.rmdir
        with mock.patch.object(S.os, "unlink", side_effect=lambda *a, **k: (events.append("unlink"), unlink(*a, **k))), \
                mock.patch.object(S.os, "rmdir", side_effect=lambda *a, **k: (events.append("rmdir"), rmdir(*a, **k))):
            self.clean()
        self.assertEqual(events, ["sync", "unlink", "rmdir", "sync"])

    def test_a_live_conf_named_in_capitals(self):
        # C5: a .conf is matched without regard to case, as systemd-boot does.
        # Removed and made again, not renamed: a rename that changes only
        # the case is a no-op on a folder that ignores case.
        os.unlink(f"{self.t}/loader/entries/bootc_rouge-1.conf")
        touch(f"{self.t}/loader/entries/BOOTC_ROUGE-1.CONF", LIVE)
        self.assertEqual(os.listdir(f"{self.t}/loader/entries"), ["BOOTC_ROUGE-1.CONF"])
        touch(f"{self.t}/loader/entries.staged/bootc_rouge-2.conf", b"title Rouge\nversion 2\n")
        self.clean()
        self.assertFalse(os.path.lexists(f"{self.t}/loader/entries.staged"))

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

    def test_a_failed_sync_before_the_removal(self):
        # C1: when the partition cannot be synced first, nothing is removed.
        self.staged()
        self.sync.side_effect = OSError(errno.EIO, "Input/output error")
        before = tree(self.t)
        with self.assertRaises(S.Leave) as cm:
            self.clean()
        self.assertIn("could not sync", str(cm.exception))
        self.kept(before)

    def test_a_file_whose_first_block_cannot_be_read(self):
        # C3: FIBMAP failing on a file that is not empty is a doubt, not a pass.
        self.staged()
        self.ioctl.side_effect = OSError(errno.EINVAL, "Invalid argument")
        self.leaves("first block")

    def test_a_file_that_is_not_empty_on_no_block(self):
        # C3: FIBMAP answering 0 for a file that is not empty: the same.
        self.staged()
        self.ioctl.side_effect = lambda fd, req, arg, *r: struct.pack("i", 0)
        self.leaves("first block")

    def test_the_staged_folder_cannot_be_opened(self):
        # Any error opening it but "not found" (EIO was seen on a name whose
        # folder fsck.fat -a had cut).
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

    def paths(self):
        """STAGED, REPO and BOOT in the test's folder; the mount check passes."""
        repo, boot = f"{self.t}/composefs", f"{self.t}/boot"
        os.makedirs(repo, exist_ok=True)
        os.makedirs(boot, exist_ok=True)
        for k, v in (("STAGED", f"{self.t}/staged-deployment"), ("REPO", repo), ("BOOT", boot)):
            mock.patch.object(S, k, v).start()
        self.mount = mock.patch.object(S, "boot_mount", return_value=(True, "")).start()
        mock.patch.object(S, "mount_id", return_value=40, create=True).start()
        return repo

    def test_an_update_is_staged(self):
        self.paths()
        touch(S.STAGED, b'{"deployment": "x"}')
        touch(f"{self.t}/boot/loader/entries.staged/bootc_rouge-2.conf", b"staged")
        before = tree(self.t)
        self.assertEqual(S.main(), 0)
        self.clean.assert_not_called()
        self.mount.assert_not_called()
        self.assertEqual(tree(self.t), before)

    def test_an_update_staged_while_the_lock_was_awaited(self):
        # C2: the marker is read once the lock is held; one written by a bootc
        # command that ended just before is seen.
        self.paths()
        real = fcntl.flock

        def flock(fd, op):
            touch(S.STAGED, b'{"deployment": "x"}')
            return real(fd, op)
        with mock.patch.object(S.fcntl, "flock", side_effect=flock):
            self.assertEqual(S.main(), 0)
        self.clean.assert_not_called()

    def test_the_marker_cannot_be_read(self):
        # C2: any error but "not found" on the marker: nothing done.
        self.paths()
        real = os.stat

        def stat(path, *a, **k):
            if path == S.STAGED:
                raise PermissionError(errno.EACCES, "Permission denied", path)
            return real(path, *a, **k)
        with mock.patch.object(S.os, "stat", side_effect=stat), mock.patch.object(S.os.path, "exists", return_value=False):
            self.assertEqual(S.main(), 0)
        self.clean.assert_not_called()

    def test_boot_is_checked_through_the_opened_folder(self):
        # C4: /boot is opened after the lock is held, and the mount checked is
        # the one that descriptor is on (by its mount id), not a line found
        # by path.
        self.paths()
        order = []
        real = fcntl.flock
        S.mount_id.side_effect = lambda fd: (order.append(("mount_id", os.fstat(fd).st_ino)), 40)[1]
        self.mount.side_effect = lambda mnt_id, *a: (order.append(("boot_mount", mnt_id)), (True, ""))[1]
        with mock.patch.object(S.fcntl, "flock", side_effect=lambda fd, op: (order.append(("flock",)), real(fd, op))[1]):
            self.assertEqual(S.main(), 0)
        self.assertEqual(order, [("flock",), ("mount_id", os.stat(S.BOOT).st_ino), ("boot_mount", 40)])
        self.clean.assert_called_once()

    def mountinfo(self, line):
        p = f"{self.t}/mountinfo"
        touch(p, ("22 1 0:21 / / rw - btrfs /dev/vda3 rw\n" + line).encode())
        return p

    def test_boot_mount(self):
        rw = "40 39 252:1 / /boot rw,nosuid,nodev,noexec - vfat /dev/vda1 rw,fmask=0077\n"
        ro = "40 39 252:1 / /boot ro,nosuid,nodev,noexec - vfat /dev/vda1 ro,fmask=0077\n"
        # C4: remounted read-only by the kernel after an error: the mount's
        # options still say rw, the file system's do not.
        sb_ro = "40 39 252:1 / /boot rw,nosuid,nodev,noexec - vfat /dev/vda1 ro,fmask=0077\n"
        ext = "40 39 252:1 / /boot rw - ext4 /dev/vda1 rw\n"
        auto = "39 22 0:40 / /boot rw - autofs systemd-1 rw\n"
        self.assertEqual(S.boot_mount(40, self.mountinfo(auto + rw)), (True, ""))
        self.assertFalse(S.boot_mount(40, self.mountinfo(auto + ro))[0])
        self.assertFalse(S.boot_mount(40, self.mountinfo(auto + sb_ro))[0])
        self.assertFalse(S.boot_mount(40, self.mountinfo(auto + ext))[0])
        self.assertFalse(S.boot_mount(40, self.mountinfo(auto))[0])
        # The descriptor's own mount, wherever it is listed: the autofs one
        # (the folder was opened before anything was mounted) is refused even
        # with a writable vfat listed after it.
        self.assertFalse(S.boot_mount(39, self.mountinfo(auto + rw))[0])
        later = "41 39 252:2 / /boot rw - vfat /dev/vda2 ro\n"
        self.assertEqual(S.boot_mount(40, self.mountinfo(auto + rw + later)), (True, ""))

    def test_mount_id(self):
        # Linux only: the id read from /proc/self/fdinfo is the one
        # /proc/self/mountinfo lists for the folder's mount.
        if not os.path.exists("/proc/self/fdinfo"):
            self.skipTest("no /proc/self/fdinfo here")
        fd = os.open("/", os.O_RDONLY | os.O_DIRECTORY)
        try:
            ids = [int(line.split()[0]) for line in open("/proc/self/mountinfo") if line.split()[4] == "/"]
            self.assertIn(S.mount_id(fd), ids)
        finally:
            os.close(fd)

    def test_not_mounted(self):
        self.paths()
        self.mount.return_value = (False, "/boot is not a vfat mount")
        self.assertEqual(S.main(), 0)
        self.clean.assert_not_called()

    def test_a_bootc_command_holds_the_repository(self):
        repo = self.paths()
        held = os.open(repo, os.O_RDONLY | os.O_DIRECTORY)
        fcntl.flock(held, fcntl.LOCK_SH)
        try:
            self.assertEqual(S.main(), 0)
        finally:
            os.close(held)
        self.clean.assert_not_called()

    def test_the_repository_free(self):
        self.paths()
        self.assertEqual(S.main(), 0)
        self.clean.assert_called_once()

    def test_a_leave_is_logged_and_never_fails(self):
        self.paths()
        self.clean.side_effect = S.Leave("doubt")
        with mock.patch.object(S, "say") as say:
            self.assertEqual(S.main(), 0)
        say.assert_called_with("left loader/entries.staged as it is: doubt", 3)


if __name__ == "__main__":
    unittest.main(verbosity=1)
