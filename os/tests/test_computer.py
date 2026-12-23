#!/usr/bin/env python3
"""Unit tests of os/files/computer/rouge-computer (task T863, stage 1): what
the computer itself remembers. Each case is a made-up machine under a
temporary folder.

    python3 -I os/tests/test_computer.py
"""
import contextlib
import types
import io
import json
import os
import shutil
import stat
import tempfile
import unittest

SCRIPT = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "files", "computer", "rouge-computer")


def load():
    # From its source, never from a compiled copy: one was out of date once.
    m = types.ModuleType("rouge_computer")
    with open(SCRIPT, encoding="utf-8") as f:
        exec(compile(f.read(), SCRIPT, "exec"), m.__dict__)
    return m


GOOD = {
    "locale.conf": "LANG=fr_FR.UTF-8\n",
    # As systemd-localed 261 writes it.
    "vconsole.conf": "# Written by systemd-localed(8) or systemd-firstboot(1), read by systemd-localed\n"
                     "# and systemd-vconsole-setup(8). Use localectl(1) to update this file.\n"
                     "KEYMAP=fr\nXKBLAYOUT=fr\nXKBVARIANT=oss\n",
    "hostname": "marie-laptop\n",
}


class Computer(unittest.TestCase):
    def setUp(self):
        self.root = tempfile.mkdtemp()
        self.addCleanup(shutil.rmtree, self.root)
        self.m = load()
        r = self.root
        self.folder = f"{r}/area/shared/computer"
        for d in ("area/shared", "run", "etc", "zoneinfo/Europe", "symbols"):
            os.makedirs(f"{r}/{d}")
        for z in ("UTC", "Europe/Paris"):
            with open(f"{r}/zoneinfo/{z}", "wb") as f:
                f.write(b"TZif2 and the rest")
        with open(f"{r}/symbols/fr", "w") as f:
            f.write('xkb_symbols "basic" { };\nxkb_symbols "oss" { };\n')
        with open(f"{r}/symbols/us", "w") as f:
            f.write('xkb_symbols "basic" { };\n')
        os.symlink("/usr/share/zoneinfo/UTC", f"{r}/etc/localtime")
        with open(f"{r}/hostname", "w") as f:
            f.write("rouge\n")
        m = self.m
        m.FOLDER, m.ANSWERED = self.folder, f"{r}/run/answered.json"
        m.LOCALTIME, m.HOSTNAME = f"{r}/etc/localtime", f"{r}/hostname"
        m.SYMBOLS = f"{r}/symbols"
        # The machine that runs this test has languages of its own.
        m.charset = {"fr_FR.UTF-8": "UTF-8", "hi_IN.UTF-8": "UTF-8", "fr_FR": "ISO-8859-1"}.get
        # The links name the real place; the files are looked for here.
        m.ZONES = f"{r}/zoneinfo"
        m.STILL_SECONDS = 0

    def put(self, name, content):
        os.makedirs(self.folder, exist_ok=True)
        with open(f"{self.folder}/{name}", "wb") as f:
            f.write(content if isinstance(content, bytes) else content.encode())

    def link(self, name, target):
        os.makedirs(self.folder, exist_ok=True)
        os.symlink(target, f"{self.folder}/{name}")

    def put_all(self):
        for name, text in GOOD.items():
            self.put(name, text)
        self.link("localtime", "/usr/share/zoneinfo/Europe/Paris")

    def run_it(self, changed=False):
        out = io.StringIO()
        with contextlib.redirect_stdout(out):
            self.m.run(changed)
        with open(self.m.ANSWERED) as f:
            return json.load(f)["answered"], out.getvalue()

    def name(self):
        with open(self.m.HOSTNAME) as f:
            return f.read().strip()

    def zone(self):
        return os.readlink(self.m.LOCALTIME)

    # --- nothing, and everything --------------------------------------------

    def test_a_new_computer_has_answered_nothing(self):
        answered, _ = self.run_it()
        self.assertEqual(answered, [])
        self.assertEqual(stat.S_IMODE(os.stat(self.folder).st_mode), 0o700)
        self.assertEqual((self.name(), self.zone()), ("rouge", "/usr/share/zoneinfo/UTC"))

    def test_the_four_answers_hold(self):
        self.put_all()
        answered, _ = self.run_it()
        self.assertEqual(answered, ["language", "keyboard", "timeZone", "name"])
        self.assertEqual(self.name(), "marie-laptop")
        self.assertEqual(self.zone(), f"{self.root}/zoneinfo/Europe/Paris")
        self.assertEqual(sorted(os.listdir(self.folder)), ["hostname", "kept", "locale.conf", "localtime", "vconsole.conf"])

    def test_the_list_is_for_anyone_to_read_and_holds_no_value(self):
        self.put_all()
        self.run_it()
        self.assertEqual(stat.S_IMODE(os.stat(self.m.ANSWERED).st_mode), 0o644)
        with open(self.m.ANSWERED) as f:
            text = f.read()
        for value in ("fr", "Paris", "marie"):
            self.assertNotIn(value, text)

    def test_only_what_is_missing_is_missing(self):
        for name, text in GOOD.items():
            with self.subTest(name):
                shutil.rmtree(self.folder, ignore_errors=True)
                self.put(name, text)
                answered, _ = self.run_it()
                self.assertEqual(len(answered), 1)

    def test_a_folder_open_to_others_is_closed(self):
        self.put_all()
        os.chmod(self.folder, 0o777)
        self.run_it()
        self.assertEqual(stat.S_IMODE(os.stat(self.folder).st_mode), 0o700)

    # --- a bad file changes nothing and is named ----------------------------

    def refused(self, name, word, why):
        """The one bad file is moved aside and named; the others hold."""
        answered, out = self.run_it()
        self.assertNotIn(word, answered)
        self.assertEqual(len(answered), 3, out)
        self.assertIn(f"<4>rouge-computer: {name} is not used", out)
        self.assertIn(why, out)
        self.assertFalse(os.path.lexists(f"{self.folder}/{name}"))
        self.assertTrue(os.path.lexists(f"{self.folder}/{name}.refused"))

    def test_bad_files(self):
        big = "LANG=fr_FR.UTF-8\n" + "#" * 5000
        cases = [
            ("locale.conf", "language", "", "it is empty"),
            ("locale.conf", "language", big, "too large"),
            ("locale.conf", "language", b"\xff\xfe\x00", "it is not text"),
            ("locale.conf", "language", "LANG=fr_FR.UTF-8\0\n", "it is not text"),
            ("locale.conf", "language", "hello there\n", "no assignment"),
            ("locale.conf", "language", "LC_TIME=fr_FR.UTF-8\n", "names no language"),
            ("locale.conf", "language", "LANG=xx_XX.UTF-8\n", "no language 'xx_XX.UTF-8'"),
            ("locale.conf", "language", "LANG=../../etc\n", "not the name of a language"),
            ("locale.conf", "language", "LANG=fr_FR\n", "does not use UTF-8"),
            ("vconsole.conf", "keyboard", "", "it is empty"),
            ("vconsole.conf", "keyboard", "KEYMAP=fr\n", "names no keyboard layout"),
            ("vconsole.conf", "keyboard", "XKBLAYOUT=zz\n", "no keyboard layout 'zz'"),
            ("vconsole.conf", "keyboard", "XKBLAYOUT=../hostname\n", "characters no layout has"),
            ("vconsole.conf", "keyboard", "XKBLAYOUT=fr\nXKBVARIANT=nope\n", "no variant 'nope'"),
            ("vconsole.conf", "keyboard", "XKBLAYOUT=fr\nXKBVARIANT=oss,oss\n", "more variants than layouts"),
            ("hostname", "name", "", "it is empty"),
            ("hostname", "name", "\n", "not a computer's name"),
            ("hostname", "name", "two\nlines\n", "not a computer's name"),
            ("hostname", "name", "-dash\n", "not a computer's name"),
            ("hostname", "name", "marie-????\n", "not a computer's name"),
            ("hostname", "name", "a" * 65, "not a computer's name"),
        ]
        for name, word, content, why in cases:
            with self.subTest(name=name, why=why, content=content[:20]):
                shutil.rmtree(self.folder, ignore_errors=True)
                self.put_all()
                self.put(name, content)
                self.refused(name, word, why)
        # The bad names never reached the running system.
        self.assertIn(self.name(), ("rouge", "marie-laptop"))

    def test_bad_zones(self):
        for target, why in (
                ("/etc/shadow", "does not point at a time zone"),
                ("/usr/share/zoneinfo/../../../etc/shadow", "does not point at a time zone"),
                ("/usr/share/zoneinfo/Europe/Nowhere", "no time zone 'Europe/Nowhere'"),
                ("/usr/share/zoneinfo/Europe", "no time zone 'Europe'")):
            with self.subTest(target):
                shutil.rmtree(self.folder, ignore_errors=True)
                self.put_all()
                os.unlink(f"{self.folder}/localtime")
                self.link("localtime", target)
                before = self.zone()
                self.refused("localtime", "timeZone", why)
                self.assertEqual(self.zone(), before)

    def test_a_zone_that_is_a_file(self):
        self.put_all()
        os.unlink(f"{self.folder}/localtime")
        self.put("localtime", b"TZif2")
        self.refused("localtime", "timeZone", "not a link to a time zone")

    def test_links_folders_and_pipes_where_a_file_is_meant(self):
        secret = f"{self.root}/secret"
        with open(secret, "w") as f:
            f.write("LANG=fr_FR.UTF-8\n")
        for kind in ("link", "folder", "pipe"):
            with self.subTest(kind):
                shutil.rmtree(self.folder, ignore_errors=True)
                self.put_all()
                p = f"{self.folder}/locale.conf"
                os.unlink(p)
                {"link": lambda: os.symlink(secret, p), "folder": lambda: os.mkdir(p),
                 "pipe": lambda: os.mkfifo(p)}[kind]()
                self.refused("locale.conf", "language", "not a plain file")
        with open(secret) as f:
            self.assertEqual(f.read(), "LANG=fr_FR.UTF-8\n")

    def test_the_folder_itself_a_link_is_not_followed(self):
        elsewhere = f"{self.root}/elsewhere"
        os.mkdir(elsewhere)
        with open(f"{elsewhere}/hostname", "w") as f:
            f.write("planted\n")
        os.symlink(elsewhere, self.folder)
        with open(self.m.ANSWERED, "w") as f:
            f.write("{}")
        with self.assertRaises(OSError):
            self.run_it()
        self.assertEqual(self.name(), "rouge")
        # Not known, and not "nothing answered".
        self.assertFalse(os.path.exists(self.m.ANSWERED))

    def test_a_second_bad_file_takes_the_place_of_the_first(self):
        self.put_all()
        os.mkdir(f"{self.folder}/hostname.refused")
        self.put("hostname", "-bad\n")
        self.refused("hostname", "name", "not a computer's name")
        self.put("hostname", "-worse\n")
        self.refused("hostname", "name", "not a computer's name")
        with open(f"{self.folder}/hostname.refused") as f:
            self.assertEqual(f.read(), "-worse\n")

    # --- the last good copy ---

    def read(self, name):
        with open(f"{self.folder}/{name}") as f:
            return f.read()

    def test_a_name_emptied_by_a_power_cut_comes_back(self):
        self.put("hostname", "marie-laptop\n")
        self.assertEqual(self.run_it()[0], ["name"])
        self.put("hostname", b"")
        got, out = self.run_it()
        self.assertEqual(got, ["name"])
        self.assertEqual(self.read("hostname"), "marie-laptop\n")
        self.assertIn("the last good one is used again", out)

    def test_every_answer_comes_back(self):
        for name, content in GOOD.items():
            self.put(name, content)
        self.link("localtime", "/usr/share/zoneinfo/Europe/Paris")
        self.run_it()
        for name in GOOD:
            self.put(name, b"\0\0")
        os.unlink(f"{self.folder}/localtime")
        self.link("localtime", "/etc/passwd")
        self.assertEqual(self.run_it()[0], ["language", "keyboard", "timeZone", "name"])
        for name, content in GOOD.items():
            self.assertEqual(self.read(name), content)
        self.assertEqual(os.readlink(f"{self.folder}/localtime"), "/usr/share/zoneinfo/Europe/Paris")

    def test_an_answer_taken_back_does_not_return(self):
        self.put("hostname", "marie-laptop\n")
        self.run_it()
        os.unlink(f"{self.folder}/hostname")
        self.assertEqual(self.run_it()[0], [])
        self.put("hostname", b"")
        self.assertEqual(self.run_it()[0], [])

    def test_a_kept_copy_this_image_cannot_use_is_not_used(self):
        self.put("locale.conf", GOOD["locale.conf"])
        self.run_it()
        self.m.charset = lambda name: None
        self.assertEqual(self.run_it()[0], [])

    def test_the_last_good_one_never_goes_over_a_new_answer(self):
        self.put("hostname", "marie-laptop\n")
        self.run_it()
        self.put("hostname", b"")
        aside = self.m.Folder.set_aside

        def then_a_new_one(folder, name, s):
            aside(folder, name, s)
            self.m.Folder.set_aside = aside
            self.put("hostname", "study\n")
        self.m.Folder.set_aside = then_a_new_one
        self.assertEqual(self.run_it()[0], ["name"])
        self.assertEqual(self.read("hostname"), "study\n")

    def test_the_c_library_is_asked(self):
        m = load()
        self.assertEqual(m.charset("C.UTF-8"), "UTF-8")
        self.assertNotEqual(m.charset("C"), "UTF-8")
        self.assertIsNone(m.charset("xx_XX.UTF-8"))

    # --- changes and cuts ---------------------------------------------------

    def test_a_write_cut_by_the_power_is_cleaned_at_a_start_only(self):
        self.put_all()
        self.put(".#locale.confAbC123", "LANG=de")
        self.run_it(changed=True)
        self.assertIn(".#locale.confAbC123", os.listdir(self.folder))
        answered, _ = self.run_it()
        self.assertNotIn(".#locale.confAbC123", os.listdir(self.folder))
        self.assertEqual(len(answered), 4)

    def test_a_change_during_the_look_is_seen(self):
        self.put("locale.conf", GOOD["locale.conf"])
        real, calls = self.m.once, []

        def once(folder):
            got = real(folder)
            if not calls:
                self.put("hostname", GOOD["hostname"])
            calls.append(1)
            return got
        self.m.once = once
        answered, _ = self.run_it(changed=True)
        self.assertEqual(answered, ["language", "name"])
        self.assertEqual(self.name(), "marie-laptop")

    def test_a_folder_that_never_stops_changing_ends(self):
        real, n = self.m.once, [0]

        def once(folder):
            n[0] += 1
            self.put("hostname", f"name-{n[0]}\n" + "x" * 0)
            return real(folder)
        self.m.once = once
        _, out = self.run_it(changed=True)
        self.assertEqual(n[0], self.m.MAX_LOOKS)
        self.assertIn("keeps changing", out)

    def test_a_good_file_that_took_the_bad_ones_place_stays(self):
        self.put("hostname", "-bad\n")
        folder = self.m.Folder(self.folder)
        s = folder.stat("hostname")
        os.unlink(f"{self.folder}/hostname")
        self.put("hostname.tmp", "good\n")
        os.rename(f"{self.folder}/hostname.tmp", f"{self.folder}/hostname")
        folder.set_aside("hostname", s)
        self.assertEqual(sorted(os.listdir(self.folder)), ["hostname", "kept"])


if __name__ == "__main__":
    unittest.main()
