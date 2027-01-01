#!/usr/bin/python3 -I
"""The program that is a linked app's SHELL
(os/services/environments/linked-shell; T2970), with a stand-in for
flatpak-spawn that notes its words and runs the command they end in, here."""

import json
import os
import select
import subprocess
import sys
import tempfile
import time
import unittest

PROGRAM = os.path.join(os.path.dirname(os.path.realpath(__file__)), "../services/environments/linked-shell")
SPAWN = """#!%s -I
import json, os, sys
words = sys.argv[1:]
with open(os.environ["NOTED"], "w") as f:
    json.dump(words, f)
while words and words[0].startswith("-"):
    words = words[1:]
os.environ["THERE"] = "yes"
os.execv(words[0], words)
""" % sys.executable
# Words that a shell would change if it read them.
WORDS = ["a  b", "", "$(echo no)", "`no`", "*", "'\"", "--env=X=1", "-x", "a\nb", "é;|&"]
SAY = 'printf "<%s>" "${THERE-app}" "$0" "$@"'


class LinkedShell(unittest.TestCase):
    def setUp(self):
        self.temporary = tempfile.TemporaryDirectory()
        self.addCleanup(self.temporary.cleanup)
        self.top = os.path.realpath(self.temporary.name)
        with open(f"{self.top}/flatpak-spawn", "w") as f:
            f.write(SPAWN)
        os.chmod(f"{self.top}/flatpak-spawn", 0o755)
        self.env = {"PATH": f"{self.top}:/usr/bin:/bin", "NOTED": f"{self.top}/noted", "HOME": self.top}

    def noted(self):
        if not os.path.exists(self.env["NOTED"]):
            return None
        with open(self.env["NOTED"]) as f:
            return json.load(f)

    def at_terminal(self, *words, typed=None, env={}):
        """What is heard at a terminal of its own, and the exit status."""
        ours, theirs = os.openpty()
        program = subprocess.Popen([PROGRAM, *words], stdin=theirs, stdout=theirs, stderr=theirs, cwd=self.top,
                                   env=self.env | env, start_new_session=True)
        os.close(theirs)
        if typed:
            os.write(ours, typed.encode())
        heard, end = b"", time.monotonic() + 30
        while time.monotonic() < end:
            if select.select([ours], [], [], 0.1)[0]:
                try:
                    more = os.read(ours, 4096)
                except OSError:
                    break
                if not more:
                    break
                heard += more
            elif program.poll() is not None:
                break
        status = program.wait(timeout=10)
        os.close(ours)
        return heard.decode().replace("\r\n", "\n"), status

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
            ran = subprocess.run([PROGRAM, "-c", f"{SAY} > said; exit 3", "zero", *WORDS], stdin=stdin,
                                 stdout=stdout, cwd=self.top, env=self.env, timeout=30)
            self.assertEqual(ran.returncode, 3)
            with open(f"{self.top}/said") as f:
                self.assertEqual(f.read(), "".join(f"<{w}>" for w in ["app", "zero", *WORDS]))
            self.assertIsNone(self.noted())


if __name__ == "__main__":
    unittest.main()
