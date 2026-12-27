#!/usr/bin/env python3
"""Unit tests of os/files/test-session/rouge-screen (task T1757): which screen
it starts, by what it is told of the computer. The script runs with every
path of the system moved into a temporary folder and every tool it calls a
stand-in that only writes down what it was asked.

    python3 -I os/tests/test_rouge_screen.py
"""
import os
import re
import shutil
import subprocess
import tempfile
import unittest

SCRIPT = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "files", "test-session", "rouge-screen")
ROOTS = ("/run/", "/var/", "/usr/libexec/", "/proc/", "/sys/")
TOOLS = {
    # What each unit is, from files; a unit that is started runs at once.
    "systemctl": """echo "systemctl $*" >>$T/asked
for a in "$@"; do shift; case "$a" in -q | --no-block) ;; *) set -- "$@" "$a" ;; esac; done
case "$1" in
  is-system-running) echo running ;;
  list-units) ;;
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
    "loginctl": "echo \"loginctl $*\" >>$T/asked",
    "chvt": "", "udevadm": "", "modprobe": "", "flock": "",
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
        self.put("run/credentials/@system/rouge.test.greeter", "1")
        self.put("proc/uptime", "100.0 0\n")
        # As the TEST image: the text login is kept.
        self.put("usr/libexec/rouge-test/session/keeps-text-login", "")
        self.put("proc/self/mountinfo", "20 1 0:1 / /home rw - btrfs /dev/x rw\n")
        # The session of the screen's main process.
        self.put("proc/7/cgroup", "0::/user.slice/user-849.slice/session-3.scope\n")
        self.put("sys/class/drm/card0/present", "")
        os.makedirs(os.path.join(self.t, "var/lib/rouge/area/services/rouge-setup"))

    def put(self, path, text):
        path = os.path.join(self.t, path)
        os.makedirs(os.path.dirname(path), exist_ok=True)
        with open(path, "w") as f:
            f.write(text)
        os.chmod(path, 0o755)

    def run_rules(self, *words, args=()):
        self.put("words", "".join(w + "\n" for w in words))
        self.put("asked", "")
        r = subprocess.run(["sh", os.path.join(self.t, "rouge-screen"), *args], capture_output=True, text=True, timeout=120,
                           env={"PATH": f"{self.t}/bin:/usr/bin:/bin"})
        with open(os.path.join(self.t, "asked")) as f:
            asked = f.read()
        started = re.findall(r"systemctl start (?:--no-block )?(\S+)", asked)
        return r.returncode, started, asked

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

    def without_the_text_login(self):
        os.unlink(os.path.join(self.t, "usr/libexec/rouge-test/session/keeps-text-login"))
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
        status, started, asked = self.run_rules("not-new", args=("ann",))
        self.assertNotIn("rouge-start-failed", asked)
        self.assertIn("getty@tty1.service", started)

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


if __name__ == "__main__":
    unittest.main()
