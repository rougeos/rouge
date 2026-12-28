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

    def test_a_part_of_the_kernels_settings_kept_writable(self):
        # wpa_supplicant's unit (os/files/network/50-rouge-wifi.conf).
        here = "/proc/sys/net/ipv4/conf"
        unit = {"ProtectKernelTunables": "yes", "ReadWritePaths": f"-{here}"}
        proc = HOST + ("6 1 0:6 / /proc rw proc",)

        def found(settings, part):
            lines = proc + (f"7 6 0:6 /sys /proc/sys {settings} proc", f"8 7 0:6 /sys/net/ipv4/conf {here} {part} proc", "9 2 0:2 / /sys ro sysfs")
            return set(locks.compare(unit, process(lines, absent=("/proc/sysrq-trigger",)), process(proc), True)[1])
        self.assertEqual(found("ro", "rw"), set())
        self.assertEqual(found("rw", "rw"), {"ProtectKernelTunables:/proc/sys"})
        self.assertEqual(found("ro", "ro"), {f"ReadWritePaths:{here}"})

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

    def test_a_mount_below_a_folder_that_is_out_of_reach(self):
        unit = {"ReadOnlyPaths": "/run", "InaccessiblePaths": "/run/a"}
        run = ("1 0 0:1 / / rw btrfs", "4 1 0:4 / /run ro tmpfs")
        cover, below = "8 4 0:4 /systemd/inaccessible/dir /run/a ro tmpfs", "9 4 0:4 /a/m /run/a/m rw tmpfs"
        self.assertEqual(compare(unit, run + (cover, below))[1], {})
        self.assertEqual(compare(unit, run + (below, cover))[1], {})
        _, found = compare(unit, run + (below,))
        self.assertEqual(found, {"ReadOnlyPaths:/run": "/run/a/m is writable",
                                 "InaccessiblePaths:/run/a": "/run/a is not made inaccessible"})
        # One on the cover itself is within reach.
        over = "9 8 0:9 / /run/a/m rw tmpfs"
        self.assertEqual(compare(unit, run + (cover, over))[1], {"ReadOnlyPaths:/run": "/run/a/m is writable"})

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


class Barred(unittest.TestCase):
    def folder(self, mode, uid=0, gid=0):
        return os.stat_result((0o040000 | mode, 0, 0, 2, uid, gid, 0, 0, 0, 0))

    def barred(self, mode, caps="0", uid=1000, entries=("x",), first=True, uid_map="0 0 4294967295", **folder):
        status = {"Uid": f"{uid} {uid} {uid} {uid}", "Gid": f"{uid} {uid} {uid} {uid}", "CapEff": caps, "CapPrm": caps}
        return locks.barred(status, self.folder(mode, **folder), list(entries), False, first, uid_map)

    def test_no_way_in(self):
        self.assertTrue(self.barred(0o700))
        self.assertFalse(self.barred(0o755))
        self.assertFalse(self.barred(0o1777, entries=()))

    def test_an_empty_folder_that_it_cannot_write(self):
        self.assertTrue(self.barred(0o755, entries=()))

    def test_the_owner_and_capabilities(self):
        self.assertFalse(self.barred(0o700, uid=0))
        self.assertFalse(self.barred(0o500, uid=0, entries=()))
        self.assertFalse(self.barred(0o700, caps="2"))
        self.assertTrue(self.barred(0o700, caps="2", first=False, uid_map="1000 1000 1"))
        self.assertFalse(self.barred(0o700, caps="2", first=False, uid_map="0 0 1"))

    def test_a_writable_mount_that_it_cannot_enter_is_no_difference(self):
        unit = {"ReadOnlyPaths": "/run"}
        lines = ("1 0 0:1 / / rw btrfs", "4 1 0:4 / /run ro tmpfs", "8 4 0:4 /s /run/s rw tmpfs")
        for barred, expected in ((True, {}), (False, {"ReadOnlyPaths:/run": "/run/s is writable"})):
            p = process(lines, absent=ABSENT)
            p.barred = lambda path, barred=barred: barred
            self.assertEqual(locks.compare(unit, p, process(absent=ABSENT), True)[1], expected)

    def test_its_own_memory_pressure_by_the_exact_path(self):
        unit = {"ProtectControlGroups": "yes", "BindReadOnlyPaths": "/sys", "ControlGroup": "/a.service"}
        lines = ("1 0 0:1 / / rw btrfs", "2 1 0:2 / /sys ro sysfs", "5 2 0:5 / /sys/fs/cgroup ro cgroup2",
                 "6 5 0:5 /a /sys/fs/cgroup/a.service/memory.pressure rw cgroup2")
        self.assertEqual(compare(unit, lines)[1], {})
        other = lines + ("7 5 0:5 /b /sys/fs/cgroup/b.service/memory.pressure rw cgroup2",)
        self.assertIn("b.service", compare(unit, other)[1]["BindReadOnlyPaths:/sys"])


class NotYet(unittest.TestCase):
    def test_the_list(self):
        key, other = ("user", "rouge-x.service", "ProtectSystem:/run"), ("user", "rouge-x.service", "PrivateTmp")
        looked = {("user", "rouge-x.service")}
        self.assertEqual(locks.judge({key: "a", other: "b"}, looked, {"rouge-x.service"}), ({other: "b"}, []))
        self.assertEqual(locks.judge({}, looked, {"rouge-x.service"}), ({}, [("user", "rouge-x.service")]))
        self.assertEqual(locks.judge({key: "a"}, looked, set()), ({key: "a"}, []))
        # Empty today: the file is there, and no comment of it is taken for a unit.
        self.assertEqual({n for n in locks.read_names(os.path.join(HERE, "..", "tools", "run-not-yet"))
                          if not n.endswith(".service")}, set())


class Verdict(unittest.TestCase):
    def test_which_services(self):
        names = ["rouge-a.service", "other.service", "rouge-b@1.service", "NetworkManager.service"]
        self.assertEqual(locks.chosen(names, [], False), ["rouge-a.service", "rouge-b@1.service", "NetworkManager.service"])
        self.assertEqual(locks.chosen(names, [], True), names)
        self.assertEqual(locks.chosen(names, ["other.service"], False), ["other.service"])

    def test_looking_at_too_little(self):
        self.assertFalse(locks.enough(0, 0))
        self.assertFalse(locks.enough(20, 17))
        self.assertTrue(locks.enough(20, 18))


if __name__ == "__main__":
    sys.exit(unittest.main())
