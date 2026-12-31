#!/usr/bin/env python3
"""Unit tests of os/files/machine-area/machine-secret (task T260): its HKDF
against RFC 5869's test vectors, and its refusals with fake backends (a
backend that gives too few bytes, too many, nothing with exit 0, or fails;
an unknown use; a key written anywhere but a pipe), and its choice of
backend: only a probe's own "not on this machine" (exit 1) moves to the next
in the list; a listed backend that is missing, not root's or broken stops.

    python3 -I os/tests/test_machine_secret.py

Fake backends are shell scripts in a temporary folder; the module's checks
that a backend is root's are relaxed to the user running the tests, by
giving its functions the folder (they take it as an argument), never by an
environment variable that the installed program would read.
"""
import importlib.machinery
import importlib.util
import hashlib
import hmac
import json
import os
import resource
import shutil
import stat
import subprocess
import sys
import tempfile
import time
import unittest
from unittest import mock

PATH = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "files", "machine-area", "machine-secret")
loader = importlib.machinery.SourceFileLoader("machine_secret", PATH)
spec = importlib.util.spec_from_loader("machine_secret", loader)
ms = importlib.util.module_from_spec(spec)
loader.exec_module(ms)

# machine-secret lowers the core limit of whatever process runs it, main()
# and call() alike (T362), and a lowered hard limit cannot be raised again
# by this unprivileged process. So the tests here run with that one function
# made a no-op, and the tests of the limit itself run in a forked child
# (in_child below) that puts the real one back: the real code is what they
# test, and this process keeps its limits for the next test.
REAL_NO_CORE_DUMPS = ms.no_core_dumps
ms.no_core_dumps = lambda: None
REPO = os.path.normpath(os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", ".."))


class Hkdf(unittest.TestCase):
    # RFC 5869, appendix A, test cases 1 to 3 (SHA-256).
    def test_case_1(self):
        okm = ms.hkdf_sha256(bytes.fromhex("0b" * 22), bytes.fromhex("f0f1f2f3f4f5f6f7f8f9"), 42,
                             salt=bytes.fromhex("000102030405060708090a0b0c"))
        self.assertEqual(okm.hex(), "3cb25f25faacd57a90434f64d0362f2a2d2d0a90cf1a5a4c5db02d56ecc4c5bf"
                                    "34007208d5b887185865")

    def test_case_2(self):
        okm = ms.hkdf_sha256(bytes(range(0x00, 0x50)), bytes(range(0xb0, 0x100)), 82, salt=bytes(range(0x60, 0xb0)))
        self.assertEqual(okm.hex(), "b11e398dc80327a1c8e7f78c596a49344f012eda2d4efad8a050cc4c19afa97c"
                                    "59045a99cac7827271cb41c65e590e09da3275600c2f09b8367793a9aca3db71"
                                    "cc30c58179ec3e87c14c01d5c1f3434f1d87")

    def test_case_3_no_salt_no_info(self):
        okm = ms.hkdf_sha256(bytes.fromhex("0b" * 22), b"", 42)
        self.assertEqual(okm.hex(), "8da4e775a563c18f715f802a063c5a31b8a11f5c5ee1879ec3454e5f3c738d2d"
                                    "9d201395faa4b61a96c8")


REAL_LSTAT = os.lstat


def inode(path):
    try:
        return REAL_LSTAT(path)[1:3]
    except FileNotFoundError:
        return None


class Backends(unittest.TestCase):
    def setUp(self):
        self.tmp = tempfile.TemporaryDirectory()
        self.dir = os.path.join(self.tmp.name, "machine-secret.d")
        os.makedirs(self.dir)
        self.order = os.path.join(self.tmp.name, "backends")
        self.state = os.path.join(self.tmp.name, "keeper")
        # A hardware variant's keeper (stage 4): the two folders a variant's
        # element installs into, empty unless a test adds one.
        self.vconf = os.path.join(self.tmp.name, "lib-variants")
        self.vexec = os.path.join(self.tmp.name, "libexec-variants")
        os.makedirs(self.vconf)
        os.makedirs(self.vexec)
        # Root's, as the real backends are; here, whoever runs the tests.
        self.uid = 0
        # Files left with their real owner (the tester, not root): a real
        # "not root's", not a relabelled one.
        self.really_mine = set()
        for fn, real in (("stat", os.stat), ("lstat", os.lstat), ("fstat", os.fstat)):
            p = mock.patch.object(ms.os, fn, side_effect=self.as_root(real))
            p.start()
            self.addCleanup(p.stop)
        self.addCleanup(self.tmp.cleanup)

    def as_root(self, real):
        def f(path, *a, **kw):
            st = real(path, *a, **kw)
            # By inode, so that fstat of an open file is seen too.
            mine = any(inode(m) == (st.st_ino, st.st_dev) for m in self.really_mine)
            uid = self.uid if st.st_uid == os.geteuid() and not mine else st.st_uid
            return os.stat_result((st.st_mode, st.st_ino, st.st_dev, st.st_nlink, uid, 0, st.st_size,
                                   st.st_atime, st.st_mtime, st.st_ctime))
        return f

    def backend(self, name, derive_sh, probe_rc=0, probe_says=None):
        p = os.path.join(self.dir, name)
        says = name if probe_says is None else probe_says
        with open(p, "w") as f:
            f.write("#!/bin/sh\n"
                    f'case "$1" in probe) [ {probe_rc} = 0 ] && echo "{says}"; exit {probe_rc} ;;\n'
                    f"derive) {derive_sh} ;;\n"
                    "describe) echo boot-state=none ;;\n"
                    "esac\n")
        os.chmod(p, 0o755)

    def use(self, *names):
        with open(self.order, "w") as f:
            f.write("# the order\n" + "\n".join(names) + "\n")

    def where(self):
        return dict(order_file=self.order, backends_dir=self.dir, wait=1, state_root=self.state,
                    test_file=os.path.join(self.tmp.name, "backends-test"), variants_conf=self.vconf,
                    variants_exec=self.vexec)

    def test_list(self, *names):
        with open(os.path.join(self.tmp.name, "backends-test"), "w") as f:
            f.write("".join(n + "\n" for n in names))

    def key(self, use="machine-area", keeper=None):
        return ms.key(use, keeper=keeper, **self.where())

    def legacy(self):
        return ms.legacy_key("machine-area-v1", **self.where())

    def variant(self, name, derive_sh, probe_rc=0, conf=None, exe=True):
        """A variant's keeper where its element would install it: the
        executable, and the one-line conf naming it."""
        path = os.path.join(self.vexec, name, "machine-secret")
        if exe:
            os.makedirs(os.path.dirname(path), exist_ok=True)
            with open(path, "w") as f:
                f.write("#!/bin/sh\n"
                        f'case "$1" in probe) [ {probe_rc} = 0 ] && echo "{name}"; exit {probe_rc} ;;\n'
                        f"derive) {derive_sh} ;;\n"
                        "describe) echo boot-state=none ;;\n"
                        "esac\n")
            os.chmod(path, 0o755)
        if conf is not False:
            os.makedirs(os.path.join(self.vconf, name), exist_ok=True)
            with open(os.path.join(self.vconf, name, "machine-secret.conf"), "w") as f:
                f.write((path if conf is None else conf) + "\n")
        return path

    # The hook through which a hardware variant brings its keeper (stage 4).
    def test_variant_keeper_first(self):
        self.backend("tpm2", "printf '%032d' 1")
        self.variant("apple-m1", "printf '%032d' 2")
        self.use("tpm2")
        name, _, state = ms.choose(**self.where())
        self.assertEqual((name, state), ("apple-m1", os.path.join(self.state, "apple-m1")))
        self.assertEqual(self.key(), ms.hkdf_sha256(b"%032d" % 2, b"rouge/machine-area/apple-m1"))

    def test_variant_keeper_not_here_moves_to_the_image_list(self):
        self.backend("tpm2", "printf '%032d' 1")
        self.variant("apple-m1", "printf '%032d' 2", probe_rc=1)
        self.use("tpm2")
        self.assertEqual(ms.choose(**self.where())[0], "tpm2")

    def test_variant_keeper_broken_stops(self):
        self.backend("tpm2", "printf '%032d' 1")
        self.variant("apple-m1", "printf '%032d' 2", probe_rc=2)
        self.use("tpm2")
        with self.assertRaisesRegex(ms.Refused, "apple-m1 probe: exit 2"):
            self.key()

    def test_two_variant_keepers_refused(self):
        self.backend("tpm2", "printf '%032d' 1")
        self.variant("a", "printf '%032d' 2")
        self.variant("b", "printf '%032d' 3")
        self.use("tpm2")
        with self.assertRaisesRegex(ms.Refused, "more than one"):
            self.key()

    def test_variant_conf_naming_another_path_refused(self):
        self.backend("tpm2", "printf '%032d' 1")
        self.variant("apple-m1", "printf '%032d' 2", conf=os.path.join(self.dir, "tpm2"))
        self.use("tpm2")
        with self.assertRaisesRegex(ms.Refused, "exactly one line"):
            self.key()

    def test_variant_conf_without_executable_refused(self):
        self.backend("tpm2", "printf '%032d' 1")
        self.variant("apple-m1", "printf '%032d' 2", exe=False)
        self.use("tpm2")
        with self.assertRaisesRegex(ms.Refused, "apple-m1"):
            self.key()

    def test_variant_executable_without_conf_refused(self):
        self.backend("tpm2", "printf '%032d' 1")
        self.variant("apple-m1", "printf '%032d' 2", conf=False)
        self.use("tpm2")
        with self.assertRaisesRegex(ms.Refused, "no machine-secret.conf"):
            self.key()

    def test_variant_conf_of_two_lines_refused(self):
        self.backend("tpm2", "printf '%032d' 1")
        p = self.variant("apple-m1", "printf '%032d' 2")
        with open(os.path.join(self.vconf, "apple-m1", "machine-secret.conf"), "a") as f:
            f.write(p + "\n")
        self.use("tpm2")
        with self.assertRaisesRegex(ms.Refused, "exactly one line"):
            self.key()

    def test_variant_with_a_bad_name_refused(self):
        self.backend("tpm2", "printf '%032d' 1")
        self.variant("Apple_M1", "printf '%032d' 2")
        self.use("tpm2")
        with self.assertRaisesRegex(ms.Refused, "not a keeper's name"):
            self.key()

    def test_variant_named_like_an_image_keeper_refused(self):
        self.backend("tpm2", "printf '%032d' 1")
        self.variant("tpm2", "printf '%032d' 2")
        self.use("tpm2")
        with self.assertRaisesRegex(ms.Refused, "image's own keepers"):
            self.key()

    def test_variant_keeper_not_roots_refused(self):
        self.backend("tpm2", "printf '%032d' 1")
        p = self.variant("apple-m1", "printf '%032d' 2")
        os.chmod(p, 0o775)
        self.use("tpm2")
        with self.assertRaisesRegex(ms.Refused, "not a root-owned executable"):
            self.key()

    def test_variant_name_too_long_refused(self):
        self.backend("tpm2", "printf '%032d' 1")
        self.variant("a" * 33, "printf '%032d' 2")
        self.use("tpm2")
        with self.assertRaisesRegex(ms.Refused, "at most 32"):
            self.key()

    def test_variant_named_none_refused(self):
        self.backend("tpm2", "printf '%032d' 1")
        self.variant("none", "printf '%032d' 2")
        self.use("tpm2")
        with self.assertRaisesRegex(ms.Refused, "image's own keepers"):
            self.key()

    def test_variant_named_like_a_shipped_backend_refused(self):
        self.backend("tpm2", "printf '%032d' 1")
        self.backend("spare", "printf '%032d' 3")
        self.variant("spare", "printf '%032d' 2")
        self.use("tpm2")
        with self.assertRaisesRegex(ms.Refused, "image's own keepers"):
            self.key()

    def test_variant_conf_with_a_comment_refused(self):
        self.backend("tpm2", "printf '%032d' 1")
        p = self.variant("apple-m1", "printf '%032d' 2")
        with open(os.path.join(self.vconf, "apple-m1", "machine-secret.conf"), "w") as f:
            f.write("# the keeper\n" + p + "\n")
        self.use("tpm2")
        with self.assertRaisesRegex(ms.Refused, "exactly one line"):
            self.key()

    def test_variant_conf_without_newline_refused(self):
        self.backend("tpm2", "printf '%032d' 1")
        p = self.variant("apple-m1", "printf '%032d' 2")
        with open(os.path.join(self.vconf, "apple-m1", "machine-secret.conf"), "w") as f:
            f.write(p)
        self.use("tpm2")
        with self.assertRaisesRegex(ms.Refused, "exactly one line"):
            self.key()

    def test_variant_executable_link_refused(self):
        self.backend("tpm2", "printf '%032d' 1")
        p = self.variant("apple-m1", "printf '%032d' 2")
        os.rename(p, p + ".real")
        os.symlink(p + ".real", p)
        self.use("tpm2")
        with self.assertRaisesRegex(ms.Refused, "not a root-owned executable"):
            self.key()

    def test_variant_conf_link_refused(self):
        self.backend("tpm2", "printf '%032d' 1")
        self.variant("apple-m1", "printf '%032d' 2")
        c = os.path.join(self.vconf, "apple-m1", "machine-secret.conf")
        os.rename(c, c + ".real")
        os.symlink(c + ".real", c)
        self.use("tpm2")
        with self.assertRaisesRegex(ms.Refused, "apple-m1: .*machine-secret.conf"):
            self.key()

    def test_variant_conf_fifo_refused_at_once(self):
        self.backend("tpm2", "printf '%032d' 1")
        self.variant("apple-m1", "printf '%032d' 2")
        c = os.path.join(self.vconf, "apple-m1", "machine-secret.conf")
        os.unlink(c)
        os.mkfifo(c)
        self.use("tpm2")
        t = time.monotonic()
        with self.assertRaisesRegex(ms.Refused, "not a regular file"):
            self.key()
        self.assertLess(time.monotonic() - t, 5)

    def test_variant_conf_not_roots_refused(self):
        self.backend("tpm2", "printf '%032d' 1")
        self.variant("apple-m1", "printf '%032d' 2")
        self.really_mine.add(os.path.join(self.vconf, "apple-m1", "machine-secret.conf"))
        self.use("tpm2")
        if os.geteuid() == 0:
            self.skipTest("run as root: the tester's files are root's")
        with self.assertRaisesRegex(ms.Refused, "not a regular file root's alone"):
            self.key()

    def test_variant_conf_writable_by_others_refused(self):
        self.backend("tpm2", "printf '%032d' 1")
        self.variant("apple-m1", "printf '%032d' 2")
        os.chmod(os.path.join(self.vconf, "apple-m1", "machine-secret.conf"), 0o666)
        self.use("tpm2")
        with self.assertRaisesRegex(ms.Refused, "not a regular file root's alone"):
            self.key()

    def test_variant_folder_link_refused(self):
        self.backend("tpm2", "printf '%032d' 1")
        self.variant("apple-m1", "printf '%032d' 2")
        d = os.path.join(self.vexec, "apple-m1")
        os.rename(d, d + ".real")
        os.symlink(d + ".real", d)
        self.use("tpm2")
        with self.assertRaisesRegex(ms.Refused, "not a folder"):
            self.key()

    def test_image_backend_link_refused(self):
        self.backend("real", "printf '%032d' 1")
        os.symlink(os.path.join(self.dir, "real"), os.path.join(self.dir, "tpm2"))
        self.use("tpm2")
        with self.assertRaisesRegex(ms.Refused, "not a root-owned executable"):
            self.key()

    def test_variant_messages_name_the_keeper(self):
        self.backend("tpm2", "printf '%032d' 1")
        self.variant("apple-m1", "printf '%033d' 2")
        self.use("tpm2")
        with self.assertRaisesRegex(ms.Refused, "^apple-m1 derive: more than 32 bytes"):
            self.key()

    # A variant's keeper with the TEST image's appended list.
    def test_variant_broken_does_not_fall_to_none(self):
        self.backend("tpm2", "printf '%032d' 1", probe_rc=1)
        self.backend("none", "printf '%032d' 9")
        self.test_list("none")
        self.variant("apple-m1", "printf '%032d' 2", probe_rc=2)
        self.use("tpm2")
        with self.assertRaisesRegex(ms.Refused, "apple-m1 probe: exit 2"):
            self.key()

    def test_variant_and_tpm2_not_here_reach_none(self):
        self.backend("tpm2", "printf '%032d' 1", probe_rc=1)
        self.backend("none", "printf '%032d' 9")
        self.test_list("none")
        self.variant("apple-m1", "printf '%032d' 2", probe_rc=1)
        self.use("tpm2")
        self.assertEqual(ms.choose(**self.where())[0], "none")

    def test_other_variant_files_are_no_keeper(self):
        # A variant with files of its own but no keeper: nothing changes.
        os.makedirs(os.path.join(self.vconf, "pages16k"))
        os.makedirs(os.path.join(self.vexec, "pages16k"))
        open(os.path.join(self.vexec, "pages16k", "other-tool"), "w").close()
        self.backend("tpm2", "printf '%032d' 1")
        self.use("tpm2")
        self.assertEqual(ms.choose(**self.where())[0], "tpm2")

    def test_good_backend(self):
        self.backend("fake", "printf '%032d' 7")
        self.use("fake")
        k = self.key()
        self.assertEqual(len(k), 32)
        # Never the backend's answer itself, and bound to the use and the backend.
        self.assertNotEqual(k, b"%032d" % 7)
        self.assertEqual(k, ms.hkdf_sha256(b"%032d" % 7, b"rouge/machine-area/fake"))

    def test_same_answer_other_backend_other_key(self):
        self.backend("a", "printf '%032d' 7")
        self.backend("b", "printf '%032d' 7")
        self.use("a")
        ka = self.key()
        self.use("b")
        self.assertNotEqual(ka, self.key())

    def test_label_given_to_the_backend(self):
        self.backend("fake", '[ "$2" = "rouge machine-area v2" ] && printf "%032d" 1 || exit 9')
        self.use("fake")
        self.assertEqual(len(self.key()), 32)

    def test_unknown_use_refused(self):
        self.backend("fake", "printf '%032d' 7")
        self.use("fake")
        with self.assertRaisesRegex(ms.Refused, "unknown use"):
            self.key("ssh-host-key")

    def test_fewer_bytes_refused(self):
        self.backend("fake", "printf '%031d' 7")
        self.use("fake")
        with self.assertRaisesRegex(ms.Refused, "31 bytes instead of 32"):
            self.key()

    def test_more_bytes_refused(self):
        self.backend("fake", "printf '%033d' 7")
        self.use("fake")
        with self.assertRaisesRegex(ms.Refused, "more than 32 bytes"):
            self.key()

    def test_endless_output_refused_without_reading_it_all(self):
        self.backend("fake", "yes")
        self.use("fake")
        with self.assertRaisesRegex(ms.Refused, "more than 32 bytes"):
            self.key()

    def test_all_zero_answer_refused(self):
        self.backend("fake", "head -c 32 /dev/zero")
        self.use("fake")
        with self.assertRaisesRegex(ms.Refused, "all zero"):
            self.key()

    def test_timeout_kills_the_whole_group(self):
        pidfile = os.path.join(self.tmp.name, "child")
        self.backend("fake", f"/bin/sleep 60 & echo $! > {pidfile}; wait")
        self.use("fake")
        t = time.monotonic()
        with mock.patch.object(ms, "CALL_TIMEOUT", 1):
            with self.assertRaisesRegex(ms.Refused, "no answer in 1 s"):
                self.key()
        self.assertLess(time.monotonic() - t, 10)
        child = int(open(pidfile).read())
        time.sleep(0.2)
        with self.assertRaises(ProcessLookupError):
            os.kill(child, 0)

    def test_probe_must_print_its_own_name(self):
        self.backend("fake", "printf '%032d' 7", probe_says="other")
        self.use("fake")
        with self.assertRaisesRegex(ms.Refused, "probe printed"):
            self.key()

    def test_name_with_a_newline_refused(self):
        with self.assertRaisesRegex(ms.Refused, "not valid"):
            ms.backend_path("fake\n", self.dir)

    # One keeper per start: a caller that names it is refused if the choice
    # would now be another.
    def test_named_keeper_used(self):
        self.backend("fake", "printf '%032d' 7")
        self.use("fake")
        self.assertEqual(len(self.key(keeper="fake")), 32)

    def test_named_keeper_differs_refused(self):
        self.backend("absent", "printf '%032d' 1", probe_rc=1)
        self.backend("there", "printf '%032d' 2")
        self.use("absent", "there")
        with self.assertRaisesRegex(ms.Refused, "there answers now, not absent"):
            self.key(keeper="absent")

    def test_nothing_with_exit_0_refused(self):
        self.backend("fake", "exit 0")
        self.use("fake")
        with self.assertRaisesRegex(ms.Refused, "0 bytes instead of 32"):
            self.key()

    def test_failure_refused_even_with_32_bytes(self):
        self.backend("fake", "printf '%032d' 7; exit 3")
        self.use("fake")
        with self.assertRaisesRegex(ms.Refused, "exit 3"):
            self.key()

    def test_first_that_answers_is_used(self):
        self.backend("absent", "printf '%032d' 1", probe_rc=1)
        self.backend("there", "printf '%032d' 2")
        self.use("absent", "there")
        self.assertEqual(self.key(), ms.hkdf_sha256(b"%032d" % 2, b"rouge/machine-area/there"))

    def test_none_answers(self):
        self.backend("absent", "printf '%032d' 1", probe_rc=1)
        self.backend("absent2", "printf '%032d' 1", probe_rc=1)
        self.use("absent", "absent2")
        with self.assertRaisesRegex(ms.Refused, "no keeper answers"):
            self.key()

    # A keeper that is there but failing never hands over to the next one in
    # the list, which may be weaker (the downgrade the design rules out).
    def test_broken_probe_stops(self):
        self.backend("broken", "printf '%032d' 1", probe_rc=2)
        self.backend("weaker", "printf '%032d' 2")
        self.use("broken", "weaker")
        with self.assertRaisesRegex(ms.Refused, "broken probe: exit 2"):
            self.key()

    def test_listed_but_missing_stops(self):
        self.backend("weaker", "printf '%032d' 2")
        self.use("missing", "weaker")
        with self.assertRaisesRegex(ms.Refused, "missing"):
            self.key()

    def test_bad_backend_name_stops(self):
        self.backend("weaker", "printf '%032d' 2")
        self.use("../../bin/sh", "weaker")
        with self.assertRaisesRegex(ms.Refused, "not valid"):
            self.key()

    # The checks on a backend's file, each alone.
    def test_backend_not_roots_refused(self):
        if os.geteuid() == 0:
            self.skipTest("run as root: the tester's files are root's")
        self.backend("fake", "printf '%032d' 7")
        self.use("fake")
        # Really the tester's, not root's: left with its owner.
        self.really_mine.add(os.path.join(self.dir, "fake"))
        with self.assertRaisesRegex(ms.Refused, "not a root-owned executable"):
            self.key()

    def test_backend_other_writable_refused(self):
        self.backend("fake", "printf '%032d' 7")
        os.chmod(os.path.join(self.dir, "fake"), 0o757)
        self.use("fake")
        with self.assertRaisesRegex(ms.Refused, "not a root-owned executable"):
            self.key()

    def test_backend_not_executable_refused(self):
        self.backend("fake", "printf '%032d' 7")
        os.chmod(os.path.join(self.dir, "fake"), 0o644)
        self.use("fake")
        with self.assertRaisesRegex(ms.Refused, "not a root-owned executable"):
            self.key()

    def test_backend_not_a_regular_file_refused(self):
        os.mkdir(os.path.join(self.dir, "fake"), 0o755)
        self.use("fake")
        with self.assertRaisesRegex(ms.Refused, "not a root-owned executable"):
            self.key()

    def test_group_writable_backend_stops(self):
        self.backend("fake", "printf '%032d' 7")
        self.backend("weaker", "printf '%032d' 2")
        os.chmod(os.path.join(self.dir, "fake"), 0o775)
        self.use("fake", "weaker")
        with self.assertRaisesRegex(ms.Refused, "not a root-owned executable"):
            self.key()

    # The keeper's state folder: made by the seam, root's alone, given to
    # every verb as ROUGE_KEEPER_STATE.
    def test_state_folder_given_to_every_verb(self):
        want = os.path.join(self.state, "fake")
        p = os.path.join(self.dir, "fake")
        with open(p, "w") as f:
            f.write("#!/bin/sh\n"
                    f'[ "$ROUGE_KEEPER_STATE" = "{want}" ] && [ -d "$ROUGE_KEEPER_STATE" ] || exit 9\n'
                    'case "$1" in probe) echo fake ;; derive) printf "%032d" 3 ;; esac\n')
        os.chmod(p, 0o755)
        self.use("fake")
        self.assertEqual(len(self.key()), 32)
        self.assertEqual(stat.S_IMODE(os.lstat(want).st_mode), 0o700)
        self.assertEqual(stat.S_IMODE(os.lstat(self.state).st_mode), 0o700)

    def test_state_folder_link_refused(self):
        self.backend("fake", "printf '%032d' 7")
        self.use("fake")
        os.makedirs(self.state, mode=0o700)
        os.symlink(self.tmp.name, os.path.join(self.state, "fake"))
        with self.assertRaisesRegex(ms.Refused, "not a folder"):
            self.key()

    def test_state_root_link_refused(self):
        self.backend("fake", "printf '%032d' 7")
        self.use("fake")
        os.symlink(self.tmp.name, self.state)
        with self.assertRaisesRegex(ms.Refused, "not a folder"):
            self.key()

    def test_legacy_only_for_tpm2(self):
        self.backend("fake", "printf '%032d' 7")
        self.use("fake")
        with self.assertRaisesRegex(ms.Refused, "only with the tpm2 backend"):
            self.legacy()

    def test_legacy_is_the_old_hex(self):
        self.backend("tpm2", '[ "$2" = "rouge machine-area v1" ] && printf "%032d" 5 || exit 9')
        self.use("tpm2")
        got = self.legacy()
        self.assertEqual(got, (b"%032d" % 5).hex().encode())

    # No core dumps (T362): every keeper the dispatcher starts sees its core
    # limit at zero, soft and hard, whichever verb it runs, so a keeper that
    # crashes while it holds an answer leaves no dump of it; whoever calls
    # call() ends with its own limit at zero too (it may hold the answer);
    # and the program lowers its own limit before it does anything else.
    def in_child(self, fn):
        """fn() in a forked child with the real no_core_dumps and its soft
        core limit raised to its hard one (a keeper that merely inherited it
        would show something other than 0/0); returns fn's result and the
        child's own limit at the end. This process keeps its limits."""
        if resource.getrlimit(resource.RLIMIT_CORE)[1] == 0:
            self.skipTest("this machine's hard core limit is 0 already: an inherited limit proves nothing")
        self.seen = os.path.join(self.tmp.name, "seen")
        r, w = os.pipe()
        pid = os.fork()
        if pid == 0:
            code = 0
            try:
                os.close(r)
                ms.no_core_dumps = REAL_NO_CORE_DUMPS
                hard = resource.getrlimit(resource.RLIMIT_CORE)[1]
                resource.setrlimit(resource.RLIMIT_CORE, (hard, hard))
                out = {"result": fn(), "own": list(resource.getrlimit(resource.RLIMIT_CORE))}
            except BaseException as e:
                out, code = {"error": repr(e)}, 1
            os.write(w, json.dumps(out).encode())
            os._exit(code)
        os.close(w)
        with os.fdopen(r, "rb") as f:
            out = json.loads(f.read() or b"{}")
        os.waitpid(pid, 0)
        self.assertNotIn("error", out, out.get("error"))
        return out["result"], tuple(out["own"])

    def limits_keeper(self, name):
        """A keeper (python, so that it reads its limit as the kernel holds
        it) that writes its verb and its core limit to seen, then answers."""
        p = os.path.join(self.dir, name)
        with open(p, "w") as f:
            f.write(f"#!{sys.executable} -I\n"
                    "import resource, sys\n"
                    f"with open({os.path.join(self.tmp.name, 'seen')!r}, 'a') as f:\n"
                    "    f.write('%s %d %d\\n' % ((sys.argv[1],) + resource.getrlimit(resource.RLIMIT_CORE)))\n"
                    f"v = sys.argv[1]\n"
                    f"if v == 'probe': print({name!r})\n"
                    "elif v == 'derive': sys.stdout.buffer.write(b'%032d' % 7)\n"
                    "elif v == 'describe': print('boot-state=none')\n")
        os.chmod(p, 0o755)
        return p

    def limits(self):
        with open(self.seen) as f:
            return [tuple(l.split()) for l in f]

    def test_every_verb_runs_with_no_core_dump(self):
        p = self.limits_keeper("tpm2")
        self.use("tpm2")

        def run():
            self.key()                                    # probe, derive
            self.legacy()                                 # probe, derive
            state = ms.state_dir("tpm2", self.state)
            ms.call(p, "describe", state=state, name="tpm2")
            ms.call(p, "clear", state=state, name="tpm2")
        _, own = self.in_child(run)
        seen = self.limits()
        self.assertEqual([v for v, *_ in seen], ["probe", "derive", "probe", "derive", "describe", "clear"])
        for verb, soft, hard in seen:
            self.assertEqual((soft, hard), ("0", "0"), f"{verb}: core limit {soft}/{hard}, not 0/0")
        self.assertEqual(own, (0, 0), "the caller of key() and call() keeps a core limit")

    def test_a_caller_of_call_without_main_ends_at_zero(self):
        # Whoever calls call() may hold the answer in its own memory: call()
        # lowers that process's limit at its entry, main() or not.
        p = self.limits_keeper("tpm2")

        def run():
            state = ms.state_dir("tpm2", self.state)
            return ms.call(p, "derive", "x", state=state, name="tpm2", limit=32).returncode
        rc, own = self.in_child(run)
        self.assertEqual(rc, 0)
        self.assertEqual(self.limits(), [("derive", "0", "0")])
        self.assertEqual(own, (0, 0), f"the caller of call() ends with its core limit at {own}, not 0/0")

    def test_variant_keeper_runs_with_no_core_dump(self):
        self.backend("tpm2", "printf '%032d' 1")
        self.use("tpm2")
        path = os.path.join(self.vexec, "apple-m1", "machine-secret")
        os.makedirs(os.path.dirname(path))
        os.rename(self.limits_keeper("apple-m1"), path)
        self.variant("apple-m1", "", exe=False)
        n, own = self.in_child(lambda: len(self.key()))
        self.assertEqual(n, 32)
        self.assertEqual(self.limits(), [("probe", "0", "0"), ("derive", "0", "0")])
        self.assertEqual(own, (0, 0))

    def test_the_program_lowers_its_own_limit_first(self):
        # A separate process, so that this one keeps its limits: it raises
        # its soft limit to its hard one, runs main (refused, as it is not
        # root here, or for another reason as root), and prints its limit.
        code = ("import importlib.machinery, importlib.util, resource, sys\n"
                "h = resource.getrlimit(resource.RLIMIT_CORE)[1]\n"
                "resource.setrlimit(resource.RLIMIT_CORE, (h, h))\n"
                f"l = importlib.machinery.SourceFileLoader('ms', {PATH!r})\n"
                "m = importlib.util.module_from_spec(importlib.util.spec_from_loader('ms', l))\n"
                "l.exec_module(m)\n"
                "m.main(['machine-secret', 'frobnicate'])\n"
                "print('%d %d' % resource.getrlimit(resource.RLIMIT_CORE))\n")
        r = subprocess.run([sys.executable, "-I", "-c", code], capture_output=True, text=True, timeout=60)
        self.assertEqual(r.stdout.split(), ["0", "0"], r.stderr)


# Who asks machine-secret for a key (T362, the review's M1): the process
# that reads the 32 bytes holds them as surely as the keeper, so each one
# runs with core dumps off too. Every file of the repository that names the
# installed program is listed here, as a caller (with the unit that runs it)
# or as a file that only names it; a new one fails this test until it is
# placed, and a caller is placed only once it runs with no core dumps.
CALLERS = {
    "os/files/machine-area/rouge-machine-area": "os/files/machine-area/rouge-machine-area.service",
    # The account service, to give an administrator's key a slot of the area.
    "os/accounts/src/area_key.rs": "os/accounts/own/rouge-accounts.service",
}
NAMES_ONLY = {
    "os/tools/lint-images",                    # lint: the program is in the image
    "os/elements/rouge/machine-area.bst",      # installs it
    "os/files/machine-area/machine-secret-tpm2",  # keepers: name their contract
    "os/files/machine-area/machine-secret-none",
    "hardware/apple/sep/src/machine_secret.rs",  # the Mac variant's keeper: names its contract
    # The installer: takes its rule for a variant's keeper, asks it for no key;
    # it tries a keeper with a label made up for that one check.
    "os/files/test-install/rouge-install",
}
# Tests, docs and the task board name it as they like.
NOT_SEARCHED = [":!*.md", ":!tasks/", ":!os/tests/"]


class Callers(unittest.TestCase):
    def named_by(self):
        try:
            r = subprocess.run(["git", "-C", REPO, "grep", "-l", "-I", "-P",
                                r"/usr/libexec/rouge/machine-secret(?![\w.-])|libexecdir\}/rouge/machine-secret(?![\w.-])",
                                "--", ".", *NOT_SEARCHED], capture_output=True, text=True, timeout=60)
        except FileNotFoundError:
            if os.environ.get("GITHUB_ACTIONS") == "true":
                self.fail("no git in CI")
            self.skipTest("no git here")
        if r.returncode not in (0, 1) or not os.path.exists(os.path.join(REPO, ".git")):
            # In CI this is a checkout with git: a skip there would hide a caller.
            if os.environ.get("GITHUB_ACTIONS") == "true":
                self.fail(f"git grep -P failed in CI: {r.stderr.strip()}")
            self.skipTest(f"not a git checkout, or git grep -P failed: {r.stderr.strip()}")
        return set(r.stdout.split())

    def test_every_file_that_names_it_is_placed(self):
        found = self.named_by()
        new = found - set(CALLERS) - NAMES_ONLY
        self.assertFalse(new, f"{sorted(new)} name machine-secret: if one asks for a key, run it with core dumps "
                              "off (its unit's LimitCORE=0 and the script's own ulimit -c 0) and add it to CALLERS; "
                              "otherwise add it to NAMES_ONLY")
        gone = (set(CALLERS) | NAMES_ONLY) - found
        self.assertFalse(gone, f"{sorted(gone)} no longer name machine-secret: take them off the lists")

    def test_every_caller_runs_with_no_core_dumps(self):
        for script, unit in CALLERS.items():
            with open(os.path.join(REPO, unit)) as f:
                lines = [l.strip() for l in f]
            service = lines[lines.index("[Service]") + 1:]
            service = service[:next((i for i, l in enumerate(service) if l.startswith("[")), len(service))]
            self.assertIn("LimitCORE=0", service, f"{unit}: no LimitCORE=0 in [Service]")
            # A program that is no shell script: its unit's limit is what it has.
            if script.endswith(".rs"):
                continue
            with open(os.path.join(REPO, script)) as f:
                text = f.read()
            lowered = text.find("\nulimit -c 0\n")
            asks = text.find('"${ms}"')
            self.assertGreaterEqual(lowered, 0, f"{script}: does not lower its own core limit (ulimit -c 0)")
            self.assertLess(lowered, asks, f"{script}: lowers its core limit only after it asks for a key")


class TestList(unittest.TestCase):
    # The TEST/dev image's list (stage 3) comes after the image's own, never
    # before: a stand-in keeper is reached only when every real one says
    # "not here".
    def test_test_list_after_the_image_list(self):
        with tempfile.TemporaryDirectory() as t:
            a, b = os.path.join(t, "backends"), os.path.join(t, "backends-test")
            open(a, "w").write("# image\ntpm2\n")
            open(b, "w").write("# test\nnone\n")
            self.assertEqual(ms.order(a, b), ["tpm2", "none"])
            self.assertEqual(ms.order(a, os.path.join(t, "absent")), ["tpm2"])

    def test_a_name_twice_refused(self):
        with tempfile.TemporaryDirectory() as t:
            a, b = os.path.join(t, "backends"), os.path.join(t, "backends-test")
            open(a, "w").write("tpm2\n")
            open(b, "w").write("tpm2\n")
            with self.assertRaisesRegex(ms.Refused, "twice"):
                ms.order(a, b)


SCRIPTS = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "files", "machine-area")


