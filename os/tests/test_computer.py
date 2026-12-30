#!/usr/bin/env python3
"""Unit tests of os/files/computer/rouge-computer (task T863, stage 1): what
the computer itself remembers. Each case is a made-up machine under a
temporary folder.

    python3 -I os/tests/test_computer.py
"""
import contextlib
import errno
import io
import json
import os
import shutil
import stat
import tempfile
import time
import types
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


class Cut(BaseException):
    """The power goes: nothing after this reaches the disk."""


class CutOs:
    """The module `os`, with a cut before the n-th step that changes the disk.
    Nothing changes it after the cut either, so no clean-up runs."""
    STEPS = ("mkdir", "rename", "unlink", "rmdir", "link", "symlink", "write", "fsync", "fchmod")

    def __init__(self, at):
        self.left, self.done = at, []

    def step(self, name):
        if self.left <= 0:
            raise Cut
        self.left -= 1
        self.done.append(name)

    def __getattr__(self, name):
        real = getattr(os, name)
        if name in self.STEPS:
            def call(*args, **kw):
                self.step(name)
                return real(*args, **kw)
            return call
        if name == "open":
            def call(path, flags, *args, **kw):
                if flags & (os.O_CREAT | os.O_TRUNC):
                    self.step("create")
                return real(path, flags, *args, **kw)
            return call
        return real


