#!/usr/bin/env python3
"""Tests of the accounts harness's own rules (spec 26 section 12): how a
reply is read, when a password counts as refused, when an interruption
counts. Run with `python3 -m unittest test_harness` in os/tests; nothing
here starts a machine.

Written after the second crash-consistency review (finding 9), which
reproduced each case below against the harness by mocking the client."""

import ast
import contextlib
import glob
import importlib.machinery
import importlib.util
import json
import io
import os
import pty
import pwd
import re
import shutil
import signal
import struct
import subprocess
import sys
import tempfile
import threading
import time
import unittest
import unittest.mock

sys.dont_write_bytecode = True

HERE = os.path.dirname(os.path.abspath(__file__))


def load(name, file):
    spec = importlib.util.spec_from_file_location(name, os.path.join(HERE, file))
    m = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(m)
    return m


guest = load("accounts_guest", "accounts-guest.py")
host = load("accounts_host", "accounts.py")
sys.path.insert(0, HERE)  # integrity.py imports integrity_groups from its own folder
integ = load("integrity_host", "integrity.py")
vmtest = load("vmtest_host", "../tools/vmtest.py")
upd = load("updates_host", "updates.py")


class TaskManagersTwoRows(unittest.TestCase):
    """G7's comparison of Task Manager's two rows with the two units (T853)."""

    UNITS = [(20.0, 80e6), (20.0, 148e6)]
    SMALL = ("t/a", "org.a · 10:15 AM 20.0% 80 MB")
    LARGE = ("t/b", "org.a · 10:15 AM 19.5% 147.6 MB")

    def judged(self, rows, units=UNITS):
        return load("integrity_play", "integrity_play.py").g7_two_launches(rows, units)

    def test_right_in_both_orders(self):
        self.assertTrue(self.judged([self.SMALL, self.LARGE]))
        self.assertTrue(self.judged([self.LARGE, self.SMALL]))
        self.assertTrue(self.judged([self.SMALL, self.LARGE], self.UNITS[::-1]))

    def test_red(self):
        self.assertFalse(self.judged([self.SMALL, ("t/b", self.SMALL[1])]), "two equal rows")
        self.assertFalse(self.judged([self.SMALL, self.SMALL]), "a row twice")
        self.assertFalse(self.judged([self.SMALL, self.LARGE], self.UNITS[:1]), "a unit is missing")
        self.assertFalse(self.judged([self.SMALL]), "a row is missing")
        self.assertFalse(self.judged([self.SMALL, ("t/b", "org.a · — 20.0% 148 MB")]), "no start time")


class NamesOfTheHarness(unittest.TestCase):
    """A test that names a variable like a function it calls (`record`) loses
    its verdict at its end, after twenty minutes of a machine."""

    def test_no_test_hides_a_function_that_it_calls(self):
        for file in sorted(glob.glob(os.path.join(HERE, "integrity*.py")) + glob.glob(os.path.join(HERE, "accounts*.py"))):
            with open(file) as f:
                tree = ast.parse(f.read())
            for fn in tree.body:
                if not isinstance(fn, ast.FunctionDef):
                    continue
                names = [n for n in ast.walk(fn) if isinstance(n, ast.Name)]
                made = {n.id for n in names if isinstance(n.ctx, ast.Store)}
                text = {n.targets[0].id for n in ast.walk(fn) if isinstance(n, ast.Assign) and isinstance(n.targets[0], ast.Name)
                        and isinstance(n.value, (ast.Constant, ast.JoinedStr, ast.List, ast.Dict, ast.Tuple))}
                called = {n.func.id for n in ast.walk(fn) if isinstance(n, ast.Call) and isinstance(n.func, ast.Name)}
                self.assertEqual(sorted(made & text & called), [], f"{os.path.basename(file)}: {fn.name}")


class Replies(unittest.TestCase):
    def test_a_refused_password(self):
        r = guest.parse_reply('{"ok": false, "error": "BadPassword: no key slot of u1 accepts it"}', 1)
        self.assertTrue(guest.wrong_password(r))

    def test_a_truncated_reply_is_not_a_refusal(self):
        # The case the review reproduced: the text contains BadPassword but
        # is not a whole answer.
        r = guest.parse_reply('{"ok": false, "error": "BadPassword: no key sl', 1)
        self.assertFalse(r.get("parsed"))
        self.assertIn("BadPassword", r["error"])
        self.assertFalse(guest.wrong_password(r))

    def test_an_io_error_is_not_a_refusal(self):
        r = guest.parse_reply('{"ok": false, "error": "open /dev/loop3: Input/output error (os error 5)"}', 1)
        self.assertFalse(guest.wrong_password(r))

    def test_bad_password_inside_another_error_is_not_a_refusal(self):
        r = guest.parse_reply('{"ok": false, "error": "NoDiskSpace: after BadPassword: retry"}', 1)
        self.assertFalse(guest.wrong_password(r))

    def test_not_an_answer(self):
        for out in ['["BadPassword: x"]', '{"error": "BadPassword: x"}', '{"ok": "no", "error": "BadPassword: x"}',
                    '{"ok": false}', "", "BadPassword: x"]:
            r = guest.parse_reply(out, 1)
            self.assertFalse(guest.wrong_password(r), out)

    def test_success(self):
        r = guest.parse_reply('{"ok": true, "seconds": 1.2}', 0)
        self.assertTrue(r.get("parsed"))
        self.assertFalse(guest.wrong_password(r))


class ShellVM(vmtest.VM):
    """vmtest.VM's console, with an interactive bash on a terminal here in
    place of a machine's."""

    def __init__(self):
        super().__init__(None, None, vars_file=None, code=None)
        env = {"PATH": os.environ["PATH"], "TERM": "dumb", "PS1": "$ ", "LC_ALL": "C"}
        pid, self.fd = pty.fork()
        if pid == 0:
            os.execvpe("bash", ["bash", "--norc", "--noprofile", "--noediting", "-i"], env)
        self.pid = pid
        threading.Thread(target=self.reader, daemon=True).start()
        self.send("stty -echo; echo READY$((40+2))\n")
        self.wait("READY42", 20)

    def reader(self):
        with contextlib.suppress(OSError):
            while data := os.read(self.fd, 4096):
                with self.lock:
                    self.buf += data

    def send(self, s):
        os.write(self.fd, s.encode())

    def alive(self):
        return True

    def stop(self):
        with contextlib.suppress(OSError):
            os.kill(self.pid, signal.SIGKILL)
        os.waitpid(self.pid, 0)
        os.close(self.fd)


