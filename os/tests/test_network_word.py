#!/usr/bin/env python3
"""rouge-network-word against a computer of the test's own (T2345): two wired
cards, a NetworkManager and a networkd that behave as seen on the image, and
faults at each step. After every command no card has two managers. No machine
needed."""
import importlib.machinery
import importlib.util
import os
import shutil
import sys
import tempfile
import types
import unittest

HERE = os.path.dirname(os.path.abspath(__file__))
PROGRAM = os.path.join(HERE, "..", "files", "networkd", "rouge-network-word")
loader = importlib.machinery.SourceFileLoader("network_word", PROGRAM)
spec = importlib.util.spec_from_loader("network_word", loader)
w = importlib.util.module_from_spec(spec)
sys.dont_write_bytecode = True
loader.exec_module(w)

CARDS = ("enp1", "enp2")
TRIAL_ARGS = ("cable", "--until-confirmed")


class Killed(BaseException):
    """The program is killed before a command."""


class Computer:
    """What the program's commands meet. `fails` says which of them fail."""

    def __init__(self):
        self.units = {"NetworkManager.service": "active"}
        self.nm = {c: "connected" for c in CARDS}
        self.dirty = set()    # cards with what a networkd that was killed left
        self.rules = [19001, 20001, 32766]
        self.ran, self.fails, self.kill_at, self.count, self.two = [], lambda command: False, None, 0, []
        self.is_networkd_broken = False

    def networkd_on(self):
        return self.units.get(w.NETWORKD) == "active"

    def look(self, command):
        if self.networkd_on() and any(s != "unmanaged" for s in self.nm.values()) and self.units["NetworkManager.service"] == "active":
            self.two.append(command)

    def holder(self):
        if self.networkd_on():
            return "cable"
        nm = self.units["NetworkManager.service"] == "active" and all(s == "connected" for s in self.nm.values())
        return "present" if nm else "nobody"

    def adopt(self):
        """What NetworkManager does with the cards that it may manage."""
        for c in CARDS:
            if not os.path.exists(w.NM_CONF) and self.nm[c] == "unmanaged":
                self.nm[c] = "connected (externally)" if c in self.dirty else "connected"
            elif os.path.exists(w.NM_CONF):
                self.nm[c] = "unmanaged"

    def run(self, *command, check=True, wait=True):
        line = " ".join(command)
        self.count += 1
        if self.kill_at == self.count:
            raise Killed(line)
        if command[:2] == ("systemctl", "is-active"):
            return self.units.get(command[2], "inactive") + "\n"
        self.ran.append(line)
        if self.fails(command):
            if check:
                raise SystemExit(f"`{line}` failed")
            return ""
        out = self.do(command)
        self.look(line)
        return out

    def do(self, command):
        if command[0] == "nmcli":
            if command[1] == "-t":
                return "".join(f"{c}:{s}\n" for c, s in self.nm.items())
            if command[1:3] == ("general", "reload"):
                self.adopt()
            elif command[1:3] == ("device", "set"):
                self.nm[command[3]] = "disconnected"
            elif command[-2] == "connect":
                self.nm[command[-1]] = "connected"
        elif command[0] == "networkctl":
            return "".join(f"2 {c} ether routable configured\n" for c in CARDS)
        elif command[0] == "ip":
            if command[1:3] == ("address", "flush"):
                self.dirty.discard(command[-1])
                if self.nm[command[-1]] != "unmanaged":
                    self.nm[command[-1]] = "disconnected"
            elif command[2:4] == ("rule", "show"):
                return "".join(f"{p}:\tfrom all lookup main\n" for p in self.rules)
            elif command[2:4] == ("rule", "del"):
                self.rules = [p for p in self.rules if p != int(command[-1])]
        elif command[0] == "systemctl":
            words = [x for x in command[1:] if x != "--no-block"]
            # NetworkManager's unit is ordered after ours: a plain start of it
            # waits for the run that asked.
            if words == ["start", "NetworkManager.service"]:
                return ""
            words = [x for x in words if not x.startswith("--job-mode=")]
            verb, units = words[0], words[1:]
            if units == [w.SERVICE]:
                if "--no-block" not in command:
                    w.apply()
            elif verb in ("start", "restart"):
                for u in units:
                    if u == w.NETWORKD:
                        if os.path.exists(w.CABLE) and not self.is_networkd_broken:
                            self.units[u] = "active"
                            self.dirty.update(CARDS)
                        else:
                            self.units[u] = "failed" if self.is_networkd_broken else "inactive"
                    elif u != w.CHECK:
                        self.units[u] = "active"
                        if u == "NetworkManager.service":
                            self.adopt()
            elif verb == "stop":
                for u in units:
                    if u == w.NETWORKD and self.networkd_on():
                        self.dirty.clear()    # stopped in order, it takes off its own
                    self.units[u] = "inactive"
        return ""


