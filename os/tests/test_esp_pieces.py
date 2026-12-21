#!/usr/bin/env python3
"""Unit tests of os/files/bootc/rouge-esp-pieces (task T261): the manifest's
rules, the paths a piece may take, the reading of a variant's files as data
that may be wrong, the choice of the entry that starts next, and the write
protocol's steps on an ordinary folder (the power cuts are tested in a VM:
os/tests/esp-pieces.py).

    python3 -I os/tests/test_esp_pieces.py
"""
import hashlib
import importlib.machinery
import importlib.util
import os
import tempfile
import unittest

TOOL = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "files", "bootc", "rouge-esp-pieces")
_loader = importlib.machinery.SourceFileLoader("esp_pieces", TOOL)
_spec = importlib.util.spec_from_loader("esp_pieces", _loader)
E = importlib.util.module_from_spec(_spec)
_loader.exec_module(E)

V1, V2, V3 = "a" * 128, "b" * 128, "c" * 128


def image_piece(path="m1n1/boot.bin", file="boot.bin", data=b"piece"):
    return {"path": path, "class": "image", "file": file, "size": len(data), "sha256": hashlib.sha256(data).hexdigest()}


class Paths(unittest.TestCase):
    def test_good(self):
        for p in ("m1n1/boot.bin", "vendorfw/firmware.cpio", "a/b/c/d", "rouge-test/piece.bin", "EFI/vendor/x.efi"):
            self.assertEqual(E.esp_path_errors(p), [], p)

    def test_bad(self):
        for p in ("boot.bin", "/m1n1/boot.bin", "m1n1//boot.bin", "m1n1/../boot.bin", "m1n1/.hidden", "../x/y",
                  "a/b/c/d/e", "m1n1/boot.bin.new", "m1n1/BOOT.BIN.NEW", "EFI/BOOT/BOOTAA64.EFI", "efi/boot/x",
                  "EFI/systemd/x", "EFI/Linux/bootc/x.efi", "efi/linux/x", "loader/entries/x.conf", "LOADER/x",
                  "m1n1/boot bin", "m1n1/bööt", "m1n1/", "", "m1n1\\x/y", None, 5, "a/" + "b" * 65):
            self.assertNotEqual(E.esp_path_errors(p), [], repr(p))

    def test_tree_paths(self):
        self.assertEqual(E.tree_path_errors("boot.bin"), [])
        self.assertEqual(E.tree_path_errors("sub/boot.bin"), [])
        for p in ("manifest.toml", "../x", "/x", ".x", "a/./b", "a//b", ""):
            self.assertNotEqual(E.tree_path_errors(p), [], p)