class FailedUnits(unittest.TestCase):
    """At a login the journal of each failed unit goes into the test's log
    (T3000), and nothing is judged; the console here is a shell of this
    computer, with stand-ins for systemctl and journalctl."""

    def said(self, failed, journal="the reason", limit=12000):
        v = ShellVM()
        self.addCleanup(v.stop)
        v.run(f"systemctl() {{ printf '%s' '{failed}'; }}; "
              f"journalctl() {{ case \"$*\" in *rouge-mount-retry*|*_PID=1*) ;; *) echo '{journal}' ;; esac; }}")
        out = io.StringIO()
        with contextlib.redirect_stdout(out):
            v.failed_units(limit)
        return out.getvalue()

    def test_the_journal_of_a_failed_unit_is_printed(self):
        out = self.said("a.mount loaded failed failed A\n")
        self.assertIn("failed: a.mount", out)
        self.assertIn("--- a.mount\nthe reason", out)

    def test_nothing_failed_nothing_said(self):
        self.assertEqual(self.said(""), "")

    def test_bounded(self):
        out = self.said("a.mount loaded failed failed A\n", journal="x" * 500, limit=100)
        self.assertLess(len(out), 300)

    def test_a_guest_that_does_not_answer_fails_nothing(self):
        v = vmtest.VM(None, None, vars_file=None, code=None)
        v.run = unittest.mock.Mock(side_effect=vmtest.Timeout("no"))
        out = io.StringIO()
        with contextlib.redirect_stdout(out):
            v.failed_units()
        self.assertIn("not read", out.getvalue())


class FullJobs(unittest.TestCase):
    """The full test's jobs are smaller than its parts (task T2270): together
    they still run every count, and the verdict wants each job's line."""

    def test_the_jobs_together_run_the_full_counts(self):
        # Spec 04 section 14.1 and spec 26 section 12.
        self.assertEqual(host.FULL, {"A": 1000, "B": 100, "C": 1, "C_meta": 25, "D": 200, "E": 100, "F": 100,
                                     "F_power": 10, "P_power": 300, "P_kill": 350})
        for name, shares in host.FULL_SHARES.items():
            self.assertEqual(sum(shares), host.FULL[host.SHARED_COUNT[name]], name)
        # F empties the records at every second restart, and half its power
        # cuts follow such a restart: in each job too.
        self.assertFalse([n for n in host.FULL_SHARES["F"] + host.FULL_SHARES["F_power"] if n % 2])
        self.assertEqual(host.table_faults(), [])

    def test_the_verdict_wants_a_line_of_every_job(self):
        stress = {name for kind, name in host.wanted("full") if kind == "stress"}
        jobs = {f"{name}-{j + 1}" for name, shares in host.FULL_SHARES.items() if name != "F_power"
                for j in range(len(shares))}
        self.assertEqual(stress, jobs | {"B-restart", "C", "D", "E"})
        ids = {name for kind, name in host.wanted("full") if kind == "id"}
        self.assertEqual(ids, {i for p in host.TABLE for i in p.ids})


@contextlib.contextmanager
def everywhere(**names):
    """Replaces names in every file of the tests that has them: what a part
    reads may be in another file than the table's."""
    here = os.path.dirname(os.path.abspath(__file__))
    # load() does not put the table's own file in sys.modules.
    modules = [host] + [m for m in list(sys.modules.values())
                        if os.path.dirname(getattr(m, "__file__", None) or "") == here and m.__name__ != __name__]
    # COUNTS has no value until main() gives it one.
    patches = [unittest.mock.patch.object(m, n, v, create=n == "COUNTS") for m in modules
               for n, v in names.items() if hasattr(m, n) or (n == "COUNTS" and hasattr(m, "A"))]
    for p in patches:
        p.start()
    try:
        yield
    finally:
        for p in reversed(patches):
            p.stop()


class Rows(unittest.TestCase):
    """Every row of the table gets as far as its first machine, with the
    counts of the run it belongs to (T2270: two rows passed a part a name
    where it takes a job's number, and only a run would have said so)."""

    class Started(BaseException):
        """Raised in place of a machine. No part's own handler takes it."""

    def test_every_row_reaches_its_first_machine(self):
        def stop(*args, **kwargs):
            raise self.Started

        args = unittest.mock.Mock(out=tempfile.mkdtemp(), seed="1", arch="x86_64")
        self.addCleanup(shutil.rmtree, args.out, ignore_errors=True)
        for part in host.TABLE:
            for short, job in ((True, part.short), (False, part.full)):
                if not job:
                    continue
                args.short = short
                counts = host.SHORT if short else host.FULL
                with self.subTest(part=part.name, short=short), \
                        everywhere(A=args, COUNTS=counts, new_box=stop, Box=stop), \
                        self.assertRaises(self.Started):
                    part.run()


class VariableStore(unittest.TestCase):
    """The firmware's variable store is tidied before a machine's 31st start
    (T2270)."""

    @staticmethod
    def entry(state, data):
        name = "X\0".encode("utf-16-le")
        head = bytearray(60)
        head[:3] = b"\xaa\x55" + bytes([state])
        head[36:44] = len(name).to_bytes(4, "little") + len(data).to_bytes(4, "little")
        return bytes(head) + name + data

    def test_the_live_entries_stay_byte_for_byte(self):
        head = bytearray(0x48)
        head[0x28:0x2C], head[0x30:0x32] = b"_FVH", b"\x48\x00"
        head += bytes.fromhex("782cf3aa7b949a43a1802e144ec37792") + (4096).to_bytes(4, "little") + bytes(8)
        live, moved = self.entry(0x3F, b"abc"), self.entry(0x3E, b"de")
        body = b""
        for e in (self.entry(0x3C, b"old"), live, self.entry(0x3D, b"gone"), moved):
            body += e + b"\xff" * (-len(e) % 4)
        with tempfile.NamedTemporaryFile(delete=False) as f:
            f.write(bytes(head) + body + b"\xff" * (4096 - 28 - len(body)) + b"behind the store")
        self.addCleanup(os.unlink, f.name)
        host.vmtest.tidy_vars(f.name)
        with open(f.name, "rb") as g:
            after = g.read()
        kept = live + b"\xff" * (-len(live) % 4) + moved
        self.assertEqual(after, bytes(head) + kept + b"\xff" * (4096 - 28 - len(kept)) + b"behind the store")

    def test_a_machine_is_tidied_before_every_thirtieth_start_more(self):
        tidied = []
        box = host.Box.__new__(host.Box)
        box.starts, box.boots, box.boot_seconds, box.vars = 0, 0, [], "vars"
        box.vm, box.times = unittest.mock.MagicMock(), unittest.mock.Mock()
        box.vm.return_value.login.return_value = 1.0
        with unittest.mock.patch.object(sys.modules["vmtest"], "tidy_vars", lambda p: tidied.append(box.starts)), \
                everywhere(A=unittest.mock.Mock()):
            for _ in range(91):
                box.boot(prepare=False)
        self.assertEqual(tidied, [30, 60, 90])