class Tpm2Probe(unittest.TestCase):
    """The tpm2 backend's probe: 1 (not here) only where tpm-expected says
    none; 2 (here but broken: the start stops) when a TPM is expected and
    does not answer. So the stand-in keeper after it is reached only on a
    machine that has no TPM."""
    VAR = "sys/firmware/efi/efivars/LoaderTpm2ActivePcrBanks-4a67b082-0a4c-41cf-b6c7-440b29bb8c4f"

    def probe(self, loader_value, device=False):
        with tempfile.TemporaryDirectory() as root:
            v = os.path.join(root, self.VAR)
            os.makedirs(os.path.dirname(v))
            open(v, "wb").write(b"\x06\x00\x00\x00" + (loader_value + "\0").encode("utf-16-le"))
            dev = os.path.join(root, "tpmrm0")
            if device:
                open(dev, "w").close()
            check = os.path.join(root, "tpm-expected")
            shutil.copy(os.path.join(SCRIPTS, "tpm-expected"), check)
            os.chmod(check, 0o755)
            env = {"PATH": os.environ["PATH"], "ROUGE_TPM_EXPECTED_ROOT": root,
                   "ROUGE_TPM_EXPECTED": check, "ROUGE_TPM_DEVICE": dev}
            r = subprocess.run(["sh", os.path.join(SCRIPTS, "machine-secret-tpm2"), "probe", "--wait", "1"],
                               env=env, capture_output=True, text=True, timeout=20)
            return r.returncode, r.stdout.strip()

    def test_tpm_there(self):
        self.assertEqual(self.probe("0x0000000f", device=True), (0, "tpm2"))

    def test_tpm_expected_not_answering_stops(self):
        self.assertEqual(self.probe("0x0000000f")[0], 2)

    def test_check_that_cannot_run_stops(self):
        with tempfile.TemporaryDirectory() as root:
            env = {"PATH": os.environ["PATH"], "ROUGE_TPM_EXPECTED": os.path.join(root, "absent"),
                   "ROUGE_TPM_DEVICE": os.path.join(root, "tpmrm0")}
            r = subprocess.run(["sh", os.path.join(SCRIPTS, "machine-secret-tpm2"), "probe", "--wait", "1"],
                               env=env, capture_output=True, timeout=20)
            self.assertEqual(r.returncode, 2)

    def test_check_missing_with_the_device_there_stops(self):
        # Only the checker is missing: the device answers, so without the
        # check of the checker this would say "tpm2" (exit 0).
        with tempfile.TemporaryDirectory() as root:
            dev = os.path.join(root, "tpmrm0")
            open(dev, "w").close()
            env = {"PATH": os.environ["PATH"], "ROUGE_TPM_EXPECTED": os.path.join(root, "absent"),
                   "ROUGE_TPM_DEVICE": dev}
            r = subprocess.run(["sh", os.path.join(SCRIPTS, "machine-secret-tpm2"), "probe", "--wait", "1"],
                               env=env, capture_output=True, timeout=20)
            self.assertEqual(r.returncode, 2)

    def test_no_tpm_not_here(self):
        self.assertEqual(self.probe("0x00000000")[0], 1)