class Manifest(unittest.TestCase):
    def good(self, *pieces):
        return {"format": 1, "piece": list(pieces) or [image_piece()]}

    def test_good(self):
        self.assertEqual(E.manifest_errors(self.good()), [])
        self.assertEqual(E.manifest_errors(self.good(image_piece(), {"path": "vendorfw/firmware.cpio", "class": "machine"})), [])

    def test_format_and_keys(self):
        self.assertTrue(E.manifest_errors({"format": 2, "piece": [image_piece()]}))
        self.assertTrue(E.manifest_errors({"piece": [image_piece()]}))
        self.assertTrue(E.manifest_errors({"format": 1, "piece": [image_piece()], "run": "sh"}))
        self.assertTrue(E.manifest_errors({"format": 1, "piece": []}))
        self.assertTrue(E.manifest_errors({"format": 1, "piece": [image_piece(path=f"d{i}/x") for i in range(17)]}))
        p = image_piece()
        p["exec"] = "x"
        self.assertTrue(E.manifest_errors(self.good(p)))
        self.assertTrue(E.manifest_errors(self.good({"path": "vendorfw/x", "class": "machine", "file": "x"})))
        self.assertTrue(E.manifest_errors(self.good({"path": "vendorfw/x", "class": "other"})))

    def test_sizes(self):
        p = image_piece()
        for bad in (0, -1, E.IMAGE_BYTES_MAX + 1, True, "5"):
            q = dict(p, size=bad)
            self.assertTrue(E.manifest_errors(self.good(q)), bad)
        big = [dict(image_piece(path=f"d{i}/x"), size=E.IMAGE_BYTES_MAX // 2 + 1) for i in range(2)]
        self.assertTrue(any("together" in e for e in E.manifest_errors(self.good(*big))))

    def test_hash(self):
        for bad in ("A" * 64, "a" * 63, "g" * 64, 5):
            self.assertTrue(E.manifest_errors(self.good(dict(image_piece(), sha256=bad))))

    def test_one_piece_per_folder(self):
        self.assertTrue(E.manifest_errors(self.good(image_piece("m1n1/a"), image_piece("m1n1/b"))))
        self.assertTrue(E.manifest_errors(self.good(image_piece("m1n1/a"), image_piece("M1N1/b"))))
        self.assertTrue(E.manifest_errors(self.good(image_piece("m1n1/a"), image_piece("m1n1/sub/b"))))
        self.assertEqual(E.manifest_errors(self.good(image_piece("m1n1/a"), image_piece("m1n2/b"))), [])


class Load(unittest.TestCase):
    def esp(self, d, manifest, files):
        os.makedirs(d, exist_ok=True)
        with open(os.path.join(d, "manifest.toml"), "w") as f:
            f.write(manifest)
        for n, data in files.items():
            os.makedirs(os.path.dirname(os.path.join(d, n)), exist_ok=True)
            with open(os.path.join(d, n), "wb") as f:
                f.write(data)

    def manifest(self, data=b"piece", path="m1n1/boot.bin", file="boot.bin"):
        return (f'format = 1\n[[piece]]\npath = "{path}"\nclass = "image"\nfile = "{file}"\n'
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
            self.assertEqual([(p["class"], d) for p, d in got], [("image", b"piece"), ("machine", None)])

    def test_wrong_content(self):
        for files in ({"boot.bin": b"piecf"}, {"boot.bin": b"piece!"}, {"boot.bin": b"piec"}, {}):
            with tempfile.TemporaryDirectory() as t:
                self.esp(t, self.manifest(), files)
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

    def test_unsure_is_refused(self):
        with self.assertRaises(E.Refused):
            E.choose_next(self.ENTRIES, "default bootc*\n", None, None)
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


class Put(unittest.TestCase):
    """The protocol's steps on an ordinary folder (no FAT, no power cut)."""

    def put(self, mnt, data, path="m1n1/boot.bin"):
        E.put(mnt, path, data, hashlib.sha256(data).hexdigest())

    def read(self, p):
        with open(p, "rb") as f:
            return f.read()

    def test_new_folder_and_replace(self):
        with tempfile.TemporaryDirectory() as t:
            self.put(t, b"A" * 1000)
            self.assertEqual(self.read(t + "/m1n1/boot.bin"), b"A" * 1000)
            self.assertEqual(os.listdir(t + "/m1n1"), ["boot.bin"])
            self.put(t, b"B" * 10)
            self.assertEqual(self.read(t + "/m1n1/boot.bin"), b"B" * 10)
            self.assertEqual(os.listdir(t + "/m1n1"), ["boot.bin"])

    def test_leftover_new_removed(self):
        with tempfile.TemporaryDirectory() as t:
            self.put(t, b"A")
            with open(t + "/m1n1/boot.bin.new", "wb") as f:
                f.write(b"torn")
            self.put(t, b"B")
            self.assertEqual(sorted(os.listdir(t + "/m1n1")), ["boot.bin"])

    def test_not_first_is_refused(self):
        with tempfile.TemporaryDirectory() as t:
            os.makedirs(t + "/m1n1")
            with open(t + "/m1n1/other", "wb") as f:
                f.write(b"x")
            with self.assertRaises(E.Refused):
                self.put(t, b"A")
            self.assertEqual(os.listdir(t + "/m1n1"), ["other"])

    def test_rule(self):
        self.assertTrue(E.first_entry_rule([], "boot.bin"))
        self.assertTrue(E.first_entry_rule(["boot.bin", "x"], "boot.bin"))
        self.assertFalse(E.first_entry_rule(["x", "boot.bin"], "boot.bin"))
        self.assertFalse(E.first_entry_rule(["x"], "boot.bin"))

    def test_link_on_the_partition_not_followed(self):
        with tempfile.TemporaryDirectory() as t:
            os.makedirs(t + "/real")
            os.symlink(t + "/real", t + "/m1n1")
            with self.assertRaises(OSError):
                self.put(t, b"A")
            self.assertEqual(os.listdir(t + "/real"), [])

    def test_staged_file(self):
        with tempfile.TemporaryDirectory() as t:
            E.STAGED = t + "/staged-deployment"
            self.assertIsNone(E.staged())
            with open(E.STAGED, "w") as f:
                f.write(f'{{"depl_id":"{V3}","finalization_locked":false}}')
            self.assertEqual(E.staged(), (V3, True))
            E.hold_back(V3)
            self.assertEqual(E.staged(), (V3, False))
            with open(E.STAGED, "w") as f:
                f.write('{"depl_id":"x","finalization_locked":false}')
            with self.assertRaises(E.Refused):
                E.staged()


if __name__ == "__main__":
    unittest.main(verbosity=1)