class Pushes(unittest.TestCase):
    """A file sent over the console arrives gzipped and is checked (T2270),
    by both ways of pushing; the console here is a shell of this computer."""

    def setUp(self):
        self.shell = ShellVM()
        self.addCleanup(self.shell.stop)
        self.dir = tempfile.TemporaryDirectory()
        self.addCleanup(self.dir.cleanup)
        self.box = host.Box.__new__(host.Box)
        self.box.v = self.shell
        # A terminal here may take lines of 1,024 bytes at most (macOS); the
        # guest's serial console takes a push's commands whole.
        self.shell.send("stty -icanon\n")
        # Every byte, and more than one command's worth after gzip.
        self.raw = bytes(range(256)) * 4 + os.urandom(12000)
        self.src = os.path.join(self.dir.name, "src")
        with open(self.src, "wb") as f:
            f.write(self.raw)

    def arrived(self, dst):
        with open(dst, "rb") as f:
            self.assertEqual(f.read(), self.raw)
        self.assertFalse(os.path.exists(dst + ".b64"))

    def test_both_ways_bring_the_file(self):
        a, b = os.path.join(self.dir.name, "a"), os.path.join(self.dir.name, "b")
        self.box.push(self.src, a)
        self.arrived(a)
        integ.push_file(self.shell, self.src, b)
        self.arrived(b)

    def test_another_file_than_the_named_one_is_refused(self):
        dst = os.path.join(self.dir.name, "c")
        text, unpack = vmtest.packed(self.raw, dst)
        for sent, said in ((vmtest.packed(self.raw + b"x", dst)[0], "is not what the host sent"),
                           (text[:-400], "cannot be unpacked")):
            with open(dst + ".b64", "w") as f:
                f.write(sent)
            rc, out = self.shell.run(unpack, timeout=30)
            self.assertNotEqual(rc, 0)
            self.assertIn(f"push: {dst} {said}", out)
            self.assertFalse(os.path.exists(dst))


class Answers(unittest.TestCase):
    """How a command's answer is cut out of the console (VM.run, answer)."""

    def test_a_prompt_before_the_first_line(self):
        # Base runs 51338353759 and 51381488367: the prompt of the command
        # before came late, G3 read "$ sid=c3" and "$ program=...", and said
        # that the session and the program were wrong.
        for late in ("$ ", "\r\n$ ", "$ > > "):
            text = late + "\r\n__END20__BEGIN\r\nsid=c3\r\nName=s1\r\n\r\n__END20__ 0\r\n$ "
            self.assertEqual(vmtest.answer(text, "__END20__"), "sid=c3\nName=s1")

    def test_an_answer_with_no_newline_at_its_end(self):
        # Base run 51379116087: G3 read "active running $".
        self.assertEqual(vmtest.answer("__END2__BEGIN\r\nactive running \r\n__END2__ 0\r\n$ ", "__END2__"), "active running ")

    def test_no_output(self):
        self.assertEqual(vmtest.answer("$ \r\n__END20__BEGIN\r\n\r\n__END20__ 0\r\n", "__END20__"), "")

    def test_a_dollar_inside_the_output_stays(self):
        self.assertEqual(vmtest.answer("$ __END20__BEGIN\r\n$ a\r\n$ \r\n\r\n__END20__ 0\r\n", "__END20__"), "$ a\n$ ")

    def test_no_marks_is_not_read(self):
        with self.assertRaises(vmtest.NotRead):
            vmtest.answer("sid=c3\r\n__END20__ 0\r\n", "__END20__")

    def test_a_shell_on_a_terminal(self):
        v = ShellVM()
        self.addCleanup(v.stop)
        self.assertEqual(v.run("echo a=1; echo b=2", 20), (0, "a=1\nb=2"))
        self.assertEqual(v.run("printf 'active running '", 20), (0, "active running "))
        self.assertEqual(v.run("X=5; false", 20), (1, ""))
        self.assertEqual(v.run("echo $X\ncat <<'EOF'\n$ x\nEOF\n(exit 127)", 20), (127, "5\n$ x"))
        # Without job control: macOS's own bash 3.2 at times prints "child
        # setpgid: Operation not permitted" when it starts such a program.
        self.assertEqual(v.run("set +m; ( sleep 0.1 & )", 20), (0, ""))
        with self.assertRaises(vmtest.Timeout):
            v.run("sleep 2", 0.3)


class FactsRead(unittest.TestCase):
    """A fact that is not in the answer is not read, never wrong."""

    def test_a_missing_fact(self):
        f = vmtest.Facts("notify=main\npid=\n", maybe=("Active",))
        self.assertEqual((f.get("notify"), f.get("pid"), f.get("Active")), ("main", "", None))
        for ask in (lambda: f.get("program"), lambda: f.get("program", ""), lambda: f["program"]):
            with self.assertRaisesRegex(vmtest.NotRead, "(?s)program.*notify=main"):
                ask()

    def test_a_test_is_inconclusive_unless_a_check_failed(self):
        self.assertEqual(integ.verdict({"a": True}, True), "inconclusive")
        self.assertEqual(integ.verdict({}, True), "inconclusive")
        self.assertIs(integ.verdict({"a": True, "b": False}, True), False)
        self.assertIs(integ.verdict({"a": True}, False), True)
        self.assertIs(integ.verdict({}, False), False)


