#!/usr/bin/env python3
"""Unit tests of os/files/session/rouge-screen (tasks T1757, T1980): which
screen it starts, by what it is told of the computer, and when it may bring one
to the front. The script runs with every
path of the system moved into a temporary folder and every tool it calls a
stand-in that only writes down what it was asked.

    python3 -I os/tests/test_rouge_screen.py
"""
import fcntl
import os
import re
import shutil
import subprocess
import sys
import tempfile
import threading
import time
import unittest

SCRIPT = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "files", "session", "rouge-screen")
ROOTS = ("/run/", "/var/", "/usr/libexec/", "/proc/", "/sys/", "/dev/tty1")
TOOLS = {
    # What each unit is, from files; a unit that is started runs at once.
    "systemctl": """echo "systemctl $*" >>$T/asked
for a in "$@"; do shift; case "$a" in -q | --no-block) ;; *) set -- "$@" "$a" ;; esac; done
case "$1" in
  is-system-running) echo running ;;
  list-units) [ ! -e $T/units ] || cat $T/units ;;
  show) case "$3" in
      ActiveState) cat "$T/active.$4" 2>/dev/null || echo inactive ;;
      MainPID) echo 7 ;;
      *) echo success ;;
    esac ;;
  is-active) shift
    for u in "$@"; do [ "$(cat "$T/active.$u" 2>/dev/null)" = active ] && exit 0; done; exit 1 ;;
  start) echo active >"$T/active.$2" ;;
  stop) rm -f "$T/active.$2" ;;
esac""",
    # What is in front, and whose: from the files "front.ActiveSession",
    # "front.Class" and "front.Name".
    "loginctl": """echo "loginctl $*" >>$T/asked
case "$1" in
  show-seat) [ ! -e $T/front.ActiveSession ] || cat $T/front.ActiveSession ;;
  show-session) # "3" is the screen's own session, on terminal 1.
    if [ "$2 $4" = "3 VTNr" ]; then echo 1; else cat "$T/front.$4" 2>/dev/null; fi ;;
  activate) [ -e $T/switch.fails ] || echo tty1 >$T/sys/class/tty/tty0/active ;;
esac""",
    "chvt": "echo \"chvt $*\" >>$T/asked; [ -e $T/switch.fails ] || echo tty$1 >$T/sys/class/tty/tty0/active",
    "timeout": "shift 3; exec \"$@\"", "udevadm": "", "modprobe": "",
    "stty": "echo 50 160", "setfont": "echo \"setfont $*\" >>$T/asked",
    # The lock is had six times a run: a script that waits and tries again for
    # ever ends there.
    "flock": "[ \"$1\" = -u ] || { echo x >>$T/locks; [ \"$(wc -l <$T/locks)\" -le 6 ]; }",
    "python3": "echo python3 >>$T/asked; read -r s rest <$T/proc/uptime; echo ${s%.*}",
    # Time passes only when the script waits.
    "sleep": "read -r s rest <$T/proc/uptime; echo \"$((${s%.*} + 1)).0 0\" >$T/proc/uptime",
}