class Computer(unittest.TestCase):
    def close_folders(self):
        """The module opens its folder once a process and keeps it; a test
        makes many machines in one process, which would run out of files."""
        for folder in getattr(self, "folders", []):
            for fd in (getattr(folder, "fd", None), getattr(folder, "kept_fd", None)):
                if fd is not None:
                    os.close(fd)
        self.folders = []

    def setUp(self):
        self.close_folders()
        self.addCleanup(self.close_folders)
        self.root = tempfile.mkdtemp()
        self.addCleanup(shutil.rmtree, self.root)
        self.m = load()
        opened, real = self.folders, self.m.Folder.__init__

        def init(folder, path):
            opened.append(folder)
            real(folder, path)
        self.m.Folder.__init__ = init
        r = self.root
        self.folder = f"{r}/area/shared/computer"
        for d in ("area/shared", "run", "etc", "zoneinfo/Europe", "symbols"):
            os.makedirs(f"{r}/{d}")
        for z in ("UTC", "Europe/Paris"):
            with open(f"{r}/zoneinfo/{z}", "wb") as f:
                f.write(b"TZif2 and the rest")
        with open(f"{r}/symbols/fr", "w") as f:
            f.write('xkb_symbols "basic" { include "latin(type4)" };\nxkb_symbols  "oss" { name[Group1]="French"; };\n')
        with open(f"{r}/symbols/us", "w") as f:
            f.write('xkb_symbols "basic" { };\n')
        os.symlink("/usr/share/zoneinfo/UTC", f"{r}/etc/localtime")
        with open(f"{r}/hostname", "w") as f:
            f.write("rouge\n")
        m = self.m
        m.FOLDER, m.ANSWERED, m.STARTED = self.folder, f"{r}/run/answered.json", f"{r}/run/started"
        m.LANGUAGE = f"{r}/run/language.env"
        m.READER = f"{r}/run/screen-reader"
        m.LOCALTIME, m.HOSTNAME = f"{r}/etc/localtime", f"{r}/hostname"
        m.SYMBOLS = f"{r}/symbols"
        # The machine that runs this test has languages of its own.
        m.charset = {"fr_FR.UTF-8": "UTF-8", "hi_IN.UTF-8": "UTF-8", "fr_FR": "ISO-8859-1"}.get
        # The links name the real place; the files are looked for here.
        m.ZONES = f"{r}/zoneinfo"
        m.STILL_SECONDS = 0

    def restart(self):
        """The computer starts again: /run is new."""
        for path in (self.m.STARTED, self.m.ANSWERED, self.m.LANGUAGE, self.m.READER):
            with contextlib.suppress(FileNotFoundError):
                os.unlink(path)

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

    def run_it(self):
        out = io.StringIO()
        with contextlib.redirect_stdout(out):
            self.m.run()
        with open(self.m.ANSWERED) as f:
            said = json.load(f)
        # One value for each word, in every case here.
        self.assertEqual((list(said), list(said["kept"])), (["answered", "kept", "looked"], said["answered"]))
        self.kept, self.looked = said["kept"], said["looked"]
        return said["answered"], out.getvalue()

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

    def test_the_list_is_for_anyone_to_read(self):
        self.put_all()
        self.run_it()
        self.assertEqual(stat.S_IMODE(os.stat(self.m.ANSWERED).st_mode), 0o644)

    # --- what is kept, in the list ------------------------------------------

    ALL_KEPT = {"language": "fr_FR.UTF-8", "keyboard": {"layout": "fr", "variant": "oss"}, "timeZone": "Europe/Paris", "name": "marie-laptop"}

    def test_the_list_has_each_kept_value(self):
        self.run_it()
        self.assertEqual(self.kept, {})
        self.put_all()
        self.run_it()
        self.assertEqual(self.kept, self.ALL_KEPT)
        # LANG alone, whatever an administrator added.
        self.put("locale.conf", "LANG=fr_FR.UTF-8\nLC_TIME=hi_IN.UTF-8\n")
        self.run_it()
        self.assertEqual(self.kept, self.ALL_KEPT)

    def test_the_sign_in_screen_is_given_the_language_and_nothing_else(self):
        def given():
            self.run_it()
            try:
                with open(self.m.LANGUAGE) as f:
                    return f.read()
            except FileNotFoundError:
                return None
        self.assertIsNone(given())
        self.put("locale.conf", "LANG=fr_FR.UTF-8\nLC_TIME=hi_IN.UTF-8\nLANGUAGE=hi\nNOTE=x\n")
        self.assertEqual(given(), "LANG=fr_FR.UTF-8\n")
        self.assertEqual(stat.S_IMODE(os.stat(self.m.LANGUAGE).st_mode), 0o644)
        # One that is refused, and then a good one.
        self.arrives("locale.conf", "LANG=xx_XX.UTF-8\n")()
        self.assertEqual(given(), "LANG=fr_FR.UTF-8\n")
        self.arrives("locale.conf", "LANG=hi_IN.UTF-8\n")()
        self.assertEqual(given(), "LANG=hi_IN.UTF-8\n")
        os.unlink(f"{self.folder}/locale.conf")
        self.assertIsNone(given())

    def reader(self):
        """What the sign-in screen finds after a run."""
        self.run_it()
        try:
            with open(self.m.READER) as f:
                return f.read()
        except FileNotFoundError:
            return None

    def test_the_screen_readers_word_is_said_again_after_a_restart(self):
        self.assertIsNone(self.reader())
        self.put("screen-reader", "on\n")
        self.assertEqual(self.reader(), "on\n")
        self.assertEqual(stat.S_IMODE(os.stat(self.m.READER).st_mode), 0o644)
        self.restart()
        self.assertEqual(self.reader(), "on\n")
        os.unlink(f"{self.folder}/screen-reader")
        self.assertIsNone(self.reader())

    def test_a_damaged_word_of_the_screen_reader_is_off(self):
        path = f"{self.folder}/screen-reader"
        self.run_it()
        for what, make in (("empty", lambda: self.put("screen-reader", b"")), ("cut", lambda: self.put("screen-reader", "on")),
                           ("no", lambda: self.put("screen-reader", "off\n")), ("bytes", lambda: self.put("screen-reader", b"\xff\n")),
                           ("large", lambda: self.put("screen-reader", "on\n" * 4000)),
                           ("a link", lambda: os.symlink(f"{self.root}/hostname", path)), ("a folder", lambda: os.mkdir(path)),
                           ("a pipe", lambda: os.mkfifo(path))):
            with self.subTest(what):
                # Said before, so that it is seen to be taken back.
                with open(self.m.READER, "w") as f:
                    f.write("on\n")
                make()
                self.assertIsNone(self.reader())
                # The other answers are not touched.
                self.assertTrue(os.path.lexists(path))
                if os.path.isdir(path) and not os.path.islink(path):
                    os.rmdir(path)
                else:
                    os.unlink(path)

    def test_a_second_answer_to_each_question_is_in_the_list(self):
        self.put_all()
        self.run_it()
        words = ["language", "keyboard", "timeZone", "name"]
        for word, name, text, value in (
                ("language", "locale.conf", "LANG=hi_IN.UTF-8\n", "hi_IN.UTF-8"),
                # The variant is said to be none, not left out.
                ("keyboard", "vconsole.conf", "XKBLAYOUT=fr\n", {"layout": "fr", "variant": ""}),
                ("keyboard", "vconsole.conf", 'XKBLAYOUT=us,fr\nXKBVARIANT=",oss"\n', {"layout": "us,fr", "variant": ",oss"}),
                ("name", "hostname", "study\n", "study")):
            with self.subTest(value=value):
                self.arrives(name, text)()
                self.assertEqual(self.run_it()[0], words)
                self.assertEqual(self.kept[word], value)
        os.unlink(f"{self.folder}/localtime")
        self.link("localtime", "../usr/share/zoneinfo/UTC")
        self.assertEqual(self.run_it()[0], words)
        self.assertEqual(self.kept["timeZone"], "UTC")

    def test_a_second_answer_that_is_refused_leaves_the_first_in_the_list(self):
        self.put_all()
        self.run_it()
        for name, bad in (("locale.conf", "LANG=xx_XX.UTF-8\n"), ("vconsole.conf", "XKBLAYOUT=fr\nXKBVARIANT=none-such\n"),
                          ("hostname", b""), ("localtime", "no link")):
            with self.subTest(name):
                self.arrives(name, bad)()
                answered, out = self.run_it()
                self.assertIn(f"{name} is not used", out)
                self.assertEqual((len(answered), self.kept), (4, self.ALL_KEPT))

    @staticmethod
    def now():
        return time.clock_gettime_ns(time.CLOCK_MONOTONIC) // 1000

    def test_the_list_says_when_it_was_last_looked(self):
        self.put_all()
        for _ in range(2):  # The second time nothing has changed.
            before = self.now()
            self.run_it()
            self.assertIs(type(self.looked), int)
            self.assertTrue(before <= self.looked <= self.now())
        # Of several looks in one run the last one counts, from its beginning:
        # what it says is older than whatever comes while it reads.
        real, began = self.m.once, []

        def once(folder):
            began.append(self.now())
            got = real(folder)
            if len(began) < 3:
                self.arrives("hostname", f"name-{len(began)}\n")()
            return got
        self.m.once = once
        self.run_it()
        self.assertEqual(len(began), 3)
        self.assertTrue(began[1] < self.looked <= began[2])
        self.assertEqual(self.kept["name"], "name-2")

    def test_there_and_back_where_the_last_write_fails(self):
        """From A to B and back to A, which cannot be written: B is kept."""
        self.put_all()
        self.run_it()
        self.arrives("vconsole.conf", "XKBLAYOUT=us\n")()
        self.run_it()
        asked = self.now()
        # What is left of a write that failed: a file that came and went.
        self.put(".#vconsole.confAbC123", b"")
        os.unlink(f"{self.folder}/.#vconsole.confAbC123")
        self.run_it()
        self.assertEqual(self.kept["keyboard"], {"layout": "us", "variant": ""})
        self.assertGreater(self.looked, asked)

    def test_what_cannot_be_read_or_was_taken_back_has_no_value(self):
        self.put_all()
        self.run_it()
        without = {k: v for k, v in self.ALL_KEPT.items() if k != "keyboard"}
        self.failing("open", errno.EIO, lambda path, flags, *a, **kw: path == "vconsole.conf")
        self.run_it()
        self.assertEqual(self.kept, without)
        self.m.os = os
        os.unlink(f"{self.folder}/vconsole.conf")
        self.run_it()
        self.assertEqual(self.kept, without)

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
            ("locale.conf", "language", "LANG=fr_FR.UTF-8\nLC_TIME=xx_XX.UTF-8\n", "no language 'xx_XX.UTF-8'"),
            ("locale.conf", "language", "LANG=fr_FR.UTF-8\nLC_CTYPE=fr_FR\n", "does not use UTF-8"),
            ("locale.conf", "language", "NOTE=a\\\nLANG=fr_FR.UTF-8\n", "goes on in the next"),
            ("locale.conf", "language", "# a\\\nLANG=fr_FR.UTF-8\n", "goes on in the next"),
            ("locale.conf", "language", "NOTE=\"a\nLANG=fr_FR.UTF-8\n", "a quote or a backslash"),
            ("locale.conf", "language", "NOTE=a\rLANG=fr_FR.UTF-8\n", "control character"),
            ("vconsole.conf", "keyboard", "", "it is empty"),
            ("vconsole.conf", "keyboard", "KEYMAP=fr\n", "names no keyboard layout"),
            ("vconsole.conf", "keyboard", "XKBLAYOUT=zz\n", "no keyboard layout 'zz'"),
            ("vconsole.conf", "keyboard", "XKBLAYOUT=../hostname\n", "characters no layout has"),
            ("vconsole.conf", "keyboard", "XKBLAYOUT=fr\nXKBVARIANT=nope\n", "no variant 'nope'"),
            ("vconsole.conf", "keyboard", "XKBLAYOUT=fr\nXKBVARIANT=oss,oss\n", "more variants than layouts"),
            ("vconsole.conf", "keyboard", "XKBLAYOUT=fr\nXKBVARIANT=French\n", "no variant 'French'"),
            ("vconsole.conf", "keyboard", "XKBLAYOUT=fr\nXKBVARIANT=latin(type4)\n", "no variant 'latin(type4)'"),
            ("hostname", "name", "", "it is empty"),
            ("hostname", "name", "\n", "not a computer's name"),
            ("hostname", "name", "two\nlines\n", "not a computer's name"),
            ("hostname", "name", "-dash\n", "not a computer's name"),
            ("hostname", "name", "marie-????\n", "not a computer's name"),
            ("hostname", "name", "a" * 65, "not a computer's name"),
            ("hostname", "name", "a" * 64, "not a computer's name"),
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
        for path in (self.m.ANSWERED, self.m.LANGUAGE):
            with open(path, "w") as f:
                f.write("{}")
        with self.assertRaises(OSError):
            self.run_it()
        self.assertEqual(self.name(), "rouge")
        # Not known, and not "nothing answered".
        self.assertFalse(os.path.exists(self.m.ANSWERED) or os.path.exists(self.m.LANGUAGE))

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

    def swapping(self, *before):
        """Before the n-th exchange or move aside, the n-th of these is done:
        what one of the services writes at the worst moment."""
        todo, m = list(before), self.m
        real_x, real_os = m.exchange, m.os

        def exchange(*args):
            if todo:
                todo.pop(0)()
            real_x(*args)

        class Os:
            def __getattr__(_, name):
                if name == "rename":
                    def rename(a, b, **kw):
                        if todo and (b.startswith(".new-") or a.startswith(".new-") and not b.endswith(".refused")):
                            todo.pop(0)()
                        os.rename(a, b, **kw)
                    return rename
                return getattr(real_os, name)
        real_free = m.rename_to_free

        def rename_to_free(*args):
            if todo:
                todo.pop(0)()
            real_free(*args)
        m.exchange, m.rename_to_free, m.os = exchange, rename_to_free, Os()
        return todo

    def arrives(self, name, text):
        """As the services write: a new file, renamed over the old one."""
        def do():
            self.put("svc.tmp", text)
            os.rename(f"{self.folder}/svc.tmp", f"{self.folder}/{name}")
        return do

    def test_a_new_answer_at_the_worst_moment_stays(self):
        for kept in (True, False):
            for names in (["study"], ["study", "kitchen"], ["study", "kitchen", "attic"]):
                with self.subTest(kept=kept, names=names):
                    shutil.rmtree(self.folder, ignore_errors=True)
                    self.restart()
                    if kept:
                        self.put("hostname", "marie-laptop\n")
                        self.run_it()
                    self.put("hostname", b"")
                    todo = self.swapping(*[self.arrives("hostname", n + "\n") for n in names])
                    answered, out = self.run_it()
                    done = names[:len(names) - len(todo)]
                    self.assertTrue(done)
                    self.assertEqual((answered, self.read("hostname"), self.name()), (["name"], done[-1] + "\n", done[-1]), out)
                    for folder in (self.folder, f"{self.folder}/kept"):
                        self.assertNotIn(".new-hostname", os.listdir(folder))
                    self.assertNotIn("last good one", out)
                    self.setUp()

    def test_an_answer_taken_back_at_the_worst_moment_is_gone(self):
        for kept in (True, False):
            with self.subTest(kept=kept):
                if kept:
                    self.put("hostname", "marie-laptop\n")
                    self.run_it()
                self.put("hostname", b"")
                self.swapping(lambda: os.unlink(f"{self.folder}/hostname"))
                answered, _ = self.run_it()
                self.assertEqual(answered, [])
                self.assertEqual(sorted(os.listdir(self.folder)), ["kept"])
                self.assertEqual(os.listdir(f"{self.folder}/kept"), [])
                self.setUp()

    def test_a_cut_at_any_step_of_the_recovery_keeps_the_last_good_one(self):
        """Every step in turn, and at the next start the answer is there."""
        bad = {"empty": b"", "folder": None, "text": "-bad\n"}
        for name, word in (("hostname", "name"), ("localtime", "timeZone"), ("locale.conf", "language")):
            for kind, content in bad.items():
                at, steps = 0, None
                while steps is None:
                    self.setUp()
                    self.put_all()
                    self.run_it()
                    os.unlink(f"{self.folder}/{name}")
                    os.mkdir(f"{self.folder}/{name}") if content is None else self.put(name, content)
                    self.restart()
                    cut = CutOs(at)
                    real = self.m.exchange

                    def exchange(*args):
                        cut.step("exchange")
                        real(*args)
                    self.m.os, self.m.exchange = cut, exchange
                    self.m.shutil = types.SimpleNamespace(rmtree=lambda n, dir_fd: (cut.step("rmtree"), shutil.rmtree(n, dir_fd=dir_fd)))
                    try:
                        self.run_it()
                        steps = cut.done
                    except Cut:
                        pass
                    with self.subTest(name=name, kind=kind, at=at, after=cut.done[-3:]):
                        self.assertTrue(os.path.lexists(f"{self.folder}/{name}"))
                        self.assertTrue(os.path.lexists(f"{self.folder}/kept/{name}"))
                        self.m.os, self.m.exchange, self.m.shutil = os, real, shutil
                        self.restart()
                        self.assertEqual(self.run_it()[0], ["language", "keyboard", "timeZone", "name"])
                        if name == "localtime":
                            self.assertEqual(os.readlink(f"{self.folder}/{name}"), "/usr/share/zoneinfo/Europe/Paris")
                        else:
                            self.assertEqual(self.read(name), GOOD[name])
                        self.assertEqual([x for f in ("", "/kept") for x in os.listdir(self.folder + f) if x.startswith(".")], [])
                    at += 1
                self.assertIn("exchange", steps)
                self.assertGreater(len(steps), 5)

    # --- a fault with one answer --------------------------------------------

    def failing(self, call, code, when):
        """os.`call` fails with `code` where `when` says so of its arguments."""
        real = self.m.os

        class Os:
            def __getattr__(_, name):
                if name != call:
                    return getattr(real, name)

                def broken(*args, **kw):
                    if when(*args, **kw):
                        raise OSError(code, os.strerror(code))
                    return getattr(real, name)(*args, **kw)
                return broken
        self.m.os = Os()

    def test_a_full_disk_costs_the_copy_and_nothing_else(self):
        self.put_all()
        self.failing("open", errno.ENOSPC, lambda path, flags, *a, **kw: path == ".new-locale.conf")
        answered, out = self.run_it()
        self.assertEqual(answered, ["language", "keyboard", "timeZone", "name"])
        self.assertIn("no copy of locale.conf could be kept", out)
        self.assertEqual(self.name(), "marie-laptop")
        self.assertEqual(sorted(os.listdir(f"{self.folder}/kept")), ["hostname", "localtime", "vconsole.conf"])

    def test_a_full_disk_leaves_the_copy_when_it_cannot_come_back(self):
        self.put_all()
        self.run_it()
        self.put("hostname", b"")
        self.restart()
        self.failing("open", errno.ENOSPC, lambda path, flags, *a, **kw: path == ".new-hostname")
        answered, out = self.run_it()
        self.assertEqual(answered, ["language", "keyboard", "timeZone"])
        self.assertIn("hostname could not be read or put right", out)
        self.m.os = os
        self.restart()
        self.assertIn("name", self.run_it()[0])
        self.assertEqual(self.read("hostname"), "marie-laptop\n")

    def touched(self):
        """What the path unit sees of the folder: each change of these starts
        the program again (rouge-computer.path)."""
        names = [self.folder] + [f"{self.folder}/{n}" for n in sorted(os.listdir(self.folder))]
        return [(n, s.st_ino, s.st_ctime_ns) for n in names for s in [os.lstat(n)] if not n.endswith("/kept")] \
            + [os.stat(f"{self.folder}/kept").st_mode]

    def test_it_does_not_start_itself_again_for_ever(self):
        self.put_all()
        self.run_it()
        with self.subTest("nothing to put right"):
            before, looked = self.touched(), self.looked
            self.run_it()
            self.assertEqual(self.touched(), before)
            self.assertGreater(self.looked, looked)     # The list was written.
        with self.subTest("the list is not in what is watched"):
            m = load()
            with open(os.path.join(os.path.dirname(SCRIPT), "rouge-computer.path"), encoding="utf-8") as f:
                watched = [l.split("=", 1)[1].strip() for l in f if l.startswith("Path")]
            self.assertEqual(watched, [m.FOLDER])
            for path in (m.ANSWERED, m.LANGUAGE, m.STARTED):
                self.assertFalse(path.startswith(m.FOLDER + "/"))
        for name, call, when in (("hostname", "write", lambda fd, data: data == b"marie-laptop\n"),
                                 ("localtime", "symlink", lambda a, b, **kw: b == ".new-localtime")):
            with self.subTest("a full disk", name=name):
                os.unlink(f"{self.folder}/{name}")
                self.put(name, b"")
                before = self.touched()
                self.failing(call, errno.ENOSPC, when)
                self.assertEqual(len(self.run_it()[0]), 3)
                self.assertEqual(self.touched(), before)
                self.m.os = os
                self.assertEqual(len(self.run_it()[0]), 4)
        with self.subTest("a bad file moved aside"):
            self.put("hostname", "-bad\n")
            self.run_it()
            before = self.touched()
            self.run_it()
            self.assertEqual(self.touched(), before)

    def test_a_file_that_cannot_be_read_is_not_answered_and_the_others_are(self):
        self.put_all()
        n = os.stat(f"{self.folder}/locale.conf").st_ino
        self.failing("fsync", errno.EIO, lambda fd: os.fstat(fd).st_ino == n)
        answered, out = self.run_it()
        self.assertEqual(answered, ["keyboard", "timeZone", "name"])
        self.assertIn("<3>rouge-computer: locale.conf could not be read", out)
        self.assertEqual(self.read("locale.conf"), GOOD["locale.conf"])

    def test_a_copy_that_is_no_file_costs_nothing(self):
        for kind in ("folder", "link", "large", "not text"):
            with self.subTest(kind):
                self.setUp()
                self.put_all()
                self.run_it()
                p = f"{self.folder}/kept/hostname"
                os.unlink(p)
                if kind == "folder":
                    os.makedirs(f"{p}/x")
                elif kind == "link":
                    os.symlink(f"{self.folder}/hostname", p)
                else:
                    with open(p, "wb") as f:
                        f.write(b"marie-laptop\n" + b" " * 5000 if kind == "large" else b"marie\xff")
                # Not used in place of a bad one, and replaced by a good one.
                self.put("hostname", b"")
                self.assertEqual(self.run_it()[0], ["language", "keyboard", "timeZone"])
                self.put("hostname", "study\n")
                self.assertEqual(len(self.run_it()[0]), 4)
                with open(p) as f:
                    self.assertEqual(f.read(), "study\n")

    def test_a_folder_in_the_copys_place_goes_when_the_answer_is_good(self):
        self.put_all()
        self.run_it()
        os.unlink(f"{self.folder}/kept/hostname")
        os.makedirs(f"{self.folder}/kept/hostname/x")
        answered, out = self.run_it()
        self.assertEqual(len(answered), 4)
        self.assertNotIn("no copy", out)
        with open(f"{self.folder}/kept/hostname") as f:
            self.assertEqual(f.read(), "marie-laptop\n")

    def test_a_write_in_pieces_is_whole(self):
        class Os:
            def __getattr__(_, name):
                return (lambda fd, data: os.write(fd, data[:3])) if name == "write" else getattr(os, name)
        self.m.os = Os()
        self.put_all()
        self.assertEqual(len(self.run_it()[0]), 4)
        with open(f"{self.folder}/kept/vconsole.conf") as f:
            self.assertEqual(f.read(), GOOD["vconsole.conf"])

    def test_the_c_library_is_asked(self):
        m = load()
        self.assertEqual(m.charset("C.UTF-8"), "UTF-8")
        self.assertNotEqual(m.charset("C"), "UTF-8")
        self.assertIsNone(m.charset("xx_XX.UTF-8"))

    # --- changes and cuts ---------------------------------------------------

    def test_a_write_cut_by_the_power_is_cleaned_at_a_start_only(self):
        self.put_all()
        self.run_it()
        self.put(".#locale.confAbC123", "LANG=de")
        os.mkdir(f"{self.folder}/.new-hostname")
        self.run_it()
        self.assertIn(".#locale.confAbC123", os.listdir(self.folder))
        self.restart()
        answered, _ = self.run_it()
        self.assertEqual([x for x in os.listdir(self.folder) if x.startswith(".")], [])
        self.assertEqual(len(answered), 4)

    def test_a_write_under_way_is_waited_for(self):
        self.put("locale.conf", GOOD["locale.conf"])
        self.run_it()
        self.put(".#hostnameAbC123", GOOD["hostname"])
        real, looks = self.m.once, []

        def once(folder):
            looks.append(1)
            if len(looks) == 5:
                os.rename(f"{self.folder}/.#hostnameAbC123", f"{self.folder}/hostname")
            return real(folder)
        self.m.once = once
        self.assertEqual(self.run_it()[0], ["language", "name"])

    def test_a_write_that_never_ends_is_not_waited_for_forever(self):
        self.put("locale.conf", GOOD["locale.conf"])
        self.run_it()
        self.put(".#hostnameAbC123", GOOD["hostname"])
        self.assertEqual(self.run_it()[0], ["language"])

    def test_a_change_while_the_list_is_written_is_seen(self):
        self.put_all()
        self.run_it()
        real, todo = self.m.write_whole, [1]

        def write_whole(path, data):
            if todo:
                todo.pop()
                os.unlink(f"{self.folder}/hostname")
            real(path, data)
        self.m.write_whole = write_whole
        self.assertEqual(self.run_it()[0], ["language", "keyboard", "timeZone"])

    def test_a_list_that_cannot_be_written_leaves_no_old_one(self):
        self.put_all()
        self.run_it()
        self.failing("rename", errno.ENOSPC, lambda a, b, **kw: b == self.m.ANSWERED)
        with self.assertRaises(OSError):
            self.run_it()
        self.assertFalse(os.path.exists(self.m.ANSWERED) or os.path.exists(self.m.LANGUAGE))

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
        answered, _ = self.run_it()
        self.assertEqual(answered, ["language", "name"])
        self.assertEqual(self.name(), "marie-laptop")

    def test_a_folder_that_never_stops_changing_ends_and_says_nothing(self):
        self.put_all()
        self.run_it()
        real, n = self.m.once, [0]

        def once(folder):
            n[0] += 1
            self.put("hostname", f"name-{n[0]}\n")
            return real(folder)
        self.m.once = once
        with self.assertRaises(self.m.Changing):
            self.run_it()
        self.assertEqual(n[0], self.m.MAX_LOOKS)
        self.assertFalse(os.path.exists(self.m.ANSWERED) or os.path.exists(self.m.LANGUAGE))
        # And by the clock, on a slow machine.
        n[0], self.m.MAX_SECONDS = 0, -1
        with self.assertRaises(self.m.Changing):
            self.run_it()
        self.assertEqual(n[0], 1)


if __name__ == "__main__":
    unittest.main()