class SongsNumber(unittest.TestCase):
    """now-playing-guest.py's copy of what a request for a picture says (T882), against the two
    examples given with the program's own (desktop/system/artwork/src/song.rs, T677)."""

    def setUp(self):
        # It reads its user and app from its arguments.
        with unittest.mock.patch.object(sys, "argv", ["", pwd.getpwuid(os.getuid()).pw_name, "org.example.App"]):
            self.guest = load("now_playing_guest", "now-playing-guest.py")

    def test_a_request(self):
        self.assertEqual(self.guest.wanted(("/org/mpris/MediaPlayer2/Track/1", "A", None, None, None), "file:///tmp/a.png"),
                         "0ec33d40d4eef432c64a052cbc2dae622577894a221b29880fb4cd5df7f1f800")

    def test_a_song_with_all_five(self):
        self.assertEqual(self.guest.digest("/a/1", "A", ["B"], "C", "file:///m/1.flac"), "6cff92428e74dfc12d8a98c90b03eeed")

    def test_a_long_text_by_its_length_and_its_start(self):
        song = lambda title: self.guest.digest("/a/1", title, None, None, None)
        self.assertEqual(song("x" * 4096 + "1"), song("x" * 4096 + "2"))
        self.assertNotEqual(song("x" * 4096 + "1"), song("x" * 4096 + "22"))


class FirstFrameLines(unittest.TestCase):
    """first-frame-guest.py's reading of the unit's journal (T704)."""
    WHOLE = ('{"event":"trace-launch","what":"first-commit","ms":390.1,"hold":"held"}\n'
             '{"event":"trace-launch","what":"first-commit","ms":390.3,"hold":"released"}\n'
             '{"event":"trace-launch","what":"first-frame","ms":495.5,"hold":"released"}\n')

    def setUp(self):
        self.times = load("first_frame_guest", "first-frame-guest.py").times

    def test_the_first_of_each(self):
        log = '{"event":"trace-launch","what":"claimed","ms":2.436}\n' + self.WHOLE
        self.assertEqual(self.times(log), {"claimed": 2.436, "first-commit": 390.1, "first-frame": 495.5})

    def test_a_line_cut_by_another(self):
        cut = '{"event":"trace-launch","what":"{"event":"trace-launch","what":"claimed","ms":10.6}first-commit","ms":389.9,"hold":"held"}\n'
        # The line that cut in is whole; the one it cut is not.
        self.assertEqual(self.times(cut + self.WHOLE), {"claimed": 10.6, "first-commit": 390.1, "first-frame": 495.5})
        self.assertEqual(self.times(cut), {"claimed": 10.6})


class ReadySaid(unittest.TestCase):
    """What the compositor's lines on READY=1 are taken for (G3, T1505, T2434)."""

    # The two lines of run 52330790450.
    BOUND = ("2026-12-28T16:22:28.121817Z  WARN rouge_compositor::shell: session: READY=1 at the bound (2000 ms); not waited for: "
             "shell process `shell` (it reserves space, and no exclusive zone yet of `com.rougeos.Shell.dock`)\n")
    SENT = "2026-12-28T16:22:28.122199Z  INFO rouge_compositor::shell: session: READY=1 sent 2001 ms after start (the bound); usable area 0,28 1280x739\n"
    IN_TIME = "2026-12-28T16:22:27.221817Z  INFO rouge_compositor::shell: session: READY=1 sent 1104 ms after start (every shell process is in); usable area 0,28 1280x651\n"

    def test_the_dock_alone_is_written_down(self):
        self.assertEqual(integ.ready_said(self.BOUND + self.SENT), "dock late")
        self.assertEqual(integ.ready_said((self.BOUND + self.SENT).replace("\n", "\r\n")), "dock late")
        self.assertEqual(integ.ready_said(self.IN_TIME + self.BOUND + self.SENT), "dock late")

    def test_in_time(self):
        self.assertEqual(integ.ready_said(self.IN_TIME), "in")

    def test_anything_else_missing_is_late(self):
        dock = "`com.rougeos.Shell.dock`"
        for missing in ("`com.rougeos.Shell.menu-bar`", f"`com.rougeos.Shell.menu-bar`, {dock}", f"{dock}, `com.rougeos.Shell.menu-bar`"):
            self.assertEqual(integ.ready_said(self.BOUND.replace(dock, missing) + self.SENT), "late", missing)
        other = "), `dev-strip` (it reserves space, and no exclusive zone yet)\n"
        for line in (self.BOUND.replace(")\n", other), self.BOUND.replace("process `shell`", "process `dev-strip`"),
                     self.BOUND.replace(f" of {dock}", ""), self.BOUND[:-10] + "\n"):
            self.assertEqual(integ.ready_said(line + self.SENT), "late", line)

    def test_what_is_not_said_is_late(self):
        for said in ("", self.BOUND, self.SENT, self.BOUND + self.SENT + self.SENT):
            self.assertEqual(integ.ready_said(said), "late", said)


class ZonesAtTop(unittest.TestCase):
    """Which pieces of the shell reserve space along the top (G7, T809)."""

    LINE = "INFO rouge_compositor::shell: session: shell process `{}`: a layer surface committed (first true, buffer false, exclusive zone Some({})); usable area {}"

    def zones(self, *lines):
        return integ.zones_at_top("\n".join(self.LINE.format(*l) for l in lines))

    def test_one_bar_and_the_strip_in_either_order(self):
        # As in run 51338353759, where the bar came first, and the Mac's VM, where the strip did.
        self.assertEqual(self.zones(("background", "DontCare", "0,0 1280x800"), ("shell", "Exclusive(28)", "0,28 1280x772"),
                                    ("dev-strip", "Exclusive(33)", "0,28 1280x739")), {"shell": True, "dev-strip": False})
        self.assertEqual(self.zones(("dev-strip", "Exclusive(33)", "0,0 1280x767"),
                                    ("shell", "Exclusive(28)", "0,28 1280x739")), {"dev-strip": False, "shell": True})

    def test_two_bars_are_seen(self):
        self.assertEqual(self.zones(("shell", "Exclusive(28)", "0,28 1280x772"), ("menu-bar", "Exclusive(28)", "0,56 1280x744")),
                         {"shell": True, "menu-bar": True})

    def test_a_piece_started_again_after_the_area_was_whole(self):
        self.assertEqual(self.zones(("shell", "Exclusive(28)", "0,28 1280x772"), ("dev-strip", "Exclusive(33)", "0,0 1280x767"),
                                    ("shell", "Exclusive(28)", "0,28 1280x739")), {"shell": True, "dev-strip": False})


