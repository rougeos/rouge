#!/usr/bin/env python3
"""rouge-cable-write against a networkd of the test's own (T2345): what it
writes for a card, and everything it refuses. No machine needed."""
import importlib.machinery
import importlib.util
import os
import re
import sys
import tempfile
import unittest

PROGRAM = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "services", "cable-write", "rouge-cable-write")
loader = importlib.machinery.SourceFileLoader("cable_write", PROGRAM)
spec = importlib.util.spec_from_loader("cable_write", loader)
w = importlib.util.module_from_spec(spec)
sys.dont_write_bytecode = True
loader.exec_module(w)

# Every line that may ever be in a file of a slot.
LINE = re.compile(r"|\[Match\]|Name=|Name=[A-Za-z0-9._-]{1,15}|\[DHCPv4\]|\[IPv6AcceptRA\]|\[Route\]|\[RoutingPolicyRule\]"
                  r"|RouteMetric=1[0-7]0(:1[0-7]1:1[0-7]2)?|Hostname=[a-z0-9-]{1,63}|SendHostname=no|Gateway=_(dhcp4|ipv6ra)"
                  r"|Table=(main|1000[1-8])|SuppressPrefixLength=0|Priority=(19|20)00[1-8]|From=[0-9a-f.:]+")


def address(*b):
    return {"Address": list(b)}


def six(text):
    return {"Address": list(__import__("ipaddress").ip_address(text).packed)}


class Cable(unittest.TestCase):
    def setUp(self):
        d = tempfile.mkdtemp()
        w.FOLDERS, w.TIMES = d, f"{d}/times.json"
        for n in w.SLOTS:
            os.mkdir(f"{d}/50-rouge-cable-{n}.network.d")
        self.now = 1000.0
        w.time.CLOCK_BOOTTIME = getattr(w.time, "CLOCK_BOOTTIME", 7)    # not on a Mac
        w.time.clock_gettime = lambda _: self.now
        w.socket.gethostname = lambda: "rouge-1234"
        self.links = {2: {"Name": "enp1s0", "Type": "ether", "Addresses": [address(10, 0, 0, 5), six("fd00::5"), six("fe80::1")]},
                      3: {"Name": "enp2s0", "Type": "ether", "Addresses": []},
                      4: {"Name": "wlan0", "Type": "wlan"}, 5: {"Name": "br0", "Type": "ether", "Kind": "bridge"}}
        self.said = []

        def networkd(*call):
            if call[0] == "ListLinks":
                return [[[n, x["Name"], "/"] for n, x in self.links.items()]]
            if call[0] == "DescribeLink":
                return [__import__("json").dumps(self.links[int(call[2])])]
            self.said.append(" ".join(call))
            return []
        w.networkd = networkd

    def ask(self, line):
        try:
            w.request(line, w.Times())
            return "ok"
        except w.No as e:
            return f"no {e}"

    def later(self, seconds=61):
        self.now += seconds

    def test_a_card_gets_its_slot(self):
        self.assertEqual(self.ask("give 2 1"), "ok")
        text = w.read(1)
        self.assertEqual(self.said, ["Reload"])
        for line in text.split("\n"):
            self.assertTrue(LINE.fullmatch(line), line)
        self.assertIn("From=10.0.0.5\nTable=main\nSuppressPrefixLength=0\nPriority=19001", text)
        self.assertIn("From=fd00::5\nTable=10001\nPriority=20001", text)
        self.assertNotIn("fe80", text)
        self.assertEqual(text.count("[Route]\n"), 2)

    def test_the_same_again_writes_and_reads_nothing(self):
        self.ask("give 2 1")
        self.assertEqual(self.ask("give 2 1"), "ok")
        self.assertEqual(self.said, ["Reload"])
        self.assertEqual(self.ask("again 2"), "no too soon")
        self.later(3)
        self.assertEqual(self.ask("again 2"), "ok")
        self.assertEqual(self.said, ["Reload", "Reload"])

    def test_no_address_no_rule(self):
        self.ask("give 3 2")
        self.assertNotIn("RoutingPolicyRule", w.read(2))

    def test_an_address_of_two_links_gets_no_rule(self):
        self.links[4]["Addresses"] = [address(10, 0, 0, 5)]
        self.ask("give 2 1")
        self.assertNotIn("10.0.0.5", w.read(1))
        self.assertIn("From=fd00::5", w.read(1))

    def test_addresses_left_out_and_at_most_sixteen(self):
        bad = [address(127, 0, 0, 1), address(169, 254, 1, 1), address(224, 0, 0, 1), address(0, 0, 0, 0), address(255, 255, 255, 255),
               six("::ffff:10.0.0.9"), six("ff02::1"), {"Address": [1, 2, 3]}, {}]
        self.links[2]["Addresses"] = bad + [address(10, 0, 1, n) for n in range(40)]
        self.ask("give 2 1")
        self.assertEqual(w.read(1).count("From="), 2 * 16)
        for line in w.read(1).split("\n"):
            self.assertTrue(LINE.fullmatch(line), line)

    def test_names_of_cards_and_of_the_computer(self):
        for name in ("a*", "en p", "!eth0", "x\nDHCPServer=yes", "a\\", "", "a" * 16):
            self.links[2]["Name"] = name
            self.assertEqual(self.ask("give 2 1"), "no a name that cannot be written", name)
        for computer, lines in (("trial.example", "Hostname=trial\n"), ("Trial.example", "Hostname=trial\n"), ("localhost.example", "SendHostname=no\n"),
                                ("-a.example", ""), ("a\nNTP=1.2.3.4.x", ""), ("plain", ""), ("a\\.b", "")):
            self.assertEqual(w.first_part(computer), lines, computer)

    def test_only_wired_cards(self):
        for n in (4, 5):
            self.assertEqual(self.ask(f"give {n} 1"), "no not a wired card")
        self.assertIsNone(w.read(1))

    def test_one_slot_a_card_and_one_card_a_slot(self):
        self.ask("give 2 1")
        self.later()
        self.assertEqual(self.ask("give 3 1"), "no the slot has another card")
        self.assertEqual(self.ask("give 2 2"), "no the card has another slot")

    def test_a_card_changes_its_slot_once_a_minute(self):
        self.ask("give 2 1")
        self.later(3)
        self.assertEqual(self.ask("free 1"), "ok")
        self.later(3)
        self.assertEqual(self.ask("give 2 2"), "no too soon")
        self.assertIsNone(w.read(2))
        self.later()
        self.assertEqual(self.ask("give 2 2"), "ok")

    def test_one_card_does_not_use_up_the_budget_of_another(self):
        self.ask("give 2 1")
        self.assertEqual(self.ask("give 3 2"), "ok")

    def test_start_over_once_a_minute_and_only_with_a_slot(self):
        self.assertEqual(self.ask("start-over 2"), "no the card has no slot")
        self.ask("give 2 1")
        self.assertEqual(self.ask("start-over 2"), "ok")
        self.later(30)
        self.assertEqual(self.ask("start-over 2"), "no too soon")
        self.later(31)
        self.assertEqual(self.ask("start-over 2"), "ok")
        self.assertEqual(self.said.count("ReconfigureLink i 2"), 2)

    def test_what_is_no_request(self):
        for line in ("", "give", "give 2", "give 2 9", "give 2 0", "give -2 1", "give 2 1 1", "give  2 1", "again x", "free 9", "Reload", "give 2 1\nfree 1",
                     "start-over 2;3", "give 99999999 1"):
            self.assertEqual(self.ask(line), "no not a request", repr(line))
        self.assertEqual(self.said, [])


if __name__ == "__main__":
    unittest.main()