class Rules(unittest.TestCase):
    def setUp(self):
        self.t = tempfile.mkdtemp(prefix="rouge-screen-test.")
        self.addCleanup(shutil.rmtree, self.t)
        with open(SCRIPT) as f:
            text = f.read()
        # In one pass: the temporary folder may itself be under /var.
        roots = "|".join(map(re.escape, ROOTS))
        text = re.sub(rf"(?<![\w$.}}-])({roots})", lambda m: self.t + m[1], text)
        rest = text.replace(self.t, "T")
        self.assertIsNone(re.search(rf"(^|[\s=\"'>(:-])({roots})", rest), "a path of the system is left")
        self.put("rouge-screen", text)
        for name, body in TOOLS.items():
            self.put(f"bin/{name}", f"#!/bin/sh\nT={self.t}\n{body}\n")
        self.put("usr/libexec/rouge-setup/program", "#!/bin/sh\n")
        # Answers one word a line, the last from then on.
        self.put("usr/libexec/rouge/setup-state",
                 f"#!/bin/sh\necho \"setup-state $*\" >>{self.t}/asked\n"
                 f"head -n 1 {self.t}/words\n[ \"$(wc -l <{self.t}/words)\" -le 1 ] || sed -i.bak 1d {self.t}/words\n")
        os.makedirs(os.path.join(self.t, "run"))
        self.put("proc/uptime", "100.0 0\n")
        # As the TEST image: the text login comes where it is asked for, and
        # is kept.
        self.put("usr/libexec/rouge/session/text-login-when-asked", "")
        self.put("usr/libexec/rouge/session/keeps-text-login", "")
        self.put("proc/self/mountinfo", "20 1 0:1 / /home rw - btrfs /dev/x rw\n")
        # The session of the screen's main process.
        self.put("proc/7/cgroup", "0::/user.slice/user-849.slice/session-3.scope\n")
        self.put("sys/class/drm/card0/present", "")
        self.put("sys/class/tty/tty0/active", "tty1\n")
        os.makedirs(os.path.join(self.t, "var/lib/rouge/area/services/rouge-setup"))
        os.makedirs(os.path.join(self.t, "dev"))

    def put(self, path, text):
        path = os.path.join(self.t, path)
        os.makedirs(os.path.dirname(path), exist_ok=True)
        with open(path, "w") as f:
            f.write(text)
        os.chmod(path, 0o755)

    def run_rules(self, *words, args=()):
        self.put("words", "".join(w + "\n" for w in words))
        self.put("asked", "")
        self.put("locks", "")
        r = subprocess.run(["sh", os.path.join(self.t, "rouge-screen"), *args], capture_output=True, text=True, timeout=120,
                           env={"PATH": f"{self.t}/bin:/usr/bin:/bin"})
        with open(os.path.join(self.t, "asked")) as f:
            asked = f.read()
        started = re.findall(r"systemctl start (?:--no-block )?(\S+)", asked)
        return r.returncode, started, asked

    WORD = "This computer is still starting."

    def tty1(self):
        try:
            with open(os.path.join(self.t, "dev/tty1")) as f:
                return f.read()
        except FileNotFoundError:
            return None

    def word(self):
        status, started, asked = self.run_rules("not-new", args=("--word",))
        self.assertEqual((status, started), (0, []))
        self.assertNotIn("chvt", asked)
        self.assertNotIn("activate", asked)
        self.assertNotIn("x", self.left_locks())
        return asked

    def left_locks(self):
        with open(os.path.join(self.t, "locks")) as f:
            return f.read()

    def test_a_start_without_a_screen_says_so_once_it_is_asked(self):
        self.without_the_text_login()
        # The clock and /run are new after every restart, so each start says it.
        asked = self.word()
        self.assertIn(self.WORD, self.tty1())
        self.assertIn("setfont -C ", asked)
        # In the middle of 160 columns.
        self.assertRegex(self.tty1(), r"\x1b\[25;\d\dH" + self.WORD)
        self.assertFalse(os.path.exists(os.path.join(self.t, "run/rouge-screen.shown")))
        # The screen that comes takes it away.
        self.run_rules("not-new")
        self.assertEqual(self.tty1(), "\x1b[2J\x1b[H")

    def test_no_word_where_no_screen_is_owed_or_somebody_is_there(self):
        # The TEST image as it is: the text login is kept.
        self.word()
        self.assertIsNone(self.tty1())
        self.without_the_text_login()
        # A screen or a person was seen: a usual start, or after a sleep.
        self.put("run/rouge-screen.shown", "")
        self.word()
        os.unlink(os.path.join(self.t, "run/rouge-screen.shown"))
        # A person's session in front.
        self.sessions(9, ben=9)
        self.word()
        os.unlink(os.path.join(self.t, "units"))
        self.put("sys/class/tty/tty0/active", "tty1\n")
        # No display.
        os.unlink(os.path.join(self.t, "sys/class/drm/card0-eDP-1/status"))
        self.word()
        self.assertIsNone(self.tty1())

    def test_a_screen_that_comes_while_the_word_is_written_clears_it(self):
        self.without_the_text_login()
        self.put("bin/setfont", f"#!/bin/sh\n: >{self.t}/run/rouge-screen.shown\n")
        self.word()
        self.assertEqual(self.tty1(), "\x1b[2J\x1b[H")

    def test_between_two_attempts_the_word_is_drawn_and_the_next_one_starts(self):
        self.without_the_text_login()
        self.screen_never_runs()
        self.put("run/rouge-screen.word", "")
        status, started, asked = self.run_rules("not-new")
        self.assertGreater(started.count("rouge-greeter.service"), 1)
        self.assertNotIn("chvt", asked)
        # A line that comes after it starts below it.
        self.assertTrue(self.tty1().endswith(self.WORD + " It can take a few minutes.\n\n"), repr(self.tty1()))

    def test_a_console_that_takes_nothing_holds_the_next_attempt_two_seconds(self):
        self.without_the_text_login()
        self.screen_never_runs()
        os.mkfifo(os.path.join(self.t, "dev/tty1"))  # no reader: a write stands
        self.put("run/rouge-screen.word", "")
        # One that does end what it runs, as the real one.
        self.put("bin/timeout", f"#!{sys.executable}\nimport subprocess, sys\n"
                 "try:\n    sys.exit(subprocess.run(sys.argv[4:], timeout=float(sys.argv[3])).returncode)\n"
                 f"except subprocess.TimeoutExpired:\n    open({os.path.join(self.t, 'held')!r}, 'a').write('x')\n    sys.exit(124)\n")
        asked = self.word()
        # Counted, not timed: a busy computer is slow at everything else.
        with open(os.path.join(self.t, "held")) as f:
            self.assertEqual(f.read(), "x")
        self.assertNotIn("setfont", asked)
        status, started, asked = self.run_rules("not-new")
        self.assertGreater(started.count("rouge-greeter.service"), 1)
        self.assertNotIn("setfont", asked)

    def test_the_word_comes_once_a_start(self):
        with open(os.path.join(os.path.dirname(SCRIPT), "rouge-screen-word.timer")) as f:
            timer = [l for l in f.read().splitlines() if l.startswith("On")]
        self.assertEqual(timer, ["OnBootSec=25"])

    def test_a_new_computer_gets_its_setup_and_another_the_sign_in_screen(self):
        self.assertEqual(self.run_rules("new")[1], ["rouge-setup-first.service"])
        os.unlink(os.path.join(self.t, "active.rouge-setup-first.service"))
        self.assertEqual(self.run_rules("not-new")[1], ["rouge-setup-over.service", "rouge-greeter.service"])
        self.put("var/lib/rouge/area/services/rouge-setup/.done", "")
        self.assertEqual(self.run_rules("not-new")[1], ["rouge-greeter.service"])
        # New again (its only account removed): the old mark goes.
        os.unlink(os.path.join(self.t, "active.rouge-greeter.service"))
        self.run_rules("new")
        self.assertFalse(os.path.exists(os.path.join(self.t, "var/lib/rouge/area/services/rouge-setup/.done")))

    def test_an_account_service_that_does_not_answer_at_first_is_asked_again(self):
        status, started, asked = self.run_rules("unavailable", "unavailable", "new")
        self.assertEqual((status, started), (0, ["rouge-setup-first.service"]))
        self.assertEqual(asked.count("setup-state computer"), 3)

    def test_one_that_never_answers_ends_with_the_sign_in_screen(self):
        for _ in range(2):
            self.assertEqual(self.run_rules("unavailable")[:2], (1, []))
        self.assertEqual(self.run_rules("unavailable")[:2], (0, ["rouge-greeter.service"]))

    def test_a_setup_that_runs_stays_until_a_session_has_left(self):
        self.put("active.rouge-setup-first.service", "active")
        status, started, asked = self.run_rules("not-new")
        self.assertEqual(started, ["rouge-setup-first.service"])
        self.assertNotIn("setup-state", asked)
        status, started, asked = self.run_rules("not-new", args=("ann",))
        self.assertIn("systemctl stop rouge-setup-first.service", asked)
        self.assertEqual(started, ["rouge-setup-over.service", "rouge-greeter.service"])
        self.put("active.rouge-setup-first.service", "active")
        self.assertEqual(self.run_rules("unavailable", args=("ann",))[1], ["rouge-setup-first.service"])

    def test_neither_new_nor_with_an_account_is_the_text_login_and_its_line(self):
        status, started, _ = self.run_rules("no-account")
        self.assertEqual((status, started), (0, ["getty@tty1.service"]))
        with open(os.path.join(self.t, "run/issue.d/50-rouge-no-account.issue")) as f:
            self.assertIn("does not know", f.read())

    def test_a_test_machine_that_asks_for_the_text_login_has_it_and_no_sign_in_screen(self):
        for where in ("@system", "@encrypted"):
            self.put(f"run/credentials/{where}/rouge.test.text-login", "1")
            self.assertEqual(self.run_rules("not-new")[:2], (0, ["getty@tty1.service"]))
            # A product, which has not the mark, reads no such credential.
            mark = os.path.join(self.t, "usr/libexec/rouge/session/text-login-when-asked")
            os.unlink(mark)
            self.assertIn("rouge-greeter.service", self.run_rules("not-new")[1])
            self.put("usr/libexec/rouge/session/text-login-when-asked", "")
            os.unlink(os.path.join(self.t, f"run/credentials/{where}/rouge.test.text-login"))

    def without_the_text_login(self):
        os.unlink(os.path.join(self.t, "usr/libexec/rouge/session/keeps-text-login"))
        self.put("sys/class/drm/card0-eDP-1/status", "connected\n")

    def screen_never_runs(self):
        body = TOOLS["systemctl"].replace('start) echo active >"$T/active.$2" ;;', "start) ;;")
        self.put("bin/systemctl", f"#!/bin/sh\nT={self.t}\n{body}\n")

    def waiting(self):
        return self.run_rules("not-new", args=("--waiting",))[0] == 0

    def test_a_start_owes_a_screen_until_one_is_in_front(self):
        self.assertFalse(self.waiting())
        self.without_the_text_login()
        self.assertTrue(self.waiting())
        self.run_rules("new")
        self.assertFalse(self.waiting())

    def test_no_screen_is_a_failed_start_after_three_attempts_and_two_minutes(self):
        self.without_the_text_login()
        self.screen_never_runs()
        self.put("proc/uptime", "10.0 0\n")
        status, started, asked = self.run_rules("not-new")
        self.assertIn("rouge-start-failed@rouge-greeter.service.service", asked)
        self.assertEqual(started.count("rouge-greeter.service"), 6)
        # A Python's start only at the end of an attempt, from the third on.
        self.assertEqual(asked.count("python3\n"), 4)
        self.assertNotIn("getty@tty1.service", started)
        # Late in a start, three attempts are still made.
        self.put("proc/uptime", "900.0 0\n")
        self.assertEqual(self.run_rules("not-new")[1].count("rouge-greeter.service"), 3)

    def test_after_a_screen_was_shown_a_lost_one_restarts_nothing(self):
        self.without_the_text_login()
        self.run_rules("not-new")
        os.unlink(os.path.join(self.t, "active.rouge-greeter.service"))
        self.screen_never_runs()
        # No text login is started: the sign-in screen is tried again, after
        # 5 s and then every 30 s at most, until it is there.
        body = TOOLS["systemctl"].replace('start) echo active >"$T/active.$2" ;;',
                                          'start) [ "$2" != rouge-greeter.service ] || echo x >>$T/tries\n    [ ! -e $T/tries ] || [ "$(wc -l <$T/tries)" -lt 4 ] || echo active >"$T/active.$2" ;;')
        self.put("bin/systemctl", f"#!/bin/sh\nT={self.t}\n{body}\n")
        self.put("bin/sleep", f"#!/bin/sh\nT={self.t}\n[ \"$1\" = 0.2 ] || [ \"$1\" = 0.1 ] || echo \"pause $1\" >>$T/asked\n{TOOLS['sleep']}\n")
        status, started, asked = self.run_rules("not-new", args=("ann",))
        self.assertEqual(status, 0)
        self.assertNotIn("rouge-start-failed", asked)
        self.assertNotIn("getty@tty1.service", started)
        self.assertEqual(re.findall(r"pause (\d+)", asked), ["5", "10", "20"])
        self.assertEqual(started.count("rouge-greeter.service"), 4)

    def greeter_ends_too_often(self, result="start-limit-hit", starts=False):
        runs = 'start) echo active >"$T/active.$2" ;;'
        body = (TOOLS["systemctl"].replace(runs, runs if starts else "start) ;;")
                .replace("*) echo success ;;",
                         f'*) case "$4" in rouge-greeter.service) echo {result} ;; *) echo success ;; esac ;;'))
        self.put("bin/systemctl", f"#!/bin/sh\nT={self.t}\n{body}\n")

    def test_a_failed_screen_run_that_was_cut_short_goes_on(self):
        self.without_the_text_login()
        self.put("run/rouge-screen.shown", "")
        self.greeter_ends_too_often()
        # It ends where the unit's time would (the lock's limit here).
        status, started, _ = self.run_rules("not-new", args=("-failed",))
        self.assertEqual(status, 1)
        self.assertIn("rouge-greeter.service", started)
        # The unit's result was reset by the run itself.
        self.greeter_ends_too_often("success")
        self.assertIn("rouge-greeter.service", self.run_rules("not-new", args=("-failed",))[1])
        # Once a screen is in front there is nothing left of it.
        self.greeter_ends_too_often(starts=True)
        self.assertEqual(self.run_rules("not-new", args=("-failed",))[0], 0)
        self.put("bin/systemctl", f"#!/bin/sh\nT={self.t}\n{TOOLS['systemctl']}\n")
        os.unlink(os.path.join(self.t, "active.rouge-greeter.service"))
        self.assertEqual(self.run_rules("not-new", args=("-failed",))[1], [])

    def test_no_account_without_the_text_login_starts_no_sign_in_screen(self):
        self.without_the_text_login()
        status_file = os.path.join(self.t, "sys/class/drm/card0-eDP-1/status")
        os.unlink(status_file)
        status, started, asked = self.run_rules("no-account")
        self.assertEqual((status, started), (1, []))
        # A display that comes, with no screen shown so far: a failed start.
        self.put("bin/sleep", f"#!/bin/sh\nT={self.t}\n[ \"$1\" != 30 ] || echo connected >{status_file}\n{TOOLS['sleep']}\n")
        status, started, asked = self.run_rules("no-account")
        self.assertEqual(status, 0)
        self.assertEqual(started, ["rouge-start-failed@rouge-greeter.service.service"])
        # After a screen was shown: stopped, and nothing more.
        self.put("run/rouge-screen.shown", "")
        self.assertEqual(self.run_rules("no-account")[:2], (0, []))

    def test_a_sign_in_screen_that_is_starting_is_not_left_behind_a_session(self):
        self.sessions(9, ben=9)
        self.put("active.rouge-greeter.service", "activating")
        self.assertIn("systemctl stop rouge-greeter.service", self.run_rules("not-new")[2])
        # A session that comes to the front while the screen starts.
        os.unlink(os.path.join(self.t, "units"))
        self.put("sys/class/tty/tty0/active", "tty1\n")
        body = TOOLS["systemctl"].replace(
            'start) echo active >"$T/active.$2" ;;',
            'start) echo active >"$T/active.$2"; echo "rouge-session@ben.service loaded active running x" >$T/units\n'
            "    echo tty9 >$T/sys/class/tty/tty0/active ;;")
        self.put("bin/systemctl", f"#!/bin/sh\nT={self.t}\n{body}\n")
        status, started, asked = self.run_rules("not-new")
        self.assertIn("rouge-greeter.service", started)
        self.assertIn("systemctl stop rouge-greeter.service", asked)

    def test_without_a_display_nothing_is_counted(self):
        self.without_the_text_login()
        os.unlink(os.path.join(self.t, "sys/class/drm/card0-eDP-1/status"))
        self.screen_never_runs()
        self.assertNotIn("rouge-start-failed", self.run_rules("not-new")[2])

    def test_a_test_machine_that_asks_is_like_one_without_the_text_login(self):
        self.put("sys/class/drm/card0-eDP-1/status", "connected\n")
        self.put("run/credentials/@system/rouge.test.cannot-start", "1")
        self.assertIn("rouge-start-failed@", self.run_rules("no-account")[2])

    def logind_does_not_answer(self):
        self.put("bin/loginctl", "#!/bin/sh\nexit 1\n")

    def test_logind_that_cannot_be_asked_for_two_minutes_is_a_failed_start(self):
        self.without_the_text_login()
        self.logind_does_not_answer()
        self.put("proc/uptime", "10.0 0\n")
        status, _, asked = self.run_rules("not-new")
        self.assertEqual(status, 1)
        self.assertNotIn("rouge-start-failed", asked)
        self.put("proc/uptime", "121.0 0\n")
        self.assertIn("rouge-start-failed@", self.run_rules("not-new")[2])
        # Not with a person's folder open.
        self.put("proc/self/mountinfo", "20 1 0:1 / /home/ann rw - btrfs /dev/x rw\n")
        self.assertNotIn("rouge-start-failed", self.run_rules("not-new")[2])

    def test_a_session_that_left_or_no_display_answers_the_question(self):
        self.without_the_text_login()
        self.screen_never_runs()
        self.run_rules("not-new", args=("ann",))
        self.assertFalse(self.waiting())
        os.unlink(os.path.join(self.t, "run/rouge-screen.shown"))
        os.unlink(os.path.join(self.t, "sys/class/drm/card0-eDP-1/status"))
        self.run_rules("not-new")
        self.put("sys/class/drm/card0-eDP-1/status", "connected\n")
        self.assertFalse(self.waiting())

    def sessions(self, front, **terminals):
        """Each person's session unit live on its terminal; `front` in front."""
        self.put("sys/class/tty/tty0/active", f"tty{front}\n")
        self.put("units", "".join(f"rouge-session@{u}.service loaded active running x\n" for u in terminals))
        for user, vt in terminals.items():
            self.put(f"run/rouge-session/{user}.tty", f"XDG_VTNR={vt}\n")

    def in_front(self, cls, name):
        self.put("front.ActiveSession", "5\n")
        self.put("front.Class", cls + "\n")
        self.put("front.Name", name + "\n")

    def test_the_end_of_the_session_in_front_brings_the_sign_in_screen_over_nobody(self):
        # ann's has gone from terminal 8, ben's is behind on 9.
        self.sessions(8, ben=9)
        status, started, asked = self.run_rules("not-new", args=("ann",))
        self.assertEqual(status, 0)
        self.assertIn("rouge-greeter.service", started)
        self.assertIn("loginctl activate 3", asked)
        # At once: it is the screen's own terminal that is waited for, not ben's.
        with open(os.path.join(self.t, "proc/uptime")) as f:
            self.assertEqual(f.read(), "100.0 0\n")
        # Every state in which a unit holds its terminal is asked for: the wait
        # for a restart after a crash, and a stop that is not over.
        self.assertIn("--state=active,activating,reloading,refreshing,deactivating,maintenance", asked)

    def note_of_a_change(self):
        """The note of a change, locked as the account service holds it, and the
        real flock for the rules."""
        if not shutil.which("flock"):
            self.skipTest("needs flock, which a Mac has not")
        os.unlink(os.path.join(self.t, "bin/flock"))
        self.put("run/rouge/accounts/changing", "")
        note = open(os.path.join(self.t, "run/rouge/accounts/changing"))
        self.addCleanup(note.close)
        fcntl.flock(note, fcntl.LOCK_EX)
        return note

    def test_a_run_for_who_is_signed_out_leaves_the_screen_to_the_change_that_runs(self):
        self.sessions(9, ann=8)
        note = self.note_of_a_change()
        status, started, asked = self.run_rules("not-new", args=("ben",))
        self.assertEqual((status, started), (0, []))
        self.assertNotIn("activate", asked)
        # A note that nobody holds is what a service that died has left.
        note.close()
        self.assertIn("rouge-greeter.service", self.run_rules("not-new", args=("ben",))[1])

    def test_a_run_after_sessions_have_ended_waits_for_the_end_of_a_change(self):
        # ben was brought forward and has ended; the account service brings ann
        # back, and only then lets the note go.
        self.sessions(9, ann=8)
        self.mark("ben")
        note = self.note_of_a_change()

        def ends():
            self.put("sys/class/tty/tty0/active", "tty8\n")
            os.unlink(os.path.join(self.t, "run/rouge/accounts/changing"))
            note.close()

        timer = threading.Timer(1, ends)
        timer.start()
        self.addCleanup(timer.cancel)
        status, started, asked = self.run_rules("not-new", args=("--ended",))
        self.assertEqual((status, started), (0, []))
        self.assertNotIn("activate", asked)

    def test_the_end_of_a_session_behind_changes_nothing(self):
        for who in ("ann", "-failed"):
            self.sessions(9, ben=9)
            self.in_front("user", "ben")
            # The screen has ended too often, as the -failed run asks.
            self.put("bin/systemctl", f"#!/bin/sh\nT={self.t}\n" +
                     TOOLS["systemctl"].replace("*) echo success ;;", "*) echo start-limit-hit ;;") + "\n")
            status, started, asked = self.run_rules("not-new", args=(who,))
            self.assertEqual(status, 0, who)
            self.assertNotIn("getty@tty1.service", started, who)
            self.assertNotIn("activate", asked)
            self.assertNotIn("chvt", asked)

    def mark(self, *users):
        for user in users:
            self.put(f"run/rouge-screen.ended/{user}", "")

    def left(self, folder):
        path = os.path.join(self.t, "run", folder)
        return sorted(os.listdir(path)) if os.path.isdir(path) else []

    def test_the_marks_of_ended_sessions_are_taken_and_kept_until_a_run_ends_well(self):
        # ann and ben ended at once, and ben's closing session is still in front.
        self.sessions(9, cara=10)
        self.in_front("user", "ben")
        self.mark("ann", "ben")
        self.put("switch.fails", "")
        self.screen_never_runs()
        self.put("bin/loginctl", "#!/bin/sh\nexit 1\n")
        self.assertEqual(self.run_rules("not-new", args=("--ended",))[0], 1)
        self.assertEqual((self.left("rouge-screen.ended"), self.left("rouge-screen.took")), ([], ["ann", "ben"]))
        self.put("bin/loginctl", f"#!/bin/sh\nT={self.t}\n{TOOLS['loginctl']}\n")
        self.put("bin/systemctl", f"#!/bin/sh\nT={self.t}\n{TOOLS['systemctl']}\n")
        os.unlink(os.path.join(self.t, "switch.fails"))
        status, started, asked = self.run_rules("not-new", args=("--ended",))
        self.assertEqual(status, 0)
        self.assertIn("rouge-greeter.service", started)
        self.assertEqual(self.left("rouge-screen.took"), [])

    def test_a_switch_that_does_not_happen_is_not_taken_for_a_screen(self):
        self.without_the_text_login()
        self.put("sys/class/tty/tty0/active", "tty9\n")
        self.put("switch.fails", "")
        self.put("proc/uptime", "10.0 0\n")
        self.assertIn("rouge-start-failed@", self.run_rules("not-new")[2])
        self.assertFalse(os.path.exists(os.path.join(self.t, "run/rouge-screen.shown")))

    def test_a_front_of_another_kind_is_left_alone(self):
        self.sessions(9)
        self.in_front("lock-screen", "ann")
        status, started, asked = self.run_rules("not-new", args=("ann",))
        self.assertEqual((status, started), (0, []))
        self.assertNotIn("activate", asked)

    def test_a_sign_in_screen_left_behind_a_session_is_stopped_but_not_during_a_sign_in(self):
        self.sessions(9, ben=9)
        self.put("active.rouge-greeter.service", "active")
        self.put("run/rouge/accounts/try-ben", "{}")
        self.assertNotIn("systemctl stop", self.run_rules("not-new")[2])
        os.unlink(os.path.join(self.t, "run/rouge/accounts/try-ben"))
        # Nor during a change from one person to another.
        self.put("run/rouge/accounts/changing", "")
        self.assertNotIn("systemctl stop", self.run_rules("not-new")[2])
        os.unlink(os.path.join(self.t, "run/rouge/accounts/changing"))
        self.assertIn("systemctl stop rouge-greeter.service", self.run_rules("not-new")[2])

    def left_behind(self, stop):
        """A sign-in screen behind ben's session, and `stop` for what its stop does."""
        self.sessions(9, ben=9)
        self.put("active.rouge-greeter.service", "active")
        self.put("bin/systemctl", f"#!/bin/sh\nT={self.t}\n" + TOOLS["systemctl"].replace(
            'stop) rm -f "$T/active.$2" ;;', f"stop) {stop} ;;") + "\n")
        status, _, asked = self.run_rules("not-new")
        self.assertEqual(asked.count("systemctl stop rouge-greeter.service"), 1)
        return status

    def test_a_sign_in_screen_left_behind_is_stopped_once_and_that_ends_well(self):
        self.assertEqual(self.left_behind('rm -f "$T/active.$2"'), 0)

    def test_a_sign_in_screen_that_came_forward_while_it_was_stopped_is_brought_back(self):
        self.assertEqual(self.left_behind('rm -f "$T/active.$2"; echo tty1 >"$T/sys/class/tty/tty0/active"'), 1)
        # The unit runs the rules again.
        status, started, asked = self.run_rules("not-new")
        self.assertEqual(status, 0)
        self.assertIn("rouge-greeter.service", started)
        self.assertIn("loginctl activate 3", asked)

    def test_a_front_that_cannot_be_read_after_the_stop_runs_the_rules_again(self):
        self.assertEqual(self.left_behind('rm -f "$T/active.$2" "$T/sys/class/tty/tty0/active"'), 1)

    def test_a_stop_that_fails_runs_the_rules_again(self):
        self.assertEqual(self.left_behind("exit 1"), 1)

    def test_a_sign_in_screen_that_comes_forward_between_the_two_looks_is_not_stopped(self):
        # The change that brings it ends right after ben was seen in front.
        self.sessions(9, ben=9)
        self.put("active.rouge-greeter.service", "active")
        self.put("run/rouge/accounts/changing", "")
        self.put("bin/systemctl", f"#!/bin/sh\nT={self.t}\n" + TOOLS["systemctl"].replace(
            "ActiveState) ", 'ActiveState) rm -f "$T/run/rouge/accounts/changing"; echo tty1 >"$T/sys/class/tty/tty0/active"; ') + "\n")
        status, _, asked = self.run_rules("not-new")
        self.assertEqual(status, 0)
        self.assertIn("systemctl show -P ActiveState rouge-greeter.service", asked)
        self.assertNotIn("systemctl stop", asked)

    def test_a_session_on_the_terminal_in_front_keeps_it_while_logind_says_nothing_of_it(self):
        # A restart: its unit waits, and no login session is there.
        self.sessions(8, ben=8)
        self.assertEqual(self.run_rules("not-new", args=("ann",))[:2], (0, []))
        # A start by hand has no note: terminal 8.
        os.unlink(os.path.join(self.t, "run/rouge-session/ben.tty"))
        self.assertEqual(self.run_rules("not-new", args=("ann",))[:2], (0, []))

    def test_a_session_being_signed_out_does_not_keep_its_terminal(self):
        self.sessions(8, ann=8)
        self.in_front("user", "ann")
        self.assertEqual(self.run_rules("not-new", args=("ann",))[:2], (0, []))
        self.put("run/rouge-session/ann.leaving", "")
        self.assertIn("rouge-greeter.service", self.run_rules("not-new", args=("ann",))[1])

    def test_the_sign_in_screen_that_is_there_already_is_left_in_peace(self):
        self.sessions(1, ben=9)
        self.in_front("greeter", "rouge-greeter")
        self.put("active.rouge-greeter.service", "active")
        status, _, asked = self.run_rules("not-new", args=("ann",))
        self.assertEqual(status, 0)
        self.assertNotIn("activate", asked)

    def test_a_known_answer_ends_the_time_without_one(self):
        self.put("run/rouge-screen.no-answer", "1\n")
        self.sessions(8, ben=9)
        self.assertEqual(self.run_rules("not-new", args=("ann",))[0], 0)
        self.assertFalse(os.path.exists(os.path.join(self.t, "run/rouge-screen.no-answer")))

    def test_a_front_that_cannot_be_known_ends_with_the_text_login_after_30_s(self):
        for break_it in (self.logind_does_not_answer,
                         lambda: os.unlink(os.path.join(self.t, "sys/class/tty/tty0/active"))):
            self.sessions(8, ben=9)
            break_it()
            self.put("proc/uptime", "200.0 0\n")
            for now, want in ((200, 1), (229, 1), (230, 0)):
                self.put("proc/uptime", f"{now}.0 0\n")
                status, started, asked = self.run_rules("not-new", args=("ann",))
                self.assertEqual(status, want, now)
            self.assertEqual(started, ["getty@tty1.service"])
            self.assertIn("chvt 1", asked)
            self.put("bin/loginctl", f"#!/bin/sh\nT={self.t}\n{TOOLS['loginctl']}\n")


if __name__ == "__main__":
    unittest.main()