class CoverParts(unittest.TestCase):
    """The sign-in screen's cover (G20) on 1280x800: the middle is at 640, 400."""

    def parts(self, *lit):
        return {k: n for k, n in integ.cover_parts(lit, 1280, 800).items() if n}

    def test_the_sign_the_name_and_the_field(self):
        self.assertEqual(self.parts((640, 378), (655, 420)), {"middle": 2})
        self.assertEqual(self.parts((598, 429), (681, 446), (430, 440)), {"name": 3})
        self.assertEqual(self.parts((520, 456), (759, 491)), {"field": 2})

    def test_what_is_none_of_the_covers(self):
        self.assertEqual(self.parts((10, 10), (640, 520), (300, 440), (500, 470)), {"rest": 4})


class StripIn(unittest.TestCase):
    """Where the development strip lies in a picture (G7): 33 rows, its top one a line."""

    STRIP, LINE, WALLPAPER, BLACK = (246, 246, 247), (214, 214, 216), (99, 90, 87), (0, 0, 0)

    def strip(self, first, *below):
        """The strip's top line at row `first`; `below`: the colours of the last rows, from the bottom up."""
        def pixel(x, y):
            if 800 - y <= len(below):
                return below[799 - y]
            return self.LINE if y == first else self.STRIP if first < y < first + 33 else self.WALLPAPER
        return integ.strip_in(pixel, 800)

    def test_along_the_bottom(self):
        self.assertEqual(self.strip(767), (self.STRIP, 767))

    def test_under_a_round_corner(self):
        # Black, then the curve's soft edge.
        self.assertEqual(self.strip(767, *[self.BLACK] * 6, (120, 120, 120), (190, 190, 190)), (self.STRIP, 767))

    def test_above_the_dock(self):
        self.assertEqual(self.strip(679, *[self.BLACK] * 6), (self.STRIP, 679))

    def test_no_strip(self):
        self.assertEqual(self.strip(900), (self.WALLPAPER, 800))


class NoTpmWaits(unittest.TestCase):
    """D3's limit on the waits (integrity.py, no_tpm_waits_ok)."""

    def test_the_start_that_makes_the_area_may_take_its_time(self):
        # Base run 50729738121: the first start, with no wait for a TPM,
        # took 2.55 s in the area's unit because it made the area.
        self.assertTrue(integ.no_tpm_waits_ok({"wait-id": 0.04, "wait-area": 2.55}))

    def test_a_slow_runner_is_not_a_wait(self):
        # Base run 50761201774: later starts that waited for nothing took
        # 2.02 and 2.12 s on a loaded runner.
        self.assertTrue(integ.no_tpm_waits_ok({"wait-id": 0.04, "wait-area": 2.12}))
        self.assertTrue(integ.no_tpm_waits_ok({"wait-id": 1.9, "wait-area": 0.56}))

    def test_a_wait_for_a_tpm_fails_at_any_start(self):
        # What the image did before: 5 s in the machine ID's step, 10 s in the area's.
        self.assertFalse(integ.no_tpm_waits_ok({"wait-id": 5.03, "wait-area": 0.5}))
        self.assertFalse(integ.no_tpm_waits_ok({"wait-id": 0.04, "wait-area": 12.1}))
        self.assertFalse(integ.no_tpm_waits_ok({"wait-id": 0.04, "wait-area": 10.2}))

    def test_a_wait_that_was_not_measured_fails(self):
        self.assertFalse(integ.no_tpm_waits_ok({"wait-id": None, "wait-area": 0.5}))
        self.assertFalse(integ.no_tpm_waits_ok({"wait-id": 0.04}))


class FakeConsole:
    """A serial console that prints `script`, a list of (seconds after the
    start, text), as time passes; wait() is vmtest.VM.wait's contract."""

    def __init__(self, script):
        self.t0, self.script = time.time(), script

    def text(self):
        now = time.time() - self.t0
        return "".join(t for at, t in self.script if at <= now)

    def wait(self, patterns, timeout, since=0):
        end = time.time() + timeout
        while True:
            t = self.text()[since:]
            for p in patterns:
                m = re.search(p, t)
                if m:
                    return p, m
            if time.time() >= end:
                return None, None
            time.sleep(0.02)


# What base run 50915238670's serial logs show (task T320).
FW_REFUSED = ('BdsDxe: loading Boot0001 "UEFI Misc Device" from PciRoot(0x0)/Pci(0x3,0x0)\r\n'
              'BdsDxe: starting Boot0001 "UEFI Misc Device" from PciRoot(0x0)/Pci(0x3,0x0)\r\n'
              '../src/boot/boot.c:3024@call_image_start: Error loading EFI binary \\EFI\\Linux\\bootc\\x.efi: Access denied\r\n'
              'BdsDxe: failed to start Boot0001 "UEFI Misc Device" from PciRoot(0x0)/Pci(0x3,0x0): Access Denied\r\n')
FW_NEXT = ">>Start PXE over IPv4.\r\n"
FW_LOADER_REFUSED = ('BdsDxe: loading Boot0001 "UEFI Misc Device" from PciRoot(0x0)/Pci(0x3,0x0)\r\n'
                     'BdsDxe: failed to load Boot0001 "UEFI Misc Device" from PciRoot(0x0)/Pci(0x3,0x0): Access Denied\r\n')
NORMAL_START = ('BdsDxe: loading Boot0001 "UEFI Misc Device" from PciRoot(0x0)/Pci(0x3,0x0)\r\n'
                'BdsDxe: starting Boot0001 "UEFI Misc Device" from PciRoot(0x0)/Pci(0x3,0x0)\r\n'
                '[    0.000000] Linux version 7.3.8 (rouge@buildbox)\r\n')
LOGIN_LINE = "rouge login: root (automatic login)\r\n"


class LoginLine(unittest.TestCase):
    """The automatic login is known also where the kernel speaks in the middle
    of its line, twice in run 53006127401."""

    def test_split_or_whole(self):
        import vmtest
        k = "[   11.937774] BTRFS info (device dm-1): enabling free space tree\r\n"
        for line in (LOGIN_LINE, f"rouge logi{k}n: root (automat{k}ic login)\r\n", f"rouge login: ro{k}{k}ot (a{k}utomatic login)\r\n",
                     f"rouge login: r{k}oot (automatic logi{k}n)\r\n"):
            self.assertRegex(line, vmtest.LOGIN)
        for line in ("rouge login: ", f"rouge logi{k}n: ", f"rouge login: {k}", f"root {k}", "login: dev"):
            self.assertNotRegex(line, vmtest.LOGIN)


