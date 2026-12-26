#!/usr/bin/env python3
"""The parts of os/tests/unit-locks-guest.py that need no machine, over
made-up mountinfo and status texts.  python3 -I os/tests/test_unit_locks.py
"""
import importlib.util
import os
import sys
import tempfile
import unittest

HERE = os.path.dirname(os.path.abspath(__file__))
spec = importlib.util.spec_from_file_location("unit_locks", os.path.join(HERE, "unit-locks-guest.py"))
locks = importlib.util.module_from_spec(spec)
spec.loader.exec_module(locks)


def table(*lines):
    """`id parent dev root point options fstype` a line."""
    out = []
    for line in lines:
        i, parent, dev, root, point, options, fstype = line.split()
        out.append(f"{i} {parent} {dev} {root} {point} {options} shared:1 - {fstype} none rw")
    return locks.Table(locks.parse_mountinfo("\n".join(out)))


HOST = ("1 0 0:1 / / rw btrfs", "2 1 0:2 / /sys rw sysfs", "3 1 0:3 / /tmp rw tmpfs",
        "4 1 0:4 / /run rw tmpfs", "5 2 0:5 / /sys/fs/cgroup rw cgroup2")


def process(lines=HOST, status="", namespaces=None, absent=()):
    ns = {k: f"{k}:[1]" for k in ("net", "ipc", "pid", "user", "cgroup")}
    ns.update(namespaces or {})
    return locks.Process(table(*lines), locks.parse_status(status), ns,
                         lambda path: None if path in absent else path)


ABSENT = ("/var/tmp", "/proc/sys", "/proc/sysrq-trigger")


def compare(unit, lines=HOST, status="", namespaces=None, system=True):
    base = process(absent=ABSENT)
    return locks.compare(unit, process(lines, status, namespaces, ABSENT), base, system)


class Mounts(unittest.TestCase):
    def test_a_mount_over_another_hides_it_and_what_is_below_it(self):
        t = table("1 0 0:1 / / rw btrfs", "2 1 0:2 / /sys rw sysfs", "3 2 0:3 / /sys/kernel/security rw securityfs",
                  "4 2 0:2 / /sys ro sysfs")
        self.assertEqual(t.at("/sys").id, 4)
        self.assertEqual(t.at("/sys/kernel/security").id, 4)
        self.assertEqual(t.below("/sys"), [])

    def test_the_order_of_the_lines_does_not_matter(self):
        t = table("4 2 0:2 / /sys ro sysfs", "2 1 0:2 / /sys rw sysfs", "1 0 0:1 / / rw btrfs")
        self.assertEqual(t.at("/sys/x").id, 4)

    def test_escapes(self):
        self.assertEqual(table("1 0 0:1 / / rw btrfs", r"2 1 0:2 / /a\040b ro tmpfs").at("/a b").id, 2)

    def test_links_are_followed_inside_the_process_root(self):
        with tempfile.TemporaryDirectory() as root:
            os.makedirs(f"{root}/var/roothome")
            os.symlink("/var/roothome", f"{root}/root")
            self.assertEqual(locks.resolve(root, "/root"), "/var/roothome")
            self.assertIsNone(locks.resolve(root, "/nowhere/x"))