class Word(unittest.TestCase):
    def setUp(self):
        self.d = d = tempfile.mkdtemp()
        self.addCleanup(shutil.rmtree, d)
        w.FOLDER, w.WORD = f"{d}/area/network-word", f"{d}/area/network-word/word"
        w.CABLE, w.NM_CONF = f"{d}/run/network-cable", f"{d}/run/conf.d/nm.conf"
        w.TAKEN, w.TRIAL, w.LOCK = f"{d}/run/taken", f"{d}/run/trial", f"{d}/lock"
        w.FOLDERS = tuple(f"{d}/network/{n}.d" for n in (1, 2))
        w.NET = f"{d}/net"
        os.makedirs(f"{d}/run")
        for c in CARDS:
            os.makedirs(f"{w.NET}/{c}/device")
            for name, text in (("type", "1\n"), ("carrier", "1\n")):
                with open(f"{w.NET}/{c}/{name}", "w") as f:
                    f.write(text)
        self.is_open, self.clock = True, 1000.0
        w.area_is_open = lambda: self.is_open
        self.said = []
        w.say = self.said.append
        w.os.geteuid = lambda: 0

        def sleep(s):
            self.clock += s
        w.time = types.SimpleNamespace(monotonic=lambda: self.clock, sleep=sleep, clock_gettime=lambda _: self.clock, CLOCK_MONOTONIC=1)
        w.deadline = None
        self.pc = Computer()
        w.run = self.pc.run

    def put(self, data):
        os.makedirs(w.FOLDER, exist_ok=True)
        with open(w.WORD, "wb") as f:
            f.write(data)

    def word(self):
        with open(w.WORD, "rb") as f:
            return f.read()

    def boot(self):
        """A new start: /run is new, and so is what runs."""
        shutil.rmtree(f"{self.d}/run")
        os.makedirs(f"{self.d}/run")
        self.pc.units = {"NetworkManager.service": "active"}
        self.pc.nm = {c: "connected" for c in CARDS}
        w.apply()

    def assert_back(self):
        self.assertEqual((self.pc.holder(), self.pc.two), ("present", []), self.pc.ran[-12:])
        self.assertEqual([os.path.exists(x) for x in (w.CABLE, w.NM_CONF, w.TAKEN, w.TRIAL)], [False] * 4)

    def retried(self, what, most=4):
        """As systemd does it: a run that failed or was killed is run again."""
        for _ in range(most):
            try:
                return what()
            except (SystemExit, Killed):
                pass
        return what()

    # ---- The word ----

    def test_words(self):
        for data, word in ((b"present\n", ("present", False)), (b"cable\n", ("cable", False)), (b"own\n", ("own", False)),
                           (b"cable until confirmed\n", ("cable", True))):
            self.put(data)
            self.assertEqual(w.read(), word, data)

    def test_damaged_words_are_present(self):
        for data in (b"", b"\n", b"cable", b"Cable\n", b"cable\n\n", b" cable\n", b"cable\0\n", b"cable until\n",
                     b"present until confirmed\n", b"cable\n" + b"x" * 4096, b"\xff\xfe", b"c" * 64):
            self.put(data)
            self.assertEqual(w.read(), ("present", False), data[:40])
        self.assertTrue(any("damaged" in x for x in self.said))

    def test_a_link_a_folder_and_a_pipe_are_present(self):
        os.makedirs(w.FOLDER)
        other = f"{w.FOLDER}/other"
        with open(other, "w") as f:
            f.write("cable\n")
        for make in (lambda: os.symlink(other, w.WORD), lambda: os.mkdir(w.WORD), lambda: os.mkfifo(w.WORD)):
            make()
            self.assertEqual(w.read(), ("present", False))
            (os.rmdir if os.path.isdir(w.WORD) else os.unlink)(w.WORD)

    def test_no_word_and_no_area_are_present(self):
        self.assertEqual(w.read(), ("present", False))
        self.put(b"cable\n")
        self.is_open = False
        self.assertEqual(w.read(), ("present", False))

    def test_a_start_with_no_word_does_nothing(self):
        w.apply()
        self.assertEqual(self.pc.ran, [])
        self.assertFalse(os.path.exists(w.WORD))

    def test_own_is_present_and_says_so(self):
        self.put(b"own\n")
        w.apply()
        self.assertEqual(self.pc.holder(), "present")
        self.assertTrue(any("not built yet" in x for x in self.said))

    # ---- The two ways ----

    def test_to_cable_and_back(self):
        w.main(["cable"])
        self.assertEqual((self.pc.holder(), self.pc.two), ("cable", []))
        started = next(x for x in self.pc.ran if x.startswith("systemctl --no-block start"))
        self.assertTrue(all(u in started for u in (*w.NETWORKD_SOCKETS, *w.SOCKETS, w.NETWORKD)), started)
        self.assertTrue(any("reset-failed" in x and "rouge-network.service" in x for x in self.pc.ran))
        with open(w.NM_CONF) as f:
            self.assertIn("\n[keyfile]\nunmanaged-devices=type:ethernet\n", f.read())
        w.main(["present"])
        self.assert_back()
        self.assertEqual(self.pc.rules, [32766])

    def test_what_lies_in_the_folders_never_keeps_the_cards_away(self):
        w.main(["cable"])
        for folder in w.FOLDERS:
            os.makedirs(f"{folder}/10-rouge.conf/deeper")
            os.symlink(f"{self.d}/area", f"{folder}/a-link")
        os.makedirs(f"{self.d}/area", exist_ok=True)
        w.main(["present"])
        self.assert_back()
        self.assertEqual([os.listdir(f) for f in w.FOLDERS], [[], []])
        self.assertTrue(os.path.exists(w.WORD), "a link is removed, not followed")

    def test_cards_that_networkd_left_dirty_are_cleaned(self):
        w.main(["cable"])
        self.pc.units[w.NETWORKD] = "failed"    # killed: its addresses stay
        self.pc.units["NetworkManager.service"] = "inactive"    # and NetworkManager starts anew
        self.pc.ran.clear()
        w.main(["present"])
        self.assert_back()
        flushed = [i for i, x in enumerate(self.pc.ran) if "address flush" in x]
        self.assertLess(max(flushed), self.pc.ran.index("systemctl --no-block --job-mode=ignore-dependencies start NetworkManager.service"),
                        "clean before NetworkManager sees them")

    def test_a_network_manager_on_its_way_is_not_taken_for_a_stopped_one(self):
        w.main(["cable"])
        self.pc.units["NetworkManager.service"] = "activating"
        self.pc.ran.clear()
        with self.assertRaises(SystemExit):
            w.main(["present"])
        self.assertFalse([x for x in self.pc.ran if x.startswith("ip ")])
        self.assertTrue(os.path.exists(w.TAKEN))

    # ---- The way back is owed until it has happened ----

    def trial(self):
        w.main(list(TRIAL_ARGS))
        self.assertEqual(self.pc.holder(), "cable")
        self.clock += w.LIMIT

    def test_a_change_that_nobody_confirms_goes_back(self):
        self.trial()
        w.main(["back"])
        self.assert_back()
        self.assertEqual(self.word(), b"present\n")

    def test_back_with_the_area_closed_or_full(self):
        for break_it in ("closed", "full"):
            with self.subTest(break_it):
                self.setUp()
                self.trial()
                real = w.write
                if break_it == "closed":
                    self.is_open = False
                else:
                    def full(*_):
                        raise OSError(28, "No space left")
                    w.write = full
                try:
                    w.main(["back"])
                finally:
                    w.write = real
                self.assert_back()
                # The word still says trial: with no record of this run, it is over.
                self.is_open = True
                self.boot()
                self.assertEqual((self.word(), self.pc.holder()), (b"present\n", "present"))

    def test_a_reload_that_fails_is_tried_again(self):
        self.trial()
        self.pc.fails = lambda c: c[:3] == ("nmcli", "general", "reload")
        with self.assertRaises(SystemExit):
            w.main(["back"])
        self.assertTrue(os.path.exists(w.TAKEN) and os.path.exists(w.TRIAL))
        self.pc.fails = lambda c: False
        w.main(["back"])
        self.assert_back()

    def test_present_puts_right_whatever_it_finds(self):
        w.main(["cable"])
        self.pc.fails = lambda c: c[:3] == ("nmcli", "general", "reload")
        with self.assertRaises(SystemExit):
            w.main(["present"])
        self.pc.fails = lambda c: False
        w.apply()
        self.assert_back()

    def test_network_manager_on_its_way_is_waited_for_and_no_answer_is_a_failure(self):
        for state, is_refused in (("activating", True), ("reloading", True), ("", True), ("failed", False)):
            with self.subTest(state):
                self.setUp()
                self.pc.units["NetworkManager.service"] = state
                if is_refused:
                    with self.assertRaises(SystemExit):
                        w.main(["cable"])
                    self.assertNotIn(w.NETWORKD, self.pc.units)
                else:
                    w.main(["cable"])

    def test_no_clock_no_trial(self):
        self.pc.fails = lambda c: c[1:3] == ("restart", w.TIMER)
        with self.assertRaises(SystemExit):
            w.main(list(TRIAL_ARGS))
        self.assertFalse(os.path.exists(w.WORD) or os.path.exists(w.TRIAL))
        self.assertEqual(self.pc.holder(), "present")

    def test_a_trial_whose_clock_stopped_goes_back(self):
        w.main(list(TRIAL_ARGS))
        self.pc.units[w.TIMER] = "inactive"
        w.apply()
        self.assert_back()

    def test_a_clock_that_fails_for_a_second_trial_ends_the_first(self):
        w.main(list(TRIAL_ARGS))

        def fails(c):
            if c[1:3] == ("restart", w.TIMER):
                self.pc.units[w.TIMER] = "failed"
                return True
            return False
        self.pc.fails = fails
        with self.assertRaises(SystemExit):
            w.main(list(TRIAL_ARGS))
        self.assertIn(f"systemctl --no-block restart {w.SERVICE}", self.pc.ran)
        w.apply()
        self.assert_back()

    def test_an_old_expiry_leaves_a_newer_trial(self):
        self.trial()
        w.main(list(TRIAL_ARGS))    # while the first one's way back waits for the lock
        w.main(["back"])
        self.assertEqual((self.word(), self.pc.holder()), (b"cable until confirmed\n", "cable"))

    def test_too_late_to_confirm(self):
        self.trial()
        with self.assertRaises(SystemExit):
            w.main(["confirm"])
        self.assertEqual(self.word(), b"cable until confirmed\n")
        w.main(["back"])
        self.assert_back()

    def test_confirmed_stays(self):
        w.main(list(TRIAL_ARGS))
        w.main(["confirm"])
        self.assertEqual(self.word(), b"cable\n")
        self.clock += w.LIMIT
        w.main(["back"])
        self.assertEqual((self.word(), self.pc.holder()), (b"cable\n", "cable"))
        self.boot()
        self.assertEqual((self.word(), self.pc.holder()), (b"cable\n", "cable"))

    def test_unconfirmed_goes_back_at_the_next_start(self):
        w.main(list(TRIAL_ARGS))
        self.pc.ran.clear()
        self.boot()
        self.assertEqual(self.word(), b"present\n")
        self.assertEqual(self.pc.ran, [], "nothing to undo after a start")

    def test_a_networkd_that_does_not_start_goes_back_by_itself(self):
        for trial in ([], ["--until-confirmed"]):
            with self.subTest(trial):
                self.setUp()
                self.pc.is_networkd_broken = True
                w.main(["cable", *trial])
                w.main(["check"])
                self.assertIn(f"systemctl --no-block restart {w.SERVICE}", self.pc.ran)
                self.assertEqual(self.word(), b"present\n")
                w.apply()
                self.assert_back()

    def test_a_card_with_a_link_that_networkd_does_not_hold(self):
        w.main(["cable"])
        do = self.pc.do
        self.pc.do = lambda c: "2 enp1 ether routable configured\n3 enp2 ether off unmanaged\n" if c[0] == "networkctl" else do(c)
        w.main(["check"])
        self.assertTrue(any("does not hold enp2" in x for x in self.said), self.said)
        self.assertEqual(self.word(), b"present\n")

    def test_a_check_that_finds_all_well_changes_nothing(self):
        w.main(["cable"])
        w.main(["check"])
        self.assertEqual((self.word(), self.pc.holder()), (b"cable\n", "cable"))

    def test_killed_before_any_command(self):
        """Every run of each change, cut off before each of its commands: the
        next run, or the next expiry, ends where it should."""
        for name, before, what, then, want in (
                ("to cable", [], ["cable"], ["apply"], "cable"),
                ("to present", [["cable"]], ["present"], ["apply"], "present"),
                ("a trial", [], list(TRIAL_ARGS), ["back"], "present"),
                ("the way back", [list(TRIAL_ARGS), "late"], ["back"], ["back"], "present"),
                ("a second trial while the first ends", [list(TRIAL_ARGS), "late"], list(TRIAL_ARGS), ["back"], "present"),
                ("confirm", [list(TRIAL_ARGS)], ["confirm"], ["back"], None)):
            k, is_killed = 0, True
            while is_killed:
                k += 1
                with self.subTest(name, command=k):
                    self.setUp()
                    for step in before:
                        if step == "late":
                            self.clock += w.LIMIT
                        else:
                            w.main(step)
                    self.pc.count, self.pc.kill_at = 0, k
                    try:
                        w.main(what)
                    except (Killed, SystemExit):
                        pass
                    # No command of that number: every one has had its turn.
                    is_killed, self.pc.kill_at = self.pc.count >= k, None
                    if then == ["back"]:
                        self.clock += w.LIMIT
                    if os.path.exists(w.WORD) or os.path.exists(w.TRIAL) or os.path.exists(w.TAKEN):
                        self.retried(lambda: w.main(then))
                    self.assertEqual(self.pc.two, [])
                    if want is None:    # confirm: either end, and the word says which
                        self.assertEqual(self.pc.holder(), "cable" if self.word() == b"cable\n" else "present")
                    elif name == "to cable" or name == "to present":
                        said = w.read()[0] if os.path.exists(w.WORD) else "present"
                        self.assertEqual(self.pc.holder(), said, self.pc.ran[-8:])
                    else:
                        self.assertEqual(self.pc.holder(), want, self.pc.ran[-8:])

    def test_each_command_failing_once_on_the_way_back(self):
        self.trial()
        self.pc.count = 0
        w.main(["back"])
        commands = self.pc.ran
        for failing in sorted({x for x in commands}):
            with self.subTest(failing):
                self.setUp()
                self.trial()
                left = [failing]
                self.pc.fails = lambda c: bool(left) and " ".join(c) == left[0] and bool(left.pop())
                self.retried(lambda: w.main(["back"]))
                self.assert_back()

    # ---- The units ----

    def unit(self, name):
        with open(os.path.join(os.path.dirname(PROGRAM), name)) as f:
            return f.read()

    def test_the_units(self):
        self.assertIn(f"\nOnActiveSec={w.LIMIT // 60}min\n", self.unit(w.TIMER))
        for name in (w.SERVICE, w.CHECK, "rouge-network-word-back.service"):
            text = self.unit(name)
            for line in ("StartLimitIntervalSec=0", "Restart=on-failure", "RestartSec=10s"):
                self.assertIn(f"\n{line}\n", text, name)
            limit = int(text.split("\nTimeoutStartSec=")[1].split("min")[0]) * 60
            self.assertGreater(limit, 2 * w.BUDGET, f"{name}: the wait for another run, and its own")
        self.assertIn("\nStartLimitIntervalSec=0\n", self.unit(w.TIMER))
        self.assertIn(f"\nConditionPathExists={'/run/rouge/network-cable'}\n", self.unit("50-rouge-cable-word.conf"))

    def test_refused(self):
        with self.assertRaises(SystemExit):
            w.main(["confirm"])
        for args in ([], ["wifi"], ["present", "--until-confirmed"], ["cable", "now"]):
            with self.assertRaises(SystemExit):
                w.main(args)
        self.is_open = False
        with self.assertRaises(SystemExit):
            w.main(["cable"])
        w.os.geteuid = lambda: 1000
        self.is_open = True
        with self.assertRaises(SystemExit):
            w.main(["cable"])
        self.assertFalse(os.path.exists(w.WORD))


if __name__ == "__main__":
    unittest.main()