class TamperWaits(unittest.TestCase):
    """A tamper test ends on the evidence of refusal (integrity.py,
    await_login), and a login is never missed for it."""

    def wait(self, script, refused, wait_s=3.0, grace_s=0.6):
        t0 = time.time()
        logged_in, how = integ.await_login(FakeConsole(script), wait_s, refused, grace_s)
        return logged_in, how, time.time() - t0

    def test_a_refused_start_ends_on_its_evidence(self):
        for first in (FW_REFUSED, FW_LOADER_REFUSED):
            # Far from the limit, also on a machine that is slow at the moment.
            logged_in, how, took = self.wait([(0.1, first), (0.2, FW_NEXT)], integ.FIRMWARE_REFUSED, wait_s=60)
            self.assertFalse(logged_in, how)
            self.assertLess(took, 30, how)

    def test_a_login_after_the_evidence_is_seen(self):
        # A tampered image that reaches a login all the same fails its test.
        logged_in, how, _ = self.wait([(0.1, FW_REFUSED + FW_NEXT), (0.4, NORMAL_START + LOGIN_LINE)],
                                      integ.FIRMWARE_REFUSED)
        self.assertTrue(logged_in, how)

    def test_an_untampered_start_logs_in(self):
        for refused in (integ.FIRMWARE_REFUSED, integ.PID1_FROZEN, integ.REBOOTED_TWICE, None):
            logged_in, how, took = self.wait([(0.1, NORMAL_START), (0.3, LOGIN_LINE)], refused, wait_s=60)
            self.assertTrue(logged_in, how)
            self.assertLess(took, 30, how)

    def test_a_kernel_message_inside_the_line_hides_no_login(self):
        for n in range(1, len(LOGIN_LINE) - 1):
            line = LOGIN_LINE[:n] + "[    7.894216] clocksource: Watchdog remote CPU 2 read timed out\r\n" + LOGIN_LINE[n:]
            self.assertTrue(re.search(integ.LOGIN, line), line)

    def test_no_evidence_waits_the_whole_limit(self):
        logged_in, how, took = self.wait([(0.1, NORMAL_START)], integ.FIRMWARE_REFUSED, wait_s=1.0)
        self.assertFalse(logged_in, how)
        self.assertGreaterEqual(took, 1.0, how)
        self.assertIn("whole wait", how)

    def test_the_firmware_refusing_without_going_on_is_not_yet_evidence(self):
        logged_in, how, took = self.wait([(0.1, FW_REFUSED)], integ.FIRMWARE_REFUSED, wait_s=1.0)
        self.assertGreaterEqual(took, 1.0, how)

    def test_a_normal_start_is_no_evidence(self):
        for refused in (integ.FIRMWARE_REFUSED, integ.PID1_FROZEN, integ.REBOOTED_TWICE):
            self.assertIsNone(re.search(refused, NORMAL_START + FW_NEXT + LOGIN_LINE), refused)

    def test_pid1_frozen(self):
        text = ("[    5.021683] systemd[1]: Failed to execute /sbin/init, giving up: Input/output error\r\n"
                "[!!!!!!] Failed to execute /sbin/init.\r\n[    5.028289] systemd[1]: Freezing execution.\r\n")
        self.assertTrue(re.search(integ.PID1_FROZEN, text))

    def test_two_failed_starts_then_a_third(self):
        start = "[    0.000000] Linux version 7.3.8 (rouge@buildbox)\r\n"
        failed = (start + "[    3.204725] initramfs-setup[275]: Error: Setting up /sysroot\r\n"
                  "Rebooting.\r\n[    3.662809] reboot: Restarting system\r\n")
        self.assertIsNone(re.search(integ.REBOOTED_TWICE, failed * 2))
        self.assertTrue(re.search(integ.REBOOTED_TWICE, failed * 2 + start))
        # Starts ended by a restart on purpose (S1, U1) are no evidence.
        self.assertIsNone(re.search(integ.REBOOTED_TWICE, (start + "reboot: Restarting system\r\n") * 3))