NONE = os.path.join(SCRIPTS, "machine-secret-none")
none_loader = importlib.machinery.SourceFileLoader("machine_secret_none", NONE)
none = importlib.util.module_from_spec(importlib.util.spec_from_loader("machine_secret_none", none_loader))
none_loader.exec_module(none)


# The none keeper in a process of its own, its owner the tester.
CHILD = ("import sys, os, importlib.machinery as m, importlib.util as u; l = m.SourceFileLoader('n', sys.argv[1]); "
         "n = u.module_from_spec(u.spec_from_loader('n', l)); l.exec_module(n); n.OWNER = os.geteuid(); ")


class NoneKeeper(unittest.TestCase):
    """The stand-in keeper of the TEST/dev image: a key file in its state
    folder, made whole at the first derive, never replaced."""
    def setUp(self):
        self.tmp = tempfile.TemporaryDirectory()
        self.addCleanup(self.tmp.cleanup)
        self.state = self.tmp.name
        self.key = os.path.join(self.state, "key")
        # Root's in the image; here, whoever runs the tests.
        p = mock.patch.object(none, "OWNER", os.geteuid())
        p.start()
        self.addCleanup(p.stop)

    def run_none(self, *args):
        r = subprocess.run([sys.executable, "-I", NONE, *args], capture_output=True, timeout=20,
                           env={"PATH": os.environ["PATH"], "ROUGE_KEEPER_STATE": self.state})
        return r.returncode, r.stdout

    def test_derive_makes_the_key_once_and_is_stable(self):
        a = none.derive(self.state, "rouge machine-area v2")
        st = os.lstat(self.key)
        self.assertEqual((stat.S_IMODE(st.st_mode), st.st_size), (0o600, 32))
        self.assertEqual(none.derive(self.state, "rouge machine-area v2"), a)
        self.assertEqual(len(a), 32)
        self.assertNotEqual(none.derive(self.state, "another label"), a)

    def test_derive_is_hmac_of_the_label(self):
        none.derive(self.state, "x")
        k = open(self.key, "rb").read()
        self.assertEqual(none.derive(self.state, "rouge machine-area v2"),
                         hmac.new(k, b"rouge machine-area v2", hashlib.sha256).digest())

    def test_probe_answers_without_a_key(self):
        self.assertEqual(none.probe(self.state), 0)

    def test_bad_key_files_refused_never_replaced(self):
        for content, mode in ((b"x" * 31, 0o600), (b"x" * 33, 0o600), (b"x" * 32, 0o644), (b"\0" * 32, 0o600)):
            with open(self.key, "wb") as f:
                f.write(content)
            os.chmod(self.key, mode)
            self.assertEqual(none.probe(self.state), 2, (content[:3], oct(mode)))
            with self.assertRaises(none.Refused):
                none.derive(self.state, "l")
            self.assertEqual(open(self.key, "rb").read(), content)
            os.unlink(self.key)

    def test_link_refused(self):
        other = os.path.join(self.state, "elsewhere")
        with open(other, "wb") as f:
            f.write(b"y" * 32)
        os.chmod(other, 0o600)
        os.symlink(other, self.key)
        self.assertEqual(none.probe(self.state), 2)
        with self.assertRaises(none.Refused):
            none.derive(self.state, "l")

    def test_not_roots_refused(self):
        # The key file really is the tester's; the owner wanted is root, the
        # program's own value.
        if os.geteuid() == 0:
            self.skipTest("run as root: the tester's files are root's")
        none.derive(self.state, "l")
        with mock.patch.object(none, "OWNER", 0):
            self.assertEqual(none.probe(self.state), 2)

    def test_fifo_refused_at_once(self):
        os.mkfifo(self.key, 0o600)
        r = subprocess.run([sys.executable, "-I", "-c", CHILD + "sys.exit(n.probe(sys.argv[2]))", NONE, self.state],
                           capture_output=True, timeout=20)
        self.assertEqual(r.returncode, 2, r.stderr)

    def test_first_derive_holds_the_state_folder(self):
        # Two first derives at once must not both make a key: the second
        # waits for the folder's lock, then reads the key the first made.
        import fcntl
        fd = os.open(self.state, os.O_RDONLY | os.O_DIRECTORY)
        fcntl.flock(fd, fcntl.LOCK_EX)
        p = subprocess.Popen([sys.executable, "-I", "-c", CHILD + "os.write(1, n.derive(sys.argv[2], 'l'))", NONE, self.state], stdout=subprocess.PIPE)
        try:
            time.sleep(1)
            self.assertIsNone(p.poll(), "derive went on while the folder was locked")
            self.assertFalse(os.path.exists(self.key))
        finally:
            fcntl.flock(fd, fcntl.LOCK_UN)
            os.close(fd)
        out, _ = p.communicate(timeout=20)
        self.assertEqual(out, none.derive(self.state, "l"))

    def test_two_first_derives_agree(self):
        prog = CHILD + "os.write(1, n.derive(sys.argv[2], 'l'))"
        for _ in range(5):
            for f in os.listdir(self.state):
                os.unlink(os.path.join(self.state, f))
            ps = [subprocess.Popen([sys.executable, "-I", "-c", prog, NONE, self.state], stdout=subprocess.PIPE)
                  for _ in range(4)]
            outs = {p.communicate(timeout=20)[0] for p in ps}
            self.assertEqual(len(outs), 1)
            self.assertEqual(outs.pop(), none.derive(self.state, "l"))

    def test_clear_syncs_the_folder(self):
        none.derive(self.state, "l")
        synced = []
        real = os.fsync
        def fsync(fd):
            synced.append(stat.S_ISDIR(os.fstat(fd).st_mode))
            real(fd)
        with mock.patch.object(none.os, "fsync", side_effect=fsync):
            none.clear(self.state)
        self.assertIn(True, synced)

    def test_a_left_temporary_file_does_not_count(self):
        with open(self.key + ".new", "wb") as f:
            f.write(b"half")
        none.derive(self.state, "l")
        self.assertEqual(os.lstat(self.key).st_size, 32)

    def test_clear_removes_the_key(self):
        a = none.derive(self.state, "l")
        none.clear(self.state)
        self.assertFalse(os.path.exists(self.key))
        self.assertNotEqual(none.derive(self.state, "l"), a)

    def test_describe_says_the_disk_has_the_key(self):
        d = none.describe()
        self.assertIn("machine-bound=no", d)
        self.assertIn("boot-state=none", d)
        self.assertIn("cleared-by=deleting the file", d)
        self.assertRegex(d, "whoever has the disk has the key")

    def main_out(self, *args):
        """none.main in this process (so its owner is the tester), its
        standard output read from a pipe."""
        r, w = os.pipe()
        saved = os.dup(1)
        try:
            sys.stdout.flush()
            os.dup2(w, 1)
            with mock.patch.dict(os.environ, {"ROUGE_KEEPER_STATE": self.state}):
                rc = none.main(["none", *args])
            sys.stdout.flush()
        finally:
            os.dup2(saved, 1)
            os.close(saved)
            os.close(w)
        with os.fdopen(r, "rb") as f:
            return rc, f.read()

    def test_main_derive_describe_clear(self):
        rc, out = self.main_out("derive", "rouge machine-area v2")
        k = open(self.key, "rb").read()
        self.assertEqual((rc, out), (0, hmac.new(k, b"rouge machine-area v2", hashlib.sha256).digest()))
        rc, out = self.main_out("describe")
        self.assertEqual(rc, 0)
        self.assertIn(b"machine-bound=no", out)
        self.assertEqual(self.main_out("clear"), (0, b""))
        self.assertFalse(os.path.exists(self.key))
        self.assertEqual(self.main_out("derive")[0], 2)

    def test_main_verbs(self):
        # As the program (no key yet, so the owner check is not reached).
        rc, out = self.run_none("probe", "--wait", "1")
        self.assertEqual((rc, out.strip()), (0, b"none"))
        self.assertEqual(self.run_none("frobnicate")[0], 2)
        self.assertEqual(self.run_none("probe", "--wait", "x")[0], 2)


