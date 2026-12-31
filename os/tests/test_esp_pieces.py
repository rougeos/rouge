#!/usr/bin/env python3
"""Unit tests of os/files/bootc/rouge-esp-pieces (task T261): the manifest's
rules, the paths a piece may take, the reading of a variant's files as data
that may be wrong, the choice of the entry that starts next, and the bundles'
folder on an ordinary folder: what is written, confirmed, tried again and
given up, and a cut before every step that changes it (real power cuts, on
FAT, are tested in a VM: os/tests/esp-pieces.py).

    python3 -I os/tests/test_esp_pieces.py
"""
import contextlib
import hashlib
import importlib.machinery
import importlib.util
import io
import json
import os
import stat
import tempfile
import unittest

TOOL = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "files", "bootc", "rouge-esp-pieces")
_loader = importlib.machinery.SourceFileLoader("esp_pieces", TOOL)
_spec = importlib.util.spec_from_loader("esp_pieces", _loader)
E = importlib.util.module_from_spec(_spec)
_loader.exec_module(E)

V1, V2, V3 = "a" * 128, "b" * 128, "c" * 128


def bundle_piece(folder="m1n1", file="bundle.bin", data=b"piece"):
    return {"class": "bundle", "folder": folder, "file": file, "size": len(data), "sha256": hashlib.sha256(data).hexdigest()}


def h16(data):
    return hashlib.sha256(data).hexdigest()[:16]


MACHINE = {"path": "vendorfw/firmware.cpio", "class": "machine"}


class Paths(unittest.TestCase):
    def test_good(self):
        for p in ("m1n1/boot.bin", "vendorfw/firmware.cpio", "a/b/c/d", "rouge-test/piece.bin", "EFI/vendor/x.efi"):
            self.assertEqual(E.esp_path_errors(p), [], p)

    def test_bad(self):
        for p in ("boot.bin", "/m1n1/boot.bin", "m1n1//boot.bin", "m1n1/../boot.bin", "m1n1/.hidden", "../x/y",
                  "a/b/c/d/e", "EFI/BOOT/BOOTAA64.EFI", "efi/boot/x",
                  "EFI/systemd/x", "EFI/Linux/bootc/x.efi", "efi/linux/x", "EFI/rouge/x.bin", "loader/entries/x.conf", "LOADER/x",
                  "m1n1/boot bin", "m1n1/bööt", "loader./x", "m1n1./boot.bin", "m1n1/boot.", "m1n1/", "", "m1n1\\x/y", None, 5, "a/" + "b" * 65):
            self.assertNotEqual(E.esp_path_errors(p), [], repr(p))

    def test_manifest_types_and_folder(self):
        def m(*pieces, format=1):
            return E.manifest_errors({"format": format, "piece": list(pieces)})
        for bad in (True, 1.0):
            self.assertTrue(m(bundle_piece(), format=bad), bad)
        for cls in ([], {}, 1):
            self.assertTrue(m(dict(MACHINE, **{"class": cls})), cls)
        for path in ("m1n1/pending-9", "M1N1/x"):
            self.assertIn("bundle's folder", " ".join(m(bundle_piece(), dict(MACHINE, path=path))), path)
        self.assertEqual(m(bundle_piece(), dict(MACHINE, path="m1n1x/y")), [])

    def test_tree_paths(self):
        self.assertEqual(E.tree_path_errors("boot.bin"), [])
        self.assertEqual(E.tree_path_errors("sub/boot.bin"), [])
        for p in ("manifest.toml", "../x", "/x", ".x", "a/./b", "a//b", ""):
            self.assertNotEqual(E.tree_path_errors(p), [], p)


    def test_folders(self):
        for p in ("m1n1", "a/b/c", "EFI/vendor"):
            self.assertEqual(E.folder_errors(p), [], p)
        for p in ("", "/m1n1", "m1n1/", "a/b/c/d", "../x", ".x", "m1n1.", "loader.", "EFI/BOOT", "efi/linux/x", "loader", "Loader/x", None):
            self.assertNotEqual(E.folder_errors(p), [], repr(p))


class Manifest(unittest.TestCase):
    def good(self, *pieces):
        return {"format": 1, "piece": list(pieces) or [bundle_piece()]}

    def test_good(self):
        self.assertEqual(E.manifest_errors(self.good()), [])
        self.assertEqual(E.manifest_errors(self.good(bundle_piece(), MACHINE)), [])

    def test_format_and_keys(self):
        self.assertTrue(E.manifest_errors({"format": 2, "piece": [bundle_piece()]}))
        self.assertTrue(E.manifest_errors({"piece": [bundle_piece()]}))
        self.assertTrue(E.manifest_errors({"format": 1, "piece": [bundle_piece()], "run": "sh"}))
        self.assertTrue(E.manifest_errors({"format": 1, "piece": []}))
        self.assertTrue(E.manifest_errors({"format": 1, "piece": [MACHINE] * 17}))
        self.assertTrue(E.manifest_errors(self.good(dict(bundle_piece(), exec="x"))))
        self.assertTrue(E.manifest_errors(self.good(dict(MACHINE, file="x"))))
        for cls in ("image", "other"):
            self.assertTrue(E.manifest_errors(self.good(dict(MACHINE, **{"class": cls}))), cls)
        self.assertTrue(E.manifest_errors(self.good(bundle_piece(), bundle_piece("m1n2"))))
        self.assertTrue(E.manifest_errors(self.good(bundle_piece("loader"))))

    def test_sizes_and_hash(self):
        for bad in (0, -1, E.BUNDLE_MAX + 1, True, "5"):
            self.assertTrue(E.manifest_errors(self.good(dict(bundle_piece(), size=bad))), bad)
        for bad in ("A" * 64, "a" * 63, "g" * 64, 5):
            self.assertTrue(E.manifest_errors(self.good(dict(bundle_piece(), sha256=bad))), bad)