class Landing(unittest.TestCase):
    def kill(self, ns, delivered=True, sent=None):
        return {"ns": ns, "sent_ns": ns + 1 if sent is None else sent, "done_ns": ns + 2, "delivered": delivered}

    def test_a_kill_during_a_request_that_then_failed(self):
        self.assertTrue(guest.landed("kill", 100, 200, self.kill(150), ok=False))

    def test_a_kill_after_an_early_failure_does_not_count(self):
        # The order the review saw: START, END fail, KILL.
        self.assertFalse(guest.landed("kill", 100, 200, self.kill(250), ok=False))

    def test_a_kill_before_the_request_does_not_count(self):
        self.assertFalse(guest.landed("kill", 100, 200, self.kill(50), ok=False))

    def test_a_kill_that_failed_does_not_count(self):
        self.assertFalse(guest.landed("kill", 100, 200, self.kill(150, delivered=False), ok=False))

    def test_a_kill_not_carried_out_does_not_count(self):
        self.assertFalse(guest.landed("kill", 100, 200, {"ns": 150}, ok=False))

    def test_a_request_that_succeeded_despite_the_kill_does_not_count(self):
        self.assertFalse(guest.landed("kill", 100, 200, self.kill(150), ok=True))

    def test_a_restart_during_a_request_counts_whatever_the_request_did(self):
        self.assertTrue(guest.landed("restart", 100, 200, self.kill(150), ok=True))
        self.assertFalse(guest.landed("restart", 100, 200, self.kill(250), ok=True))
        self.assertFalse(guest.landed("restart", 100, 200, self.kill(150, delivered=False), ok=True))

    def test_a_kill_sent_after_the_request_ended_does_not_count(self):
        # Chosen during the request, the signal sent after it ended.
        self.assertFalse(guest.landed("kill", 100, 200, self.kill(150, sent=250), ok=False))
        self.assertFalse(guest.landed("kill", 100, 200, {"ns": 150, "done_ns": 160, "delivered": True}, ok=False))

    def cut(self, inflight, froze, opid="Ppower-1"):
        return f"AGMARK 1 OP START {opid} passwd u1\nAGMARK 2 OP CUT {opid} inflight={inflight} froze={froze}\n".encode()

    def test_a_power_cut_after_a_reply_does_not_count(self):
        text = self.cut(1, 1) + b"AGMARK 3 OP END Ppower-1 ok 4.8\n"
        self.assertFalse(host.power_landed(text, "Ppower-1"))

    def test_a_power_cut_with_the_request_in_flight(self):
        text = self.cut(1, 1)
        self.assertTrue(host.power_landed(text, "Ppower-1"))
        # Another request's reply does not count against it.
        self.assertTrue(host.power_landed(text + b"AGMARK 3 OP END Ppower-10 ok 1\n", "Ppower-1"))

    def test_a_power_cut_after_the_service_answered_does_not_count(self):
        # The service had written its end (and replied); the guest had not
        # yet written OP END.
        self.assertFalse(host.power_landed(self.cut(0, 1), "Ppower-1"))

    def test_a_power_cut_before_the_request_reached_the_service_does_not_count(self):
        self.assertFalse(host.power_landed(self.cut(0, 1), "Ppower-1"))

    def test_a_power_cut_without_a_freeze_does_not_count_and_is_noted(self):
        text = self.cut(1, 0)
        self.assertFalse(host.power_landed(text, "Ppower-1"))
        self.assertEqual([e["kind"] for e in host.cut_events(True, text, "Ppower-1")], ["info-freeze-failed"])
        self.assertEqual([e["kind"] for e in host.cut_events(True, self.cut(0, 1), "Ppower-1")], ["info-cut-not-in-flight"])
        self.assertEqual(host.cut_events(True, self.cut(1, 1), "Ppower-1"), [])
        self.assertEqual([e["kind"] for e in host.cut_events(False, b"", "Ppower-1")], ["harness-no-cut-mark"])

    def test_what_a_random_cut_says_about_the_password(self):
        ended = b"AGMARK 3 OP END Ppower-1 ok 4.8\n"
        # The change was answered "done" before the cut: the new password
        # must open, whatever the mark says.
        for mark in (self.cut(1, 1), self.cut(0, 1), self.cut(0, 0)):
            self.assertEqual(host.expect_after_random_cut(True, mark + ended, "Ppower-1"), "new")
        # In flight and frozen: either password may be the one that opens.
        self.assertEqual(host.expect_after_random_cut(True, self.cut(1, 1), "Ppower-1"), "either")
        # Frozen and not in flight, with no answer seen: the request had
        # ended, or had not reached the service yet. Not known which.
        self.assertEqual(host.expect_after_random_cut(True, self.cut(0, 1), "Ppower-1"), "either")
        # The freeze failed: the service went on running until the cut, so
        # nothing is known about where the change was (base run 50715503741
        # expected the new password here, and the old one opened).
        self.assertEqual(host.expect_after_random_cut(True, self.cut(1, 0), "Ppower-1"), "either")
        # No mark, or a mark that cannot be read: nothing is known.
        self.assertEqual(host.expect_after_random_cut(False, b"", "Ppower-1"), "either")
        self.assertEqual(host.expect_after_random_cut(True, b"", "Ppower-1"), "either")
        # A change answered "failed", and another request's answer, say nothing.
        self.assertEqual(host.expect_after_random_cut(True, self.cut(0, 1) + b"AGMARK 3 OP END Ppower-1 fail 4.8\n",
                                                      "Ppower-1"), "either")
        self.assertEqual(host.expect_after_random_cut(True, self.cut(0, 1) + b"AGMARK 3 OP END Ppower-10 ok 1\n",
                                                      "Ppower-1"), "either")

    def test_another_requests_cut_mark_is_not_this_ones(self):
        self.assertFalse(host.power_landed(self.cut(1, 1, "Ppower-10"), "Ppower-1"))
        self.assertIsNone(host.cut_mark(self.cut(1, 1, "Ppower-10"), "Ppower-1"))

    def test_no_cut_asked_for(self):
        self.assertFalse(host.power_landed(b"AGMARK 1 OP START Ppower-1 passwd u1\n", "Ppower-1"))


class InFlight(unittest.TestCase):
    """The guest's reading of the service's ops.log, frozen."""

    def log(self, *events):
        return "\n".join(json.dumps(e) for e in events) + "\n"

    def test_started_not_ended(self):
        text = self.log({"t": "150", "event": "start", "op": "passwd", "user": "u1"})
        self.assertTrue(guest.inflight(text, "passwd", "u1", 100))

    def test_ended_before_the_cut(self):
        text = self.log({"t": "150", "event": "start", "op": "passwd", "user": "u1"},
                        {"t": "180", "started": "150", "event": "end", "op": "passwd", "user": "u1", "ok": True})
        self.assertFalse(guest.inflight(text, "passwd", "u1", 100))

    def test_not_yet_received(self):
        # Only an earlier request of the same kind, ended.
        text = self.log({"t": "50", "event": "start", "op": "passwd", "user": "u1"},
                        {"t": "60", "started": "50", "event": "end", "op": "passwd", "user": "u1"})
        self.assertFalse(guest.inflight(text, "passwd", "u1", 100))

    def test_an_earlier_request_left_unended_does_not_count(self):
        # Started before this request (its service was killed).
        text = self.log({"t": "50", "event": "start", "op": "passwd", "user": "u1"})
        self.assertFalse(guest.inflight(text, "passwd", "u1", 100))

    def test_another_user_or_op(self):
        text = self.log({"t": "150", "event": "start", "op": "passwd", "user": "u2"},
                        {"t": "160", "event": "start", "op": "signin", "user": "u1"})
        self.assertFalse(guest.inflight(text, "passwd", "u1", 100))

    def test_a_torn_last_line_is_ignored(self):
        text = self.log({"t": "150", "event": "start", "op": "passwd", "user": "u1"}) + '{"t": "190", "started": "15'
        self.assertTrue(guest.inflight(text, "passwd", "u1", 100))