class Main(unittest.TestCase):
    def test_not_root_refused(self):
        with mock.patch.object(ms.os, "geteuid", return_value=1000):
            self.assertEqual(ms.main(["machine-secret", "probe"]), 1)

    def test_key_checks_its_output_before_asking(self):
        # stdout a file: refused before any keeper is asked.
        with tempfile.TemporaryFile() as f, mock.patch.object(ms.os, "geteuid", return_value=0), \
                mock.patch.object(ms, "choose", side_effect=AssertionError("asked")), \
                mock.patch.object(ms.sys.stdout, "fileno", return_value=f.fileno()):
            self.assertEqual(ms.main(["machine-secret", "key", "machine-area"]), 1)


class Output(unittest.TestCase):
    def test_pipe_accepted(self):
        r, w = os.pipe()
        ms.to_pipe(b"x" * 32, w)
        os.close(w)
        self.assertEqual(os.read(r, 64), b"x" * 32)
        os.close(r)

    def test_file_refused(self):
        with tempfile.TemporaryFile() as f:
            with self.assertRaisesRegex(ms.Refused, "only to a pipe"):
                ms.to_pipe(b"x" * 32, f.fileno())
            f.seek(0)
            self.assertEqual(f.read(), b"")

    def test_terminal_or_null_refused(self):
        fd = os.open(os.devnull, os.O_WRONLY)
        try:
            with self.assertRaisesRegex(ms.Refused, "only to a pipe"):
                ms.to_pipe(b"x" * 32, fd)
        finally:
            os.close(fd)


if __name__ == "__main__":
    unittest.main(verbosity=2)