class Load(unittest.TestCase):
    def esp(self, d, manifest, files):
        os.makedirs(d, exist_ok=True)
        with open(os.path.join(d, "manifest.toml"), "w") as f:
            f.write(manifest)
        for n, data in files.items():
            os.makedirs(os.path.dirname(os.path.join(d, n)), exist_ok=True)
            with open(os.path.join(d, n), "wb") as f:
                f.write(data)

    def manifest(self, data=b"piece", file="boot.bin"):
        return (f'format = 1\n[[piece]]\nclass = "bundle"\nfolder = "m1n1"\nfile = "{file}"\n'
                f'size = {len(data)}\nsha256 = "{hashlib.sha256(data).hexdigest()}"\n'
                '[[piece]]\npath = "vendorfw/firmware.cpio"\nclass = "machine"\n')

    def load(self, d):
        fd = os.open(d, os.O_RDONLY | os.O_DIRECTORY)
        try:
            return E.load(fd, d)
        finally:
            os.close(fd)

    def test_good(self):
        with tempfile.TemporaryDirectory() as t:
            self.esp(t, self.manifest(), {"boot.bin": b"piece"})
            got = self.load(t)
            self.assertEqual([(p["class"], d) for p, d in got], [("bundle", b"piece"), ("machine", None)])

    def test_wrong_content(self):
        for files in ({"boot.bin": b"piecf"}, {"boot.bin": b"piece!"}, {"boot.bin": b"piec"}, {}):
            with tempfile.TemporaryDirectory() as t:
                self.esp(t, self.manifest(), files)
                with self.assertRaises(E.Refused):
                    self.load(t)

    def test_a_pipe_is_refused_without_waiting(self):
        with tempfile.TemporaryDirectory() as t:
            os.mkfifo(t + "/manifest.toml")
            with self.assertRaises(E.Refused):
                self.load(t)

    def test_links_not_followed(self):
        with tempfile.TemporaryDirectory() as t:
            self.esp(t + "/esp", self.manifest(), {})
            with open(t + "/outside", "wb") as f:
                f.write(b"piece")
            os.symlink(t + "/outside", t + "/esp/boot.bin")
            with self.assertRaises(E.Refused):
                self.load(t + "/esp")
        with tempfile.TemporaryDirectory() as t:
            self.esp(t + "/esp", self.manifest(file="sub/boot.bin"), {})
            os.makedirs(t + "/real")
            with open(t + "/real/boot.bin", "wb") as f:
                f.write(b"piece")
            os.symlink(t + "/real", t + "/esp/sub")
            with self.assertRaises(E.Refused):
                self.load(t + "/esp")
        with tempfile.TemporaryDirectory() as t:
            os.makedirs(t + "/esp")
            with open(t + "/m", "w") as f:
                f.write(self.manifest())
            os.symlink(t + "/m", t + "/esp/manifest.toml")
            with self.assertRaises(E.Refused):
                self.load(t + "/esp")

    def test_not_regular_or_too_big(self):
        with tempfile.TemporaryDirectory() as t:
            self.esp(t, self.manifest(), {})
            os.mkdir(t + "/boot.bin")
            with self.assertRaises(E.Refused):
                self.load(t)
        with tempfile.TemporaryDirectory() as t:
            self.esp(t, self.manifest() + "#" * E.MANIFEST_MAX, {"boot.bin": b"piece"})
            with self.assertRaises(E.Refused):
                self.load(t)
        with tempfile.TemporaryDirectory() as t:
            self.esp(t, "format = 1\n[[piece]\n", {})
            with self.assertRaises(E.Refused):
                self.load(t)

    def test_tree(self):
        with tempfile.TemporaryDirectory() as t:
            self.assertEqual(E.tree_pieces(t), (None, []))
            self.esp(t + "/usr/lib/rouge/variants/demo/esp", self.manifest(), {"boot.bin": b"piece"})
            name, got = E.tree_pieces(t)
            self.assertEqual(name, "demo")
            self.esp(t + "/usr/lib/rouge/variants/other/esp", self.manifest(), {"boot.bin": b"piece"})
            with self.assertRaises(E.Refused):
                E.tree_pieces(t)

    def test_tree_link(self):
        with tempfile.TemporaryDirectory() as t:
            self.esp(t + "/elsewhere/esp", self.manifest(), {"boot.bin": b"piece"})
            os.makedirs(t + "/usr/lib/rouge/variants")
            os.symlink(t + "/elsewhere", t + "/usr/lib/rouge/variants/demo")
            with self.assertRaises((E.Refused, OSError)):
                E.tree_pieces(t)


class NextEntry(unittest.TestCase):
    ENTRIES = {"bootc_rouge-0.1-1.conf": (V1, "bootc-rouge-0"), "bootc_rouge-0.1-0.conf": (V2, "bootc-rouge-1")}

    def test_parse(self):
        text = f"title Rouge\nversion 0.1\nuki /EFI/Linux/bootc/bootc_composefs-{V1}.efi\nsort-key bootc-rouge-0\n"
        self.assertEqual(E.parse_entry(text), (V1, "bootc-rouge-0"))
        self.assertEqual(E.parse_entry("title x\n"), (None, None))

    def test_first_by_sort_key(self):
        self.assertEqual(E.choose_next(self.ENTRIES, "#timeout 3\n", None, None)[0], V1)

    def test_variables(self):
        self.assertEqual(E.choose_next(self.ENTRIES, "", "bootc_rouge-0.1-0.conf", None)[0], V2)
        self.assertEqual(E.choose_next(self.ENTRIES, "", None, "bootc_rouge-0.1-0.conf")[0], V2)
        self.assertEqual(E.choose_next(self.ENTRIES, "", "bootc_rouge-0.1-1.conf", "bootc_rouge-0.1-0.conf")[0], V1)

    def test_the_preferred_entry_goes_before_the_default_while_it_has_tries(self):
        older, newer = "bootc_rouge-0.1-0.conf", "bootc_rouge-0.1-1.conf"
        self.assertEqual(E.choose_next(self.ENTRIES, "", None, None, older)[0], V2)
        self.assertEqual(E.choose_next(self.ENTRIES, "", None, newer, older)[0], V2)
        self.assertEqual(E.choose_next(self.ENTRIES, "", newer, None, older)[0], V1)
        for tries, starts in ("+3", V2), ("+1-2", V2), ("+0-3", V1):
            entries = {newer: self.ENTRIES[newer], older.replace(".conf", f"{tries}.conf"): self.ENTRIES[older]}
            self.assertEqual(E.choose_next(entries, "", None, None, older)[0], starts)

    def test_windows_by_default_answers_for_ours(self):
        older = "bootc_rouge-0.1-0.conf"
        self.assertEqual(E.choose_next(self.ENTRIES, "", None, "auto-windows")[0], V1)
        self.assertEqual(E.choose_next(self.ENTRIES, "", None, "auto-windows", older)[0], V2)
        self.assertEqual(E.choose_next(self.ENTRIES, "", None, older, "auto-windows")[0], V2)

    def test_a_second_windows_by_default_answers_for_ours_too(self):
        self.assertEqual(E.choose_next(self.ENTRIES, "", None, "auto-windows-0123abcd")[0], V1)
        with self.assertRaises(E.Refused):
            E.choose_next(self.ENTRIES, "", None, "auto-windows-old")

    def test_a_one_shot_for_the_screen_answers_what_follows_it(self):
        screen = E.SCREEN_ENTRY
        self.assertEqual(E.choose_next(self.ENTRIES, "", screen, None)[0], V1)
        self.assertEqual(E.choose_next(self.ENTRIES, "", screen, "bootc_rouge-0.1-0.conf")[0], V2)

    def test_an_entry_without_tries_is_last_and_an_empty_one_is_none(self):
        entries = {"a+0-3.conf": (V1, "a"), "b.conf": (V2, "b")}
        self.assertEqual(E.choose_next(entries, "", None, None)[0], V2)
        self.assertEqual(E.choose_next({"a+0-3.conf": (V1, "a")}, "", None, None)[0], V1)
        saved = E.efivar
        with tempfile.TemporaryDirectory() as t:
            os.makedirs(t + "/loader/entries")
            with open(t + "/loader/entries/a.conf", "w") as f:
                f.write(f"sort-key k\nuki /EFI/Linux/bootc/bootc_composefs-{V1}.efi\n")
            open(t + "/loader/entries/b.conf", "w").close()
            E.efivar = lambda n: None
            try:
                self.assertEqual(E.next_entry(t)[0], V1)
            finally:
                E.efivar = saved

    def test_unsure_is_refused(self):
        with self.assertRaises(E.Refused):
            E.choose_next(self.ENTRIES, "default bootc*\n", None, None)
        with self.assertRaises(E.Refused):
            E.choose_next(self.ENTRIES, "preferred bootc*\n", None, None)
        with self.assertRaises(E.Refused):
            E.choose_next(self.ENTRIES, "", None, None, "auto-osx")
        with self.assertRaises(E.Refused):
            E.choose_next(self.ENTRIES, "", "bootc_*", None)
        with self.assertRaises(E.Refused):
            E.choose_next(self.ENTRIES, "", None, "gone.conf")
        with self.assertRaises(E.Refused):
            E.choose_next({}, "", None, None)
        with self.assertRaises(E.Refused):
            E.choose_next(dict(self.ENTRIES, **{"other.conf": (None, None)}), "", None, None)
        with self.assertRaises(E.Refused):
            E.choose_next({"a.conf": (V1, "k"), "b.conf": (V2, "k")}, "", None, None)