class Scrub(unittest.TestCase):
    """R3's reading of a scrub (task T1199)."""
    GOOD = "Error summary:    no errors found"
    TOLD = "Error summary:    super=2\n  Corrected:      0\n  Uncorrectable:  0\n  Unverified:     0\n"
    LINE = ("[   41.2] BTRFS error (device dm-1): scrub: super block at physical {} devid 1 has bad generation {} "
            "expect {}\n")

    def ahead(self):
        return self.TOLD + self.LINE.format(65536, 121, 120) + self.LINE.format(67108864, 121, 120)

    def test_clean(self):
        self.assertTrue(upd.scrubbed([self.GOOD])[0])

    def test_one_commit_away_then_clean(self):
        behind = self.TOLD.replace("super=2", "super=1") + self.LINE.format(67108864, 119, 120)
        for first in (self.ahead(), behind):
            clean, why = upd.scrubbed([first])
            self.assertFalse(clean)
            self.assertTrue(why.endswith("scrub again"))
            self.assertTrue(upd.scrubbed([first, self.GOOD])[0])

    def test_twice_is_not_clean(self):
        self.assertFalse(upd.scrubbed([self.ahead(), self.ahead()])[0])

    def test_real_faults(self):
        for said in (self.TOLD,  # no line of the kernel's to say which
                     self.TOLD + self.LINE.format(67108864, 118, 120),  # an old copy
                     self.TOLD + self.LINE.format(65536, 121, 120) + "scrub: super block at physical 67108864 devid 1 has bad csum",
                     self.ahead().replace("super=2", "super=2 csum=1"),
                     self.TOLD.replace("super=2", "csum=3").replace("Corrected:      0", "Corrected:      3"),
                     "ERROR: scrubbing /home/dev/user failed", ""):
            clean, why = upd.scrubbed([said, self.GOOD])
            self.assertFalse(clean, said)
            self.assertFalse(why.endswith("scrub again"), said)

    def test_it_scrubs_again_once_and_keeps_both(self):
        class V:
            def __init__(self, answers):
                self.answers = list(answers)

            def run(self, cmd, timeout):
                return 0, self.answers.pop(0)
        v = V([self.ahead(), self.GOOD, "not asked for"])
        clean, _, said = upd.scrub(v, "/x")
        self.assertTrue(clean)
        self.assertIn("super=2", said)
        self.assertEqual(v.answers, ["not asked for"])
        v = V([self.TOLD, "not asked for"])
        self.assertFalse(upd.scrub(v, "/x")[0])
        self.assertEqual(v.answers, ["not asked for"])


class KernelFaults(unittest.TestCase):
    """crash-guest.py's picking of the kernel's lines (T1888)."""

    def test_a_fault_is_told_under_the_thread_that_made_it(self):
        faults = load("crash_guest", "crash-guest.py").faults
        # The process was 2328; the kernel names its thread, 2340.
        fault = ("WorkerThread[2340]: segfault at 0 ip 00007f0000001234 sp 00007f0000002000 error 4 "
                 "in kit_node_host.node[1234,7f0000000000+2000000] likely on CPU 1")
        trap = "traps: node-MainThread[77] general protection fault ip:1 sp:2 error:0 in node[1,0+1]"
        code, other = "Code: 48 8b 00 <48> 8b 00", "usb 1-1: new device"
        self.assertEqual(faults([other, fault, other, code, "Code: not after a fault", trap, code, other]),
                         [fault, code, trap, code])
        self.assertEqual(faults([other, code]), [])


class CrashEvidence(unittest.TestCase):
    """crash-guest.py's journal lines and its word on a missing stack (T2617)."""

    guest = load("crash_guest", "crash-guest.py")

    def test_the_last_lines_are_those_since_the_process_started(self):
        def entry(at, words):
            return {"__MONOTONIC_TIMESTAMP": str(at), "_PID": "7", "SYSLOG_IDENTIFIER": "rouge-compositor", "MESSAGE": words}
        said = [entry(1, "the one before it"), *[entry(1_000_000 + n, f"line {n}") for n in range(250)],
                entry(9_000_000, "long after")]
        lines = self.guest.window(said, 1_000_000, 2_000_000)
        self.assertEqual(len(lines), 200)
        self.assertTrue(lines[0].endswith("rouge-compositor[7]: line 50"), lines[0])
        self.assertTrue(lines[-1].endswith(": line 249"), lines[-1])

    def test_a_stack_of_the_main_thread_that_says_nothing_is_none(self):
        other = "Stack trace of thread 9:\n#0  0x1 poll (libc.so.6 + 0x1)\n"
        empty = "Stack trace of thread 7:\n#0  0x2 n/a (n/a + 0x0)\nELF object binary architecture: AMD x86-64"
        self.assertFalse(self.guest.has_stack(empty + "\n" + other, "7"))
        self.assertFalse(self.guest.has_stack(other, "7"))
        self.assertTrue(self.guest.has_stack(other, "9"))

    def test_a_cut_core_is_told_with_who_cut_it(self):
        # An ELF core of one segment of 3 MiB at 4096, and only 1 MiB of it written.
        head = b"\x7fELF\x02\x01".ljust(32, b"\0") + struct.pack("<Q", 64)
        head = head.ljust(54, b"\0") + struct.pack("<HH", 56, 1)
        head = head.ljust(64, b"\0") + struct.pack("<IIQQQQQQ", 1, 6, 4096, 0, 0, 3 << 20, 3 << 20, 4096)
        with tempfile.NamedTemporaryFile() as core:
            core.write(head.ljust(1 << 20, b"\0"))
            core.flush()
            e = {"COREDUMP_PID": "7", "COREDUMP_FILENAME": core.name}
            why = self.guest.why_no_stack(e, [])
            self.assertIn("is cut, 1 of 3 MiB", why)
            self.assertIn("SIGKILL", why)
            self.assertIn("systemd-coredump cut it", self.guest.why_no_stack(e, ["Core of 7 was truncated to 1 bytes."]))
            core.truncate(4096 + (3 << 20))
            self.assertIn("is whole", self.guest.why_no_stack(e, []))
        self.assertIn("no core of it is kept. Resource limits disable it for process 7",
                      self.guest.why_no_stack({"COREDUMP_PID": "7"}, ["Resource limits disable it for process 7."]))


class StickLines(unittest.TestCase):
    def test_two_answers_in_one_line_are_two(self):
        # Image 27's run 52558406742: a line of the kernel's took the end of ours with it.
        text = upd.without_kernel("I9 one: is said ok: shown at 1280x800[   76.558050] BTRFS info\r\n"
                                  "[   88.568189] BTRFS info\r\nI9 killed: failed ok: [\"failed\"]\r\nI9 last FAIL: x ok: y\r\n")
        self.assertEqual(upd.stick_lines("I9", text), [("one: is said", "ok", "shown at 1280x800"),
                                                       ("killed: failed", "ok", '["failed"]'), ("last", "FAIL", "x ok: y")])


if __name__ == "__main__":
    unittest.main()
