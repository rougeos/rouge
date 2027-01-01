#!/usr/bin/python3 -I
"""The program that is a linked app's SHELL
(os/services/environments/linked-shell; T2970), with a stand-in for
flatpak-spawn that notes its words and runs the command they end in, here.
While there is a file `unlinked` it refuses as the environments' service does.
LINKED_SHELL_SH="busybox sh" runs the program with another shell than /bin/sh."""

import fcntl
import json
import os
import select
import shutil
import signal
import struct
import subprocess
import sys
import tempfile
import termios
import time
import unittest

PROGRAM = os.path.join(os.path.dirname(os.path.realpath(__file__)), "../services/environments/linked-shell")
SPAWN = """#!%s -I
import json, os, sys
words = sys.argv[1:]
with open(os.environ["NOTED"], "a") as f:
    f.write(json.dumps(words) + "\\n")
if os.path.exists(os.environ["HOME"] + "/unlinked"):
    sys.exit("Portal call failed: GDBus.Error:org.freedesktop.DBus.Error.AccessDenied: "
             "this app is not linked to a dev environment")
if "--env=ROUGE_LINK_ASKED=1" in words:
    sys.exit(0)
while words and words[0].startswith("-"):
    words = words[1:]
os.environ["THERE"] = "yes"
os.execv(words[0], words)
""" % sys.executable
# Words that a shell would change if it read them.
WORDS = ["a  b", "", "$(echo no)", "`no`", "*", "'\"", "--env=X=1", "-x", "a\nb", "é;|&"]
SAY = 'printf "<%s>" "${THERE-app}" "$0" "$@"'
RUN = os.environ.get("LINKED_SHELL_SH", "").split() + [PROGRAM]
NOT_LINKED = "This app is not linked to a dev environment. You can link it in Settings, under Environments."
ENDED = ("The link between this app and its dev environment has ended. "
         "You can link it again in Settings, under Environments.")
ANY_KEY = "Press any key to close this terminal."
# What a program that the end of a link kills leaves behind: a raw terminal.
# flatpak-spawn ends with 137 itself where its command was killed.
UNLINK = 'stty raw -echo; : > "$HOME/unlinked"; exit 137'


def controlling():
    # A test run in the background was born with these ignored, and hands it on.
    signal.signal(signal.SIGINT, signal.SIG_DFL)
    signal.signal(signal.SIGQUIT, signal.SIG_DFL)
    fcntl.ioctl(0, termios.TIOCSCTTY, 0)


class Terminal:
    """The program at a terminal of its own, which controls it."""

    def __init__(self, test, words, env):
        self.ours, theirs = os.openpty()
        self.program = subprocess.Popen([*RUN, *words], stdin=theirs, stdout=theirs, stderr=theirs, cwd=test.top,
                                        env=env, start_new_session=True, preexec_fn=controlling)
        os.close(theirs)
        self.heard = b""
        self.is_open = True
        test.addCleanup(self.end)

    def end(self):
        self.close()
        if self.program.poll() is None:
            os.killpg(self.program.pid, signal.SIGKILL)
            self.program.wait()

    def close(self):
        if self.is_open:
            os.close(self.ours)
            self.is_open = False

    def said(self):
        return self.heard.decode(errors="replace").replace("\r", "")

    def listen(self, until=None, seconds=30):
        """Until `until` was heard, or the program has ended and said all."""
        end = time.monotonic() + seconds
        while time.monotonic() < end:
            if until is not None and until in self.said():
                return self.said()
            if select.select([self.ours], [], [], 0.05)[0]:
                try:
                    more = os.read(self.ours, 4096)
                except OSError:
                    more = b""
                if more:
                    self.heard += more
                    continue
                break
            if self.program.poll() is not None:
                break
        if until is not None and until not in self.said():
            raise AssertionError(f"not heard: {until!r} in {self.said()!r}")
        return self.said()

    def type(self, text):
        os.write(self.ours, text.encode())

    def status(self):
        self.listen()
        return self.program.wait(timeout=10)