class Locks(unittest.TestCase):
    def test_tunables(self):
        unit = {"ProtectKernelTunables": "yes"}
        _, found = compare(unit)
        self.assertEqual(found, {"ProtectKernelTunables:/sys": "/sys is writable"})
        ro = ("1 0 0:1 / / rw btrfs", "2 1 0:2 / /sys ro sysfs", "5 2 0:5 / /sys/fs/cgroup rw cgroup2")
        self.assertEqual(compare(unit, ro)[1], {})
        _, found = compare(unit, ro + ("6 2 0:6 / /sys/kernel/config rw configfs",))
        self.assertEqual(found, {"ProtectKernelTunables:/sys": "/sys/kernel/config is writable"})

    def test_strict_and_what_the_unit_keeps_writable(self):
        unit = {"ProtectSystem": "strict", "ReadWritePaths": "-/etc /run"}
        ro = ("1 0 0:1 / / ro btrfs", "4 1 0:4 / /run rw tmpfs", "8 1 0:1 /etc /etc rw btrfs")
        number, found = compare(unit, ro)
        self.assertEqual(found, {})
        self.assertGreater(number, 0)
        _, found = compare(unit, ro[:2])
        self.assertEqual(set(found), {"ReadWritePaths:/etc"})
        _, found = compare({"ProtectSystem": "strict"}, ("1 0 0:1 / / rw btrfs",))
        self.assertIn("ProtectSystem:/usr", found)

    def test_read_only_and_inaccessible_paths(self):
        unit = {"ReadOnlyPaths": "-/sys", "InaccessiblePaths": "/tmp"}
        _, found = compare(unit)
        self.assertEqual(set(found), {"ReadOnlyPaths:/sys", "InaccessiblePaths:/tmp"})
        _, found = compare(unit, ("1 0 0:1 / / rw btrfs", "2 1 0:2 / /sys ro sysfs",
                                  "3 1 0:4 /systemd/inaccessible/dir /tmp ro tmpfs"))
        self.assertEqual(found, {})

    def test_the_run_folder_and_what_is_writable_in_it(self):
        mounts = ("1 0 0:1 / / ro btrfs", "4 1 0:4 / /run ro tmpfs", "8 4 0:4 /own /run/own rw tmpfs",
                  "9 4 0:9 / /run/user rw tmpfs")
        unit = {"ProtectSystem": "strict", "ReadOnlyPaths": "/run", "RuntimeDirectory": "own"}
        self.assertEqual(compare(unit, mounts)[1], {})
        _, found = compare(dict(unit, RuntimeDirectory="", ProtectHome="yes"), mounts)
        self.assertEqual(found["ReadOnlyPaths:/run"], "/run/own is writable; /run/user is writable")

    def test_private_tmp_and_namespaces(self):
        unit = {"PrivateTmp": "yes", "PrivateNetwork": "yes", "PrivateIPC": "no"}
        _, found = compare(unit)
        self.assertEqual(set(found), {"PrivateTmp", "PrivateNetwork"})
        _, found = compare(unit, HOST + ("7 3 0:9 /t /tmp rw tmpfs",), namespaces={"net": "net:[2]"})
        self.assertEqual(found, {})

    def test_status(self):
        unit = {"NoNewPrivileges": "yes", "CapabilityBoundingSet": "cap_kill", "SystemCallFilter": "read write"}
        good = "NoNewPrivs:\t1\nSeccomp:\t2\nCapBnd:\t0000000000000020\nCapEff:\t0000000000000020\n"
        number, found = compare(unit, status=good)
        self.assertEqual((found, number), ({}, 4))
        bad = "NoNewPrivs:\t0\nSeccomp:\t0\nCapBnd:\t0000000000200020\nCapAmb:\t0000000000000001\n"
        _, found = compare(unit, status=bad)
        self.assertEqual(set(found), {"NoNewPrivileges", "CapabilityBoundingSet", "AmbientCapabilities",
                                      "SystemCallFilter"})
        self.assertIn("sys_admin", found["CapabilityBoundingSet"])

    def test_what_is_not_asked_is_not_compared(self):
        unit = {"ProtectSystem": "no", "PrivateTmp": "no", "SystemCallFilter": "~",
                "RestrictAddressFamilies": "~", "ReadOnlyPaths": ""}
        self.assertEqual(compare(unit), (0, {}))


class Verdict(unittest.TestCase):
    def test_which_services(self):
        names = ["rouge-a.service", "other.service", "rouge-b@1.service"]
        self.assertEqual(locks.chosen(names, [], False), ["rouge-a.service", "rouge-b@1.service"])
        self.assertEqual(locks.chosen(names, [], True), names)
        self.assertEqual(locks.chosen(names, ["other.service"], False), ["other.service"])

    def test_looking_at_too_little(self):
        self.assertFalse(locks.enough(0, 0))
        self.assertFalse(locks.enough(20, 17))
        self.assertTrue(locks.enough(20, 18))


if __name__ == "__main__":
    sys.exit(unittest.main())