class Cut(BaseException):
    pass


class Folder(unittest.TestCase):
    """The bundles' folder, on an ordinary folder."""

    A, B, C = b"A" * 5000, b"B" * 6000, b"C" * 7000

    def setUp(self):
        self.tmp = tempfile.TemporaryDirectory()
        self.dir = self.tmp.name + "/m1n1"
        os.mkdir(self.dir)
        self.dfd = os.open(self.dir, os.O_RDONLY | os.O_DIRECTORY)
        self.saved = {n: getattr(E, n) for n in ("AREA", "RECORD_DIR", "free_bytes", "say", "syncfs", "NOTE")}
        E.NOTE = self.tmp.name + "/note"
        E.syncfs = lambda fd: None  # Linux's; its place in the order: test_each_step_is_durable
        E.AREA, E.RECORD_DIR = "/", self.tmp.name + "/record"
        E.say = lambda msg, level=6: None
        with open(self.dir + "/selector.bin", "wb") as f:
            f.write(b"not ours")

    def tearDown(self):
        for n, v in self.saved.items():
            setattr(E, n, v)
        os.close(self.dfd)
        self.tmp.cleanup()

    def record(self):
        return E.Record()

    def ours(self):
        """{seq: (content, pending)}"""
        bundles, markers = E.scan(self.dfd)
        out = {}
        for n, (name, _, good, _) in bundles.items():
            with open(f"{self.dir}/{name}", "rb") as f:
                data = f.read()
            out[n] = (data if good else None, n in markers)
        return out

    def install(self):
        """A, confirmed, as number 1."""
        seq = E.write(self.dfd, self.A, self.record(), set())
        E.confirm(self.dfd, self.record(), seq)

    def select(self, errors=0):
        """The selector, as agreed: (the bundle it starts, those it skipped
        for their marker, highest first)."""
        bundles, markers = E.scan(self.dfd)
        skipped = []
        for n in sorted(bundles, reverse=True):
            if not bundles[n][2]:
                continue  # a torn file: not started, and not listed
            if n in markers and errors:
                skipped.append(n)
                continue
            return n, skipped
        return None, skipped

    def start(self, data, errors=0):
        """A start of the system: the selector, then what `start` does."""
        started, skipped = self.select(errors)
        r = self.record()
        E.tidy(self.dfd, r, started)
        E.confirm(self.dfd, r, started)
        E.skips(self.dfd, r, started, skipped)
        E.make_newest(self.dfd, data, r, started)
        return started

    def given_up_by_two_cuts(self):
        """A runs; B's first try and its one more are both cut."""
        self.install()
        E.make_newest(self.dfd, self.B, self.record(), 1)
        self.start(self.B, errors=1)
        self.start(self.B, errors=1)
        self.assertTrue(self.record().content(h16(self.B))["given_up"])

    def test_after_two_cuts_an_update_gets_one_try_for_each_image(self):
        def update(image):
            return E.make_newest(self.dfd, self.B, self.record(), 1, at_shutdown=True, image=image)
        self.given_up_by_two_cuts()
        self.assertFalse(E.make_newest(self.dfd, self.B, self.record(), 1))  # not at a start
        self.assertTrue(update(V2))
        self.assertIn((self.B, True), self.ours().values())
        self.assertFalse(self.record().content(h16(self.B))["given_up"])
        self.start(self.B, errors=1)  # that try fails too
        self.assertTrue(self.record().content(h16(self.B))["given_up"])
        self.assertEqual(self.ours(), {1: (self.A, False)})  # not written again
        self.assertFalse(update(V2))  # the same image: no loop
        self.assertTrue(update(V3))
        self.start(self.B)
        self.assertEqual(self.record().data["bundles"], {})  # it started: forgotten
        self.assertIn((self.B, False), self.ours().values())

    def test_a_waiting_copy_of_a_given_up_bundle_is_not_taken(self):
        self.install()
        E.make_newest(self.dfd, self.B, self.record(), 1)
        self.record().set_content(h16(self.B), {"skipped": 2, "given_up": True})
        self.assertFalse(E.make_newest(self.dfd, self.B, self.record(), 1, at_shutdown=True))
        self.assertTrue(E.make_newest(self.dfd, self.B, self.record(), 1, at_shutdown=True, image=V2))
        self.assertEqual(self.ours(), {1: (self.A, False), 3: (self.B, True)})

    def test_two_files_with_one_number(self):
        self.install()
        E.make_newest(self.dfd, self.B, self.record(), 1)
        with open(f"{self.dir}/boot-2-{h16(self.C)}.bin", "wb") as f:
            f.write(self.C)
        before = sorted(os.listdir(self.dir))
        for call in (lambda: E.whole(self.dfd, 1), lambda: E.tidy(self.dfd, self.record(), 1),
                     lambda: E.make_newest(self.dfd, self.C, self.record(), 1)):
            with self.assertRaisesRegex(E.Refused, "two boot files have the number 2"):
                call()
        self.assertEqual(sorted(os.listdir(self.dir)), before)

    def test_an_older_record_never_gives_a_number_again(self):
        self.install()
        E.make_newest(self.dfd, self.B, self.record(), 1)
        r = self.record()
        r.data["last_seq"] = 1
        r.save()
        E.remember(self.dfd, self.record(), 1)
        self.assertEqual(self.record().data["last_seq"], 2)
        self.start(self.B, errors=1)  # 2 is deleted, its retry is 3
        self.assertEqual(self.ours(), {1: (self.A, False), 3: (self.B, True)})

    def test_untried(self):
        self.install()
        r = self.record()
        self.assertFalse(E.untried(self.dfd, r, 1, self.A, self.B))
        E.make_newest(self.dfd, self.B, r, 1)  # B runs, its bundle not yet tried
        self.assertTrue(E.untried(self.dfd, r, 1, self.B, self.C))
        self.assertTrue(E.untried(self.dfd, r, 1, self.B, self.B))
        self.assertFalse(E.untried(self.dfd, r, 1, self.B, self.A))  # the one that did start
        r.set_content(h16(self.B), {"skipped": 2, "given_up": True})
        self.assertFalse(E.untried(self.dfd, r, 1, self.B, self.C))
        r.forget(h16(self.B))
        E.confirm(self.dfd, r, 2)  # confirmed on the partition: it did start once
        self.assertFalse(E.untried(self.dfd, r, 1, self.B, self.C))

    def test_write_confirm_and_names(self):
        self.install()
        self.assertEqual(os.listdir(self.dir).count("selector.bin"), 1)
        self.assertEqual(sorted(os.listdir(self.dir)), [f"boot-1-{h16(self.A)}.bin", "selector.bin"])
        E.make_newest(self.dfd, self.B, self.record(), 1)
        self.assertEqual(sorted(os.listdir(self.dir)),
                         [f"boot-1-{h16(self.A)}.bin", f"boot-2-{h16(self.B)}.bin", "pending-2", "selector.bin"])
        self.assertEqual(self.record().data["last_seq"], 2)

    def test_tried_and_confirmed_then_the_older_one_stays(self):
        self.install()
        E.make_newest(self.dfd, self.B, self.record(), 1)
        self.assertEqual(self.start(self.B), 2)
        self.assertEqual(self.ours(), {1: (self.A, False), 2: (self.B, False)})
        # A stays until a newer one than B is written.
        E.make_newest(self.dfd, self.C, self.record(), 2)
        self.assertEqual(self.ours(), {2: (self.B, False), 3: (self.C, True)})

    def test_skipped_once_retried_then_given_up(self):
        self.install()
        E.make_newest(self.dfd, self.B, self.record(), 1)
        self.assertEqual(self.start(self.B, errors=1), 1)
        self.assertEqual(self.ours(), {1: (self.A, False), 3: (self.B, True)})
        self.assertEqual(self.start(self.B, errors=1), 1)
        self.assertEqual(self.ours(), {1: (self.A, False)})
        self.assertEqual(self.record().data["bundles"][h16(self.B)], {"skipped": 2, "given_up": True, "counted": 3})
        # Never written again, by a start or a later staged image.
        self.start(self.B)
        E.make_newest(self.dfd, self.B, self.record(), 1)
        self.assertEqual(self.ours(), {1: (self.A, False)})

    def test_skipped_once_then_starts(self):
        self.install()
        E.make_newest(self.dfd, self.B, self.record(), 1)
        self.start(self.B, errors=1)
        self.assertEqual(self.start(self.B), 3)
        self.assertEqual(self.ours(), {1: (self.A, False), 3: (self.B, False)})
        self.assertNotIn(h16(self.B), self.record().data["bundles"])

    def test_a_torn_file_is_not_a_try(self):
        self.install()
        E.make_newest(self.dfd, self.B, self.record(), 1)
        with open(f"{self.dir}/boot-2-{h16(self.B)}.bin", "r+b") as f:
            f.truncate(10)
        self.assertEqual(self.select(errors=1), (1, []))
        self.start(self.B, errors=1)
        self.assertEqual(self.ours(), {1: (self.A, False), 3: (self.B, True)})
        self.assertNotIn(h16(self.B), self.record().data["bundles"])

    def test_without_the_machine_area(self):
        self.install()
        E.make_newest(self.dfd, self.B, self.record(), 1)
        E.AREA = self.tmp.name  # not a mount point
        for _ in range(3):
            self.assertEqual(self.start(self.B, errors=1), 1)
            self.assertEqual(self.ours(), {1: (self.A, False)})
        # A shutdown still writes.
        E.make_newest(self.dfd, self.B, self.record(), 1, at_shutdown=True)
        self.assertEqual(sorted(c for c, _ in self.ours().values()), [self.A, self.B])

    def test_rollback(self):
        self.install()
        E.make_newest(self.dfd, self.B, self.record(), 1)
        self.start(self.B)
        # The old image first starts on the newer bundle, then takes it back.
        self.assertEqual(self.start(self.A), 2)
        self.assertEqual(self.ours(), {1: (self.A, False)})

    def test_rollback_when_the_old_one_is_gone(self):
        self.install()
        E.make_newest(self.dfd, self.B, self.record(), 1)
        self.start(self.B)
        E.delete(self.dfd, 1)
        self.start(self.A)
        self.assertEqual(self.ours(), {2: (self.B, False), 3: (self.A, True)})

    def test_room(self):
        self.install()
        E.make_newest(self.dfd, self.B, self.record(), 1)
        self.start(self.B)
        E.free_bytes = lambda dfd: 0
        before = sorted(os.listdir(self.dir))
        # A (5000 bytes) would go, and its room is not enough with the margin.
        with self.assertRaisesRegex(E.Refused, "not enough room"):
            E.make_newest(self.dfd, self.C, self.record(), 2)
        self.assertEqual(sorted(os.listdir(self.dir)), before)
        E.free_bytes = lambda dfd: E.MARGIN + (1 << 20)
        E.make_newest(self.dfd, self.C, self.record(), 2)
        self.assertEqual(self.ours(), {2: (self.B, False), 3: (self.C, True)})

    def test_the_retry_needs_room_for_two(self):
        self.install()
        E.make_newest(self.dfd, self.B, self.record(), 1)
        # Room for the confirmed one and one more: the retry is written.
        E.free_bytes = lambda dfd: E.MARGIN + (1 << 20)
        self.start(self.B, errors=1)
        self.assertEqual(self.ours(), {1: (self.A, False), 3: (self.B, True)})

    def test_no_room_for_the_retry_leaves_no_pending_one(self):
        self.install()
        E.make_newest(self.dfd, self.B, self.record(), 1)
        E.free_bytes = lambda dfd: 0
        with self.assertRaises(E.Refused):
            self.start(self.B, errors=1)
        self.assertEqual(self.ours(), {1: (self.A, False)})
        self.assertEqual(self.record().data["bundles"][h16(self.B)]["skipped"], 1)

    def test_each_step_is_durable(self):
        log = []
        real = {n: getattr(os, n) for n in ("fsync", "unlink", "sync")}
        E.syncfs = lambda fd: log.append("syncfs")
        os.fsync = lambda fd: log.append("dir" if stat.S_ISDIR(os.fstat(fd).st_mode) else "file")
        os.unlink = lambda *a, **k: (log.append("unlink"), real["unlink"](*a, **k))[1]
        os.sync = lambda: self.fail("os.sync waits for every disk of the machine")
        try:
            E.create(self.dfd, 7, self.A)
            E.delete(self.dfd, 7)
        finally:
            for n, f in real.items():
                setattr(os, n, f)
        step = ["syncfs", "dir"]
        self.assertEqual(log, 2 * (["file"] + step) + 2 * (["unlink"] + step))

    def test_what_is_not_a_file_is_not_ours(self):
        self.install()
        os.mkdir(self.dir + "/pending-1")
        os.symlink("selector.bin", f"{self.dir}/boot-9-{h16(self.B)}.bin")
        self.assertEqual(E.scan(self.dfd)[1], {})
        E.delete(self.dfd, 9)
        self.assertIn(f"boot-9-{h16(self.B)}.bin", os.listdir(self.dir))
        with self.assertRaisesRegex(E.Refused, "restart, then try again"):
            E.whole(self.dfd, 9)
        E.whole(self.dfd, 1)

    def test_what_is_not_ours_stays(self):
        os.mkdir(self.dir + "/sub")
        for n in ("boot-1-zz.bin", "pending-x", "BOOT.BIN"):
            with open(f"{self.dir}/{n}", "wb") as f:
                f.write(b"x")
        self.install()
        self.start(self.B)
        for n in ("sub", "boot-1-zz.bin", "pending-x", "BOOT.BIN", "selector.bin"):
            self.assertIn(n, os.listdir(self.dir))

    def installed_a_b(self):
        """A, then B tried and confirmed: the machine started on B (2)."""
        self.install()
        E.make_newest(self.dfd, self.B, self.record(), 1)
        self.start(self.B)

    def test_shutdown_never_deletes_the_started_one(self):
        # A, B, then A's image staged again: nothing moves at shutdown, and
        # the new image's first start takes the newer one away.
        self.installed_a_b()
        before = self.ours()
        self.assertFalse(self.cut_at(1, lambda: E.make_newest(self.dfd, self.A, self.record(), 2, at_shutdown=True)))
        self.assertEqual(self.ours(), before)
        self.assertEqual(self.start(self.A), 2)
        self.assertEqual(self.ours(), {1: (self.A, False)})

    def test_cuts_at_the_first_start_after_an_older_version(self):
        def prepare():
            self.installed_a_b()
            E.make_newest(self.dfd, self.A, self.record(), 2, at_shutdown=True)

        def after(step):
            self.start(self.A)
            self.assertEqual(self.ours(), {1: (self.A, False)}, step)

        # The one change there is (the newer file, which has no marker), cut
        # before and after it.
        for step in (1, 2):
            self.tearDown()
            self.setUp()
            prepare()
            self.cut_at(step, lambda: self.start(self.A))
            self.assertIn(self.select()[0], (1, 2), step)
            after(step)

    def test_cuts_in_a_write_at_shutdown_keep_the_started_one(self):
        def after(step):
            self.assertEqual(self.ours()[2], (self.B, False), step)

        self.cuts(self.installed_a_b,
                  lambda: E.make_newest(self.dfd, self.C, self.record(), 2, at_shutdown=True), after)

    def test_newer_than_the_started_one_goes_at_shutdown(self):
        self.install()
        E.make_newest(self.dfd, self.B, self.record(), 1)
        E.make_newest(self.dfd, self.A, self.record(), 1, at_shutdown=True)
        self.assertEqual(self.ours(), {1: (self.A, False)})

    def test_the_last_number(self):
        self.install()
        last = E.SEQ_MAX
        for n in (last, last + 1):
            for name, data in ((f"boot-{n}-{h16(self.B)}.bin", self.B), (f"pending-{n}", b"")):
                with open(f"{self.dir}/{name}", "wb") as f:
                    f.write(data)
        self.assertEqual(sorted(E.scan(self.dfd)[0]), [1, last])
        E.delete(self.dfd, last)
        r = self.record()
        r.data["last_seq"] = last
        before = sorted(os.listdir(self.dir))
        with self.assertRaisesRegex(E.Refused, "more than the selector reads"):
            E.write(self.dfd, self.C, r, set())
        self.assertEqual(sorted(os.listdir(self.dir)), before)
        r.data["last_seq"] = last - 1
        self.assertEqual(E.write(self.dfd, self.C, r, {1}), last)
        self.assertIn(f"boot-{last + 1}-{h16(self.B)}.bin", os.listdir(self.dir))

    def test_how_a_problem_ends(self):
        def of():
            return (self.record().data["problem"] or {}).get("of")
        self.record().problem("start", "no room")
        self.record().settled("start")
        self.assertIsNone(of())
        self.record().problem("update", "held back")
        self.record().problem("start", "no room")
        self.assertEqual(of(), "update")
        self.record().settled("start")
        self.assertEqual(of(), "update")
        E.write(self.dfd, self.A, self.record(), set())
        self.assertEqual(of(), "update")
        self.record().settled("update")
        self.assertIsNone(of())

    def deleted_under_us(self):
        """B runs, started on C's newer bundle (3), which the start deletes."""
        self.installed_a_b()
        E.make_newest(self.dfd, self.C, self.record(), 2)
        self.assertEqual(self.start(self.B), 3)
        self.assertEqual(sorted(self.ours()), [2])

    def test_a_started_bundle_is_noted_before_it_is_deleted(self):
        self.installed_a_b()
        E.make_newest(self.dfd, self.C, self.record(), 2)
        real = os.unlink
        seen = []
        os.unlink = lambda *a, **k: (seen.append(E.noted()), real(*a, **k))[1]
        try:
            E.make_newest(self.dfd, self.B, self.record(), 3)
        finally:
            os.unlink = real
        self.assertEqual(seen, [3, 3])  # the file, then its marker
        self.assertEqual(sorted(self.ours()), [2])

    def test_no_note_no_delete(self):
        self.installed_a_b()
        E.make_newest(self.dfd, self.C, self.record(), 2)
        E.NOTE = self.tmp.name + "/no/such/folder"
        self.start(self.B)
        self.assertEqual(sorted(self.ours()), [2, 3])

    def test_noted_and_gone_is_in_order(self):
        self.deleted_under_us()
        E.whole(self.dfd, 3)
        E.make_newest(self.dfd, self.A, self.record(), 3, at_shutdown=True)
        got = self.ours()
        self.assertEqual(sorted(c for c, _ in got.values()), [self.A, self.B])
        self.assertGreater(max(got), 3)

    def test_noted_without_a_confirmed_one_is_refused(self):
        self.deleted_under_us()
        with open(self.dir + "/pending-2", "wb"):
            pass
        with self.assertRaises(E.Refused):
            E.whole(self.dfd, 3)

    def test_any_other_missing_number_is_refused(self):
        self.deleted_under_us()
        for n in (1, 4):
            with self.assertRaises(E.Refused):
                E.whole(self.dfd, n)

    def test_noted_but_still_there_counts_as_any_other(self):
        self.installed_a_b()
        E.note_deleted(2)
        with open(f"{self.dir}/boot-2-{h16(self.B)}.bin", "r+b") as f:
            f.truncate(10)
        with self.assertRaises(E.Refused):
            E.whole(self.dfd, 2)

    def test_the_noted_number_is_not_used_again(self):
        self.deleted_under_us()
        r = self.record()
        r.data["last_seq"] = 0  # as without the machine area
        self.assertEqual(E.write(self.dfd, self.C, r, {2}), 4)

    def cut_at(self, step, action):
        """ACTION with the machine dead from its STEP'th change of the disk:
        True when it was reached."""
        real = {n: getattr(os, n) for n in ("open", "write", "unlink", "rename")}
        count = [0]

        def changes():
            count[0] += 1
            if count[0] >= step:
                raise Cut()

        def opened(path, flags, *a, **k):
            if flags & os.O_CREAT:
                changes()
            return real["open"](path, flags, *a, **k)

        def written(fd, data):
            if count[0] + 1 >= step:
                real["write"](fd, data[:len(data) // 2])
            changes()
            return real["write"](fd, data)

        def unlinked(*a, **k):
            changes()
            return real["unlink"](*a, **k)

        def renamed(*a, **k):
            changes()
            return real["rename"](*a, **k)

        os.open, os.write, os.unlink, os.rename = opened, written, unlinked, renamed
        try:
            action()
            return False
        except Cut:
            return True
        finally:
            for n, f in real.items():
                setattr(os, n, f)

    def cuts(self, prepare, action, after):
        """ACTION cut before each of its changes. At every cut the selector
        has a whole bundle to start, no torn file stands unmarked, and what
        follows ends as AFTER says."""
        for step in range(1, 60):
            self.tearDown()
            self.setUp()
            prepare()
            if not self.cut_at(step, action):
                self.assertGreater(step, 2)
                return
            self.assertIsNotNone(self.select(errors=1)[0], step)
            self.assertNotIn((None, False), self.ours().values(), step)
            after(step)
        self.fail("the action never ended")

    def test_cuts_in_a_write(self):
        def prepare():
            self.install()
            E.make_newest(self.dfd, self.B, self.record(), 1)
            self.start(self.B)

        def after(step):
            E.tidy(self.dfd, self.record(), 2)
            E.make_newest(self.dfd, self.C, self.record(), 2)
            got = self.ours()
            self.assertEqual(sorted(c for c, _ in got.values()), [self.B, self.C], step)
            self.assertEqual(self.start(self.C), max(got), step)

        self.cuts(prepare, lambda: E.make_newest(self.dfd, self.C, self.record(), 2), after)

    def test_cuts_in_a_retry_and_in_giving_up(self):
        def prepare():
            self.install()
            E.make_newest(self.dfd, self.B, self.record(), 1)

        def after(step):
            for _ in range(3):
                self.start(self.B, errors=1)
            self.assertEqual(self.ours(), {1: (self.A, False)}, step)
            self.assertTrue(self.record().data["bundles"][h16(self.B)]["given_up"], step)

        self.cuts(prepare, lambda: self.start(self.B, errors=1), after)

        def prepare_second():
            prepare()
            self.start(self.B, errors=1)

        self.cuts(prepare_second, lambda: self.start(self.B, errors=1), after)

    def test_a_failure_is_counted_once_however_often_it_is_cut(self):
        def prepare():
            self.install()
            E.make_newest(self.dfd, self.B, self.record(), 1)

        def skip():
            E.skips(self.dfd, self.record(), 1, [2])

        def after(step):
            skip()
            self.assertEqual(self.record().content(h16(self.B))["skipped"], 1, step)
            self.assertEqual(self.ours(), {1: (self.A, False)}, step)
        self.cuts(prepare, skip, after)

    def test_cuts_in_a_confirm(self):
        def prepare():
            self.install()
            E.make_newest(self.dfd, self.B, self.record(), 1)

        def after(step):
            self.start(self.B)
            self.assertEqual(self.ours(), {1: (self.A, False), 2: (self.B, False)}, step)

        prepare()
        self.cut_at(1, lambda: E.confirm(self.dfd, self.record(), 2))
        after(1)


class Machine(unittest.TestCase):
    """The commands' decisions, with the machine replaced by stand-ins."""

    NAMES = ("booted", "bundle_of", "chosen", "next_entry", "bundle_folder", "make_newest", "tidy", "confirm",
             "skips", "whole", "deployment_tree", "finalize_pending", "say", "Record", "STAGED", "LOCK", "LOCK_WAIT",
             "RELEASED", "READY", "remember", "untried", "running_bundle", "efivar", "tree_pieces")

    def setUp(self):
        self.saved = {n: getattr(E, n) for n in self.NAMES}
        self.tmp = tempfile.TemporaryDirectory()
        self.calls = []
        test = self

        class Record:
            def problem(self, of, text):
                test.calls.append(("problem", of, text))

            def settled(self, by):
                test.calls.append(("settled", by))
        E.Record = Record
        E.say = lambda msg, level=6: None
        E.STAGED, E.LOCK = self.tmp.name + "/staged-deployment", self.tmp.name + "/lock"
        E.finalize_pending = lambda: True
        E.RELEASED, E.READY = self.tmp.name + "/released", self.tmp.name + "/ready"
        E.untried = lambda *a: False
        E.remember = lambda *a: None
        E.next_entry = lambda mnt: (V1, "first entry")
        E.booted = lambda: V1
        E.chosen = lambda n: [4] if n.endswith("seq") else []
        self.folders = {"/": "m1n1", "/x": "m1n1"}
        E.bundle_of = lambda root: (("demo", bundle_piece(self.folders[root]), b"piece", [])
                                    if self.folders[root] else None)

        @contextlib.contextmanager
        def tree(v):
            yield "/x"

        @contextlib.contextmanager
        def folder(f):
            self.calls.append(("folder", f))
            yield "/nowhere", -1
        E.deployment_tree, E.bundle_folder = tree, folder

        def newest(dfd, data, record, started, at_shutdown=False, image=None):
            self.calls.append(("newest", started, at_shutdown, self.locked_in_file()))
            return True
        E.make_newest = newest
        E.tidy = E.confirm = E.skips = E.whole = lambda *a: None
        self.stage()

    def tearDown(self):
        for n, f in self.saved.items():
            setattr(E, n, f)
        self.tmp.cleanup()

    def stage(self, text=None):
        with open(E.STAGED, "w") as f:
            f.write(text or f'{{"depl_id":"{V3}","finalization_locked":false,"later":[1]}}')

    def locked_in_file(self):
        with contextlib.suppress(OSError, ValueError, KeyError):
            with open(E.STAGED) as f:
                return json.load(f)["finalization_locked"]

    def kinds(self):
        return [c[0] for c in self.calls]

    def boom(self, *a, **_):
        raise E.Refused("not enough room")

    def held(self, why):
        self.assertEqual(E.cmd_shutdown(), 1)
        self.assertIs(self.locked_in_file(), True)
        self.assertEqual(self.calls[-1][:2], ("problem", "update"))
        self.assertIn(why, self.calls[-1][2])

    def test_shutdown_holds_first_and_releases_after_the_write(self):
        self.assertEqual(E.cmd_shutdown(), 0)
        self.assertIn(("newest", 4, True, True), self.calls)
        self.assertEqual(self.calls[-1], ("settled", "update"))
        self.assertIs(self.locked_in_file(), False)
        with open(E.STAGED) as f:
            self.assertEqual(json.load(f)["later"], [1])

    def test_shutdown_leaves_alone(self):
        E.finalize_pending = lambda: False
        self.assertEqual(E.cmd_shutdown(), 0)
        E.finalize_pending = lambda: True
        self.stage(f'{{"depl_id":"{V3}","finalization_locked":true}}')
        self.assertEqual(E.cmd_shutdown(), 0)
        self.assertIs(self.locked_in_file(), True)
        self.stage()
        E.chosen = lambda n: []
        self.assertEqual(E.cmd_shutdown(), 0)
        self.assertIs(self.locked_in_file(), False)
        os.unlink(E.STAGED)
        self.assertEqual(E.cmd_shutdown(), 0)
        self.assertEqual(self.calls, [])

    def test_a_failure_holds_the_update_back(self):
        E.make_newest = self.boom
        self.held("not enough room")

    def test_whatever_stops_it_holds_the_update_back(self):
        def stopped(*a, **k):
            raise E.Interrupted("stopped by signal SIGTERM")
        for name, why in (("make_newest", "SIGTERM"), ("deployment_tree", "SIGTERM"), ("finalize_pending", "SIGTERM")):
            self.stage()
            was = getattr(E, name)
            setattr(E, name, stopped)
            self.held(why)
            setattr(E, name, was)
        self.stage()
        E.LOCK_WAIT = 0.3
        with E.locked():
            self.held("held the lock")
        self.stage('{"depl_id":"x","finalization_locked":false}')
        self.held("names no deployment")
        self.stage()
        E.chosen = lambda n: [0]
        self.held("not one number")

    def test_no_bundle_or_another_folder_is_held_back(self):
        self.folders["/x"] = None
        self.held("declares no boot bundle")
        self.stage()
        self.folders["/x"] = "other"
        self.held("in other")
        self.assertNotIn("newest", self.kinds())

    def test_a_failure_never_stops_an_update_elsewhere(self):
        E.make_newest = self.boom
        self.folders["/"] = None
        self.assertEqual(E.cmd_shutdown(), 1)
        self.assertIs(self.locked_in_file(), False)
        self.folders["/x"] = None
        self.assertEqual(E.cmd_shutdown(), 0)

    def test_ready(self):
        self.assertEqual(E.cmd_ready(V3), 0)
        self.assertEqual(self.kinds(), ["folder", "newest"])
        self.assertEqual(self.calls[-1][1:3], (4, True))
        self.assertIs(self.locked_in_file(), False)
        E.make_newest = self.boom
        with self.assertRaises(E.Refused):
            E.cmd_ready(V3)
        with self.assertRaises(E.Refused):
            E.cmd_ready("../x")
        E.chosen = lambda n: []
        self.calls.clear()
        self.assertEqual(E.cmd_ready(V3), 0)
        self.assertEqual(self.calls, [])

    def test_start(self):
        # An image staged: nothing ends a problem.
        self.assertEqual(E.cmd_start(), 0)
        self.assertEqual(self.kinds(), ["folder", "newest"])
        self.calls.clear()
        os.unlink(E.STAGED)
        self.assertEqual(E.cmd_start(), 0)
        self.assertEqual(self.calls[-1], ("settled", "start"))
        self.calls.clear()
        E.next_entry = lambda mnt: (V2, "one shot")
        self.assertEqual(E.cmd_start(), 0)
        self.assertEqual(self.kinds(), ["folder"])
        self.calls.clear()
        E.chosen = lambda n: []
        self.assertEqual(E.cmd_start(), 0)
        self.assertEqual(self.calls, [])

    def test_start_confirms_before_an_odd_entry(self):
        def odd(mnt):
            raise E.Refused("loader.conf names a default entry")
        E.next_entry = odd
        E.confirm = lambda *a: self.calls.append(("confirm",))
        with self.assertRaises(E.Refused):
            E.cmd_start()
        self.assertEqual(self.kinds(), ["folder", "confirm", "problem"])

    def test_a_signal_at_a_start_is_no_problem(self):
        def stopped(*a):
            raise E.Interrupted("stopped by signal SIGTERM")
        E.skips = stopped
        with self.assertRaises(E.Interrupted):
            E.cmd_start()
        self.assertNotIn("problem", self.kinds())

    def test_a_given_up_bundle_holds_the_update_back(self):
        E.make_newest = lambda *a, **k: False
        self.held("did not start twice")

    def test_an_untried_running_bundle_holds_an_update_not_a_going_back(self):
        E.untried = lambda *a: True
        self.assertEqual(E.cmd_ready(V2), 0)
        self.assertIn("newest", self.kinds())
        self.held("have not been tried")

    def test_start_after_ready_makes_nothing_newest(self):
        self.stage('{"depl_id":"x","finalization_locked":true}')
        self.assertEqual(E.cmd_ready(V2), 0)
        self.calls.clear()
        self.assertEqual(E.cmd_start(), 0)
        self.assertNotIn("newest", self.kinds())

    def test_a_ready_that_fails_leaves_no_note(self):
        E.make_newest = self.boom
        with self.assertRaises(E.Refused):
            E.cmd_ready(V2)
        self.assertFalse(os.path.exists(E.READY))

    def test_no_room_at_a_start_is_recorded(self):
        def full(*a, **k):
            raise OSError(28, "No space left on device")
        E.make_newest = full
        with self.assertRaises(OSError):
            E.cmd_start()
        self.assertEqual(self.calls[-1][:2], ("problem", "start"))
        self.assertIn("No space left", self.calls[-1][2])

    def test_gate(self):
        self.assertEqual(E.cmd_gate(), 1)  # nothing ran, or it was killed before the hold
        self.assertEqual(E.cmd_shutdown(), 0)
        self.assertEqual(E.cmd_gate(), 0)
        self.stage(f'{{"depl_id":"{V2}","finalization_locked":false}}')
        self.assertEqual(E.cmd_gate(), 1)  # staged after our run
        self.stage(f'{{"depl_id":"{V2}","finalization_locked":true}}')
        self.assertEqual(E.cmd_gate(), 0)  # bootc's own to leave
        os.unlink(E.STAGED)
        self.assertEqual(E.cmd_gate(), 0)

    def test_gate_elsewhere(self):
        E.chosen = lambda n: []  # no selector
        self.assertEqual(E.cmd_gate(), 0)
        E.chosen = lambda n: [4] if n.endswith("seq") else []
        self.folders["/"] = None
        self.assertEqual(E.cmd_gate(), 0)

    def test_a_failed_run_takes_the_note_away(self):
        self.assertEqual(E.cmd_shutdown(), 0)
        self.stage()
        E.make_newest = self.boom
        self.assertEqual(E.cmd_shutdown(), 1)
        self.assertFalse(os.path.exists(E.RELEASED))

    def test_an_unreadable_running_declaration_makes_no_folder(self):
        E.running_bundle = lambda: (True, None)
        self.held("cannot be read")
        self.assertNotIn("folder", self.kinds())

    def test_a_stop_is_not_swallowed_by_a_look(self):
        def stop(*a):
            raise E.Interrupted("stopped by signal SIGTERM")
        E.bundle_of = E.chosen = stop
        for look in (E.running_bundle, E.selector_there):
            with self.assertRaises(E.Interrupted):
                look()

    def test_chosen(self):
        E.chosen = self.saved["chosen"]
        with tempfile.TemporaryDirectory() as t:
            os.environ["ROUGE_ESP_PIECES_CHOSEN"] = t
            try:
                self.assertIsNone(E.selected())
                with open(t + "/rouge,stage2-skipped", "wb") as f:
                    f.write(b"")
                self.assertEqual(E.chosen("rouge,stage2-skipped"), [])
                with open(t + "/rouge,stage2-skipped", "wb") as f:
                    f.write(b"\xff\xff\xff\xff\0\0\0\5")
                self.assertEqual(E.chosen("rouge,stage2-skipped"), [2**32 - 1, 5])
                for bad in (b"12\0", b"\0\0\0\0", b"\0\0\0\1\0\0\0\2"):
                    with open(t + "/rouge,stage2-seq", "wb") as f:
                        f.write(bad)
                    with self.assertRaises(E.Refused):
                        E.selected()
                with open(t + "/rouge,stage2-seq", "wb") as f:
                    f.write(b"\0\0\0\7")
                self.assertEqual(E.selected(), 7)
            finally:
                del os.environ["ROUGE_ESP_PIECES_CHOSEN"]


class Unmount(unittest.TestCase):
    def test_a_failed_unmount_is_no_failure(self):
        saved = E.subprocess.run
        with tempfile.TemporaryDirectory() as t:
            with open(t + "/kept", "w"):
                pass
            E.subprocess.run = lambda *a, **k: None
            try:
                E.unmount(t)  # the folder cannot be removed
            finally:
                E.subprocess.run = saved


class Check(unittest.TestCase):
    """`check ROOT`, as seal-image runs it: one line a piece."""

    def test_lines(self):
        with tempfile.TemporaryDirectory() as t:
            Load().esp(t + "/usr/lib/rouge/variants/demo/esp", Load().manifest(), {"boot.bin": b"piece"})
            out = io.StringIO()
            with contextlib.redirect_stdout(out):
                self.assertEqual(E.cmd_check(t), 0)
            h = hashlib.sha256(b"piece").hexdigest()
            self.assertEqual(out.getvalue().splitlines(),
                             [f"esp_piece=m1n1 bundle {h} 5 demo", "esp_piece=vendorfw/firmware.cpio machine"])

    def test_share_refused(self):
        with tempfile.TemporaryDirectory() as t:
            Load().esp(t + "/usr/share/rouge/variants/demo/esp", Load().manifest(), {"boot.bin": b"piece"})
            with self.assertRaises(E.Refused):
                E.cmd_check(t)


class VariantCheck(unittest.TestCase):
    """os/tools/variant-check's rule 5, on owners maps made here."""

    def run_check(self, files, element="rouge:variants/demo/esp.bst"):
        vc_loader = importlib.machinery.SourceFileLoader(
            "variant_check", os.path.join(os.path.dirname(TOOL), "..", "..", "tools", "variant-check"))
        vc = importlib.util.module_from_spec(importlib.util.spec_from_loader("variant_check", vc_loader))
        vc_loader.exec_module(vc)
        with tempfile.TemporaryDirectory() as t:
            os.makedirs(t + "/os/files/variants/demo")
            with open(t + "/os/files/variants/demo/allowed-paths", "w") as f:
                f.write("usr/lib/rouge/variants/demo/**\nusr/share/rouge/variants/demo/**\n")
            vc.REPO = t
            g = {"version": 1, "elements": ["rouge:x.bst"], "files": [["usr/bin/x", 0, "d"]]}
            v = {"version": 1, "elements": ["rouge:x.bst", element],
                 "files": [["usr/bin/x", 0, "d"]] + [[p, 1, "e"] for p in files]}
            for n, d in (("g", g), ("v", v)):
                with open(f"{t}/{n}.json", "w") as f:
                    json.dump(d, f)
            out = io.StringIO()
            with contextlib.redirect_stdout(out):
                rc = vc.main(["variant-check", "demo", t + "/g.json", t + "/v.json"])
            return rc, out.getvalue()

    def test_the_listed_element(self):
        element = "rouge:rouge/esp-pieces.bst"
        with open(os.path.join(os.path.dirname(TOOL), "..", "..", "elements", "rouge", "esp-pieces.bst")) as f:
            bst = f.read()
        own = ["usr/libexec/rouge/esp-pieces", "usr/lib/rouge/area.d/rouge-esp-pieces.conf",
               "usr/lib/systemd/system/bootc-finalize-staged.service.d/50-rouge-esp-pieces.conf"]
        for unit in ("rouge-esp-pieces.service", "rouge-esp-pieces-confirm.service"):
            self.assertIn(unit, bst)
            own += [f"usr/lib/systemd/system/{unit}", f"usr/lib/systemd/system/multi-user.target.wants/{unit}"]
        rc, out = self.run_check(own, element)
        self.assertEqual(rc, 0, out)
        rc, out = self.run_check(["usr/bin/other"], element)
        self.assertEqual(rc, 1, out)

    def test_the_vm_tests_images_have_all_of_it(self):
        def load(name, path):
            loader = importlib.machinery.SourceFileLoader(name, path)
            module = importlib.util.module_from_spec(importlib.util.spec_from_loader(name, loader))
            loader.exec_module(module)
            return module
        here = os.path.dirname(os.path.abspath(__file__))
        listed = load("variant_check", os.path.join(here, "..", "tools", "variant-check")).LISTED["rouge:rouge/esp-pieces.bst"]
        made = load("esp_pieces_vm", os.path.join(here, "esp-pieces.py")).INSTALLED
        self.assertEqual({p[1:] for p in made}, {p for p in listed if ".wants/" not in p})
        for _, source in made.values():
            self.assertTrue(os.path.isfile(os.path.join(here, "..", "files", source)), source)

    def test_rule_5(self):
        lib = "usr/lib/rouge/variants/demo/esp/"
        self.assertEqual(self.run_check([lib + "manifest.toml", lib + "boot.bin"])[0], 0)
        rc, out = self.run_check([lib + "boot.bin"])
        self.assertEqual(rc, 1, out)
        self.assertIn("no manifest.toml", out)
        rc, out = self.run_check(["usr/share/rouge/variants/demo/esp/manifest.toml"])
        self.assertEqual(rc, 1, out)
        self.assertIn("not under /usr/share", out)
        self.assertEqual(self.run_check(["usr/share/rouge/variants/demo/other.txt"])[0], 0)


if __name__ == "__main__":
    unittest.main(verbosity=1)
