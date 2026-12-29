#!/usr/bin/env python3
"""rouge-network-word against a systemctl of the test's own (T2345): which word
it reads, the order in which the managers let go and take, and every way back.
No machine needed."""
import importlib.machinery
import importlib.util
import os
import sys
import tempfile
import unittest

PROGRAM = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "files", "networkd", "rouge-network-word")
loader = importlib.machinery.SourceFileLoader("network_word", PROGRAM)
spec = importlib.util.spec_from_loader("network_word", loader)
w = importlib.util.module_from_spec(spec)
sys.dont_write_bytecode = True
loader.exec_module(w)


class Word(unittest.TestCase):
    def setUp(self):
        d = tempfile.mkdtemp()
        self.addCleanup(__import__("shutil").rmtree, d)
        w.FOLDER, w.WORD = f"{d}/area/network-word", f"{d}/area/network-word/word"
        w.CABLE, w.NM_CONF = f"{d}/run/network-cable", f"{d}/run/conf.d/nm.conf"
        w.TRIAL, w.LOCK = f"{d}/trial", f"{d}/lock"
        w.ADDITIONS = (f"{d}/addition",)
        self.is_open = True
        w.area_is_open = lambda: self.is_open
        w.say = lambda what: self.said.append(what)
        self.said, self.ran = [], []
        self.active = {"NetworkManager.service"}
        # What was there at each command: the order that keeps one holder.
        self.seen = []

        def run(*command, check=True):
            if command[:2] == ("systemctl", "is-active"):
                return "active\n" if command[2] in self.active else "inactive\n"
            self.ran.append(" ".join(command))
            self.seen.append((" ".join(command), os.path.exists(w.NM_CONF), os.path.exists(w.CABLE)))
            if command == ("systemctl", "restart", "rouge-network-word.service"):
                w.apply()
            return ""
        w.run = run
        w.os.geteuid = lambda: 0

    def put(self, data):
        os.makedirs(w.FOLDER, exist_ok=True)
        with open(w.WORD, "wb") as f:
            f.write(data)

    def holder(self):
        return "cable" if os.path.exists(w.CABLE) else "present"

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
        self.assertEqual(self.ran, [])
        self.assertFalse(os.path.exists(w.WORD))

    def test_own_is_present_and_says_so(self):
        self.put(b"own\n")
        w.apply()
        self.assertEqual(self.holder(), "present")
        self.assertTrue(any("not built yet" in x for x in self.said))

    def test_network_manager_lets_go_before_networkd_takes(self):
        w.main(["cable"])
        reload_at = next(i for i, x in enumerate(self.ran) if x.startswith("nmcli general reload"))
        start_at = next(i for i, x in enumerate(self.ran) if "start systemd-networkd.service" in x)
        self.assertLess(reload_at, start_at)
        self.assertTrue(all(socket in self.ran[start_at] for socket in w.SOCKETS), self.ran[start_at])
        with open(w.NM_CONF) as f:
            self.assertIn("\n[keyfile]\nunmanaged-devices=type:ethernet\n", f.read())
        self.assertEqual(self.seen[reload_at][1:], (True, False))
        self.assertEqual(self.holder(), "cable")

    def test_no_limit_on_starts_keeps_a_change_from_being_carried_out(self):
        for unit in ("rouge-network-word.service", "rouge-network-word-back.service", "rouge-network-word-back.timer"):
            with open(os.path.join(os.path.dirname(PROGRAM), unit)) as f:
                self.assertIn("\nStartLimitIntervalSec=0\n", f.read().partition("\n[Service]")[0].partition("\n[Timer]")[0] + "\n", unit)

    def test_networkd_stops_before_network_manager_takes(self):
        w.main(["cable"])
        open(w.ADDITIONS[0], "w").close()
        self.seen.clear()
        w.main(["present"])
        did = [x for x, *_ in self.seen]
        stop = next(x for x in self.seen if x[0] == "systemctl stop systemd-networkd*")
        self.assertEqual(stop[1:], (True, False), "NetworkManager is still told to stay away, and the sockets will not listen")
        self.assertLess(did.index("systemctl stop systemd-networkd*"), did.index("nmcli general reload conf"))
        self.assertFalse(os.path.exists(w.ADDITIONS[0]) or os.path.exists(w.NM_CONF) or os.path.exists(w.CABLE))

    def test_a_change_that_nobody_confirms_goes_back(self):
        w.main(["cable", "--until-confirmed"])
        self.assertEqual(self.holder(), "cable")
        self.assertIn("systemctl start rouge-network-word-back.timer", self.ran)
        self.assertLess(self.ran.index("systemctl start rouge-network-word-back.timer"), self.ran.index("systemctl restart rouge-network-word.service"))
        w.main(["back"])
        self.assertEqual((w.read(), self.holder()), (("present", False), "present"))

    def test_confirmed_stays(self):
        w.main(["cable", "--until-confirmed"])
        w.main(["confirm"])
        self.assertEqual(w.read(), ("cable", False))
        w.main(["back"])
        self.assertEqual((w.read(), self.holder()), (("cable", False), "cable"))
        os.unlink(w.TRIAL)    # a start
        w.apply()
        self.assertEqual(w.read(), ("cable", False))

    def test_unconfirmed_goes_back_at_the_next_start(self):
        w.main(["cable", "--until-confirmed"])
        for path in (w.TRIAL, w.CABLE, w.NM_CONF):    # /run is new
            os.unlink(path)
        self.ran.clear()
        w.apply()
        self.assertEqual(w.read(), ("present", False))
        self.assertEqual(self.ran, [], "nothing to undo after a start")

    def test_the_way_back_is_on_the_disk_before_anything_changes(self):
        def run(*command, check=True):
            self.assertEqual(w.read(), ("cable", True))
            if command == ("systemctl", "restart", "rouge-network-word.service"):
                raise KeyboardInterrupt    # the power goes
            return ""
        w.run = run
        with self.assertRaises(KeyboardInterrupt):
            w.main(["cable", "--until-confirmed"])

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