class LinkedShell(unittest.TestCase):
    def setUp(self):
        self.temporary = tempfile.TemporaryDirectory()
        self.addCleanup(self.temporary.cleanup)
        self.top = os.path.realpath(self.temporary.name)
        with open(f"{self.top}/flatpak-spawn", "w") as f:
            f.write(SPAWN)
        os.chmod(f"{self.top}/flatpak-spawn", 0o755)
        self.env = {"PATH": f"{self.top}:/usr/bin:/bin", "NOTED": f"{self.top}/noted", "HOME": self.top}

    def calls(self):
        """The words of each call of flatpak-spawn."""
        if not os.path.exists(self.env["NOTED"]):
            return []
        with open(self.env["NOTED"]) as f:
            return [json.loads(line) for line in f]

    def noted(self):
        """Those of the latest call that ran a command."""
        ran = [w for w in self.calls() if "--env=ROUGE_LINK_ASKED=1" not in w]
        return ran[-1] if ran else None

    def terminal(self, *words, env={}):
        return Terminal(self, words, self.env | env)

    def at_terminal(self, *words, typed=None, env={}):
        """What is heard at a terminal of its own, and the exit status."""
        terminal = self.terminal(*words, env=env)
        if typed:
            terminal.type(typed)
        status = terminal.status()
        return terminal.said(), status

    def test_at_a_terminal_the_command_goes_to_the_environment_with_its_words(self):
        for before in (["-c"], ["-l", "-c"], ["-i", "-c"]):
            heard, status = self.at_terminal(*before, SAY + "; exit 7", "zero", *WORDS, env={"TERM": "vt100"})
            self.assertEqual(status, 7, heard)
            self.assertIn("".join(f"<{w}>" for w in ["yes", "zero", *WORDS]), heard)
            words = self.noted()
            self.assertEqual(words[:3], ["--host", "--watch-bus", "--env=TERM=vt100"])
            self.assertEqual(words[-len(WORDS) - 1:], ["zero", *WORDS])

    def test_colorterm_goes_along_when_the_app_has_one(self):
        self.at_terminal("-c", "true", env={"COLORTERM": "true color"})
        self.assertIn("--env=COLORTERM=true color", self.noted())
        self.at_terminal("-c", "true", env={"TERM": ""})
        self.assertFalse([w for w in self.noted() if w.startswith("--env=COLORTERM")])
        self.assertIn("--env=TERM=xterm-256color", self.noted())

    def test_at_a_terminal_with_no_words_it_is_a_shell_that_is_typed_to(self):
        heard, status = self.at_terminal(typed='echo "th""ere=$THERE shell=$SHELL"; exit 5\n')
        self.assertEqual(status, 5, heard)
        self.assertRegex(heard, r"there=yes shell=/bin/(ba)?sh\n")

    def test_without_a_terminal_it_is_the_app_s_own_shell(self):
        ours, theirs = os.openpty()
        self.addCleanup(os.close, ours)
        self.addCleanup(os.close, theirs)
        # None of the two at a terminal, only the input, only the output.
        for stdin, stdout in ((subprocess.DEVNULL, subprocess.PIPE), (theirs, subprocess.PIPE),
                              (subprocess.DEVNULL, theirs)):
            ran = subprocess.run([*RUN, "-c", f"{SAY} > said; exit 3", "zero", *WORDS], stdin=stdin,
                                 stdout=stdout, cwd=self.top, env=self.env, timeout=30)
            self.assertEqual(ran.returncode, 3)
            with open(f"{self.top}/said") as f:
                self.assertEqual(f.read(), "".join(f"<{w}>" for w in ["app", "zero", *WORDS]))
            self.assertIsNone(self.noted())

    def waits_then_closes(self, terminal, key, status):
        """Nothing ends before the key, and the key ends it."""
        time.sleep(1)
        self.assertIsNone(terminal.program.poll(), terminal.said())
        terminal.type(key)
        self.assertEqual(terminal.status(), status, terminal.said())

    def test_a_new_terminal_of_an_app_that_is_not_linked_says_so_and_stays(self):
        open(f"{self.top}/unlinked", "w").close()
        for key in ("q", "\r", "\x03"):
            terminal = self.terminal()
            heard = terminal.listen(ANY_KEY)
            self.assertIn(f"\n{NOT_LINKED}\n", heard)
            self.assertNotIn(ENDED, heard)
            self.waits_then_closes(terminal, key, 1)

    def test_what_was_typed_before_the_question_is_not_the_key(self):
        open(f"{self.top}/unlinked", "w").close()
        terminal = self.terminal()
        terminal.type("source there/bin/activate\n")
        terminal.listen(ANY_KEY)
        self.waits_then_closes(terminal, " ", 1)

    def test_a_terminal_that_was_open_says_that_the_link_ended(self):
        terminal = self.terminal("-c", UNLINK)
        heard = terminal.listen(ANY_KEY)
        self.assertIn(f"\n{ENDED}\n", heard)
        self.assertNotIn(NOT_LINKED, heard)
        # One key, with no Return: the raw modes were put back, and then one
        # key asked for.
        self.waits_then_closes(terminal, "q", 137)
        self.assertEqual(len(self.calls()), 2)

    def test_the_modes_are_as_before_once_it_has_closed(self):
        script = f'stty -a > before; "$@" -c \'{UNLINK}\'; stty -a > after'
        ours, theirs = os.openpty()
        self.addCleanup(os.close, ours)
        program = subprocess.Popen(["/bin/sh", "-c", script, "sh", *RUN], stdin=theirs, stdout=theirs, stderr=theirs,
                                   cwd=self.top, env=self.env, start_new_session=True, preexec_fn=controlling)
        os.close(theirs)
        self.addCleanup(program.kill)
        heard, typed, end = b"", False, time.monotonic() + 30
        while program.poll() is None and time.monotonic() < end:
            if select.select([ours], [], [], 0.05)[0]:
                try:
                    heard += os.read(ours, 4096)
                except OSError:
                    break
            if not typed and ANY_KEY.encode() in heard:
                os.write(ours, b"q")
                typed = True
        program.wait(timeout=10)
        with open(f"{self.top}/before") as before, open(f"{self.top}/after") as after:
            # PENDIN is the line discipline's own note, not a mode.
            self.assertEqual(before.read().replace("-pendin", "pendin"), after.read().replace("-pendin", "pendin"))
        self.assertIn(ENDED.encode(), heard)

    def test_input_that_never_stops_does_not_hold_it_for_ever(self):
        # It stops waiting for silence, and takes what comes next as the key.
        open(f"{self.top}/unlinked", "w").close()
        terminal = self.terminal()
        end = time.monotonic() + 20
        while terminal.program.poll() is None and time.monotonic() < end:
            try:
                terminal.type("x")
                if select.select([terminal.ours], [], [], 0.05)[0]:
                    terminal.heard += os.read(terminal.ours, 4096)
            except OSError:
                break
        self.assertEqual(terminal.program.wait(timeout=5), 1, terminal.said())

    def test_a_killed_program_s_modes_are_put_back_while_linked_too(self):
        # As when the app was linked again before it was asked.
        terminal = self.terminal("-c", "stty raw -echo; exit 137")
        self.assertEqual(terminal.status(), 137)
        modes = termios.tcgetattr(terminal.ours)[3]
        self.assertTrue(modes & termios.ICANON and modes & termios.ECHO)

    def test_without_stty_it_asks_for_return_and_still_stays(self):
        os.mkdir(f"{self.top}/bin")
        os.symlink(shutil.which("dd"), f"{self.top}/bin/dd")
        open(f"{self.top}/unlinked", "w").close()
        terminal = self.terminal(env={"PATH": f"{self.top}:{self.top}/bin"})
        terminal.listen("Press Enter to close this terminal.")
        self.waits_then_closes(terminal, "\n", 1)

    def test_closing_a_terminal_that_says_so_ends_it(self):
        open(f"{self.top}/unlinked", "w").close()
        terminal = self.terminal()
        terminal.listen(ANY_KEY)
        terminal.close()
        self.assertNotEqual(terminal.program.wait(timeout=10), 0)

    def test_a_shell_that_ends_by_itself_while_linked_just_ends(self):
        # A shell killed with signal 9 is 137 here too, as flatpak-spawn says it.
        for command, status, calls in (("exit 0", 0, 1), ("exit 1", 1, 2), ("exit 137", 137, 2), ("exit 3", 3, 1)):
            with self.subTest(command):
                if os.path.exists(self.env["NOTED"]):
                    os.remove(self.env["NOTED"])
                heard, got = self.at_terminal("-c", f"echo done; {command}")
                self.assertEqual((heard, got), ("done\n", status))
                self.assertEqual(len(self.calls()), calls)
                if calls == 2:
                    # What is asked after it runs nothing of the app's.
                    self.assertEqual(self.calls()[-1], ["--host", "--env=ROUGE_LINK_ASKED=1", "true"])

    def test_a_new_size_reaches_the_command(self):
        terminal = self.terminal("-c", "trap 'stty size; exit 6' WINCH; echo ready; while :; do sleep 0.05; done")
        terminal.listen("ready")
        fcntl.ioctl(terminal.ours, termios.TIOCSWINSZ, struct.pack("HHHH", 33, 111, 0, 0))
        self.assertEqual(terminal.status(), 6, terminal.said())
        self.assertIn("33 111", terminal.said())

    def test_control_c_is_the_command_s(self):
        # The command goes on after the first, and ends with its own status. It answers outside its trap: bash holds
        # back a Control-C that comes while it still handles the one before.
        terminal = self.terminal("-c", "n=0; said=0; trap 'n=$((n+1))' INT; echo ready; while :; do sleep 0.05; "
                                       "[ $n = $said ] || { said=$n; echo got-$n; [ $n = 2 ] && exit 42; }; done")
        terminal.listen("ready")
        terminal.type("\x03")
        terminal.listen("got-1")
        terminal.type("\x03")
        self.assertEqual(terminal.status(), 42, terminal.said())

    def test_a_hang_up_leaves_no_process(self):
        terminal = self.terminal("-c", "echo $$ > command; echo ready; while :; do sleep 0.05; done")
        terminal.listen("ready")
        with open(f"{self.top}/command") as f:
            command = int(f.read())
        # As an editor closes a terminal: its shell is told, then it is gone.
        os.kill(terminal.program.pid, signal.SIGHUP)
        terminal.program.wait(timeout=10)
        end = time.monotonic() + 10
        while time.monotonic() < end:
            try:
                os.kill(command, 0)
            except ProcessLookupError:
                return
            time.sleep(0.05)
        os.kill(command, signal.SIGKILL)
        self.fail("the command goes on")


if __name__ == "__main__":
    unittest.main()
