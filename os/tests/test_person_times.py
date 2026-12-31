#!/usr/bin/env python3
"""Tests of person_times.py (task T1136): a slow start, sign-in, sign-out,
restart or shut-down fails, and so does a shut-down that hangs. Run with
`python3 -m unittest test_person_times` in os/tests; nothing here starts a
machine."""
import importlib.util
import json
import os
import shutil
import socket
import sys
import tempfile
import threading
import time
import unittest

sys.dont_write_bytecode = True
HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import person_times as P  # noqa: E402

# Lines as the test machines' consoles give them.
FIRMWARE = 'BdsDxe: loading Boot0001 "UEFI Misc Device" from PciRoot(0x0)/Pci(0x3,0x0)\r\n'
KERNEL = "[    0.000000] Linux version 7.4.0 (rouge@buildbox) (gcc (GCC) 16.2.0) #1 SMP\r\n"
CPU = "[    0.123000] smpboot: CPU0: AMD EPYC 7763 64-Core Processor (family: 0x19, model: 0x1, stepping: 0x1)\r\n"
LOGIN = "rouge login: root (automatic login)\r\n"
PRODUCT_LOGIN = "rouge login: "
AREA = "[    6.258819] machine-area[597]: rouge-machine-area: first boot: creating the machine area (128M, LUKS2, btrfs)\r\n"
ACCOUNT = "[   12.025104] rouge-dev[798]: rouge-dev: test account dev made\r\n"
DOWN = "[   22.110824] reboot: Restarting system\r\n"
OFF = "[   14.502901] reboot: Power down\r\n"


class Fresh(unittest.TestCase):
    def setUp(self):
        self.drop()
        self.addCleanup(self.drop)

    def drop(self):
        for kept in (P.RECORDS, P.FAULTS, P.TIMES):
            kept.clear()
        P.SEEN["machines"] = 0

    def machine(self, at=0):
        P.SEEN["machines"] += 1
        return P.Machine("X", at)

    def say(self, m, at, *lines):
        m.feed("".join(lines).encode(), at)

    def booted(self, at=16):
        m = self.machine()
        self.say(m, 1, FIRMWARE)
        self.say(m, at - 7, KERNEL, CPU)
        self.say(m, at, LOGIN)
        return m

    def times(self):
        return [(r["op"], r["seconds"]) for r in P.RECORDS if not r.get("out")]


class Console(Fresh):
    def test_a_start_is_timed_from_power_on_and_from_the_kernel(self):
        self.booted()
        self.assertEqual(self.times(), [(P.START, 16), (P.OUR_START, 7)])
        self.assertEqual(P.RECORDS[0]["part"], "AMD EPYC 7763 64-Core Processor")

    def test_a_login_prompt_without_its_end_of_line_is_a_start_too(self):
        m = self.machine()
        self.say(m, 9, KERNEL)
        self.say(m, 17, PRODUCT_LOGIN)
        self.say(m, 40, "\r\n")
        self.assertEqual(self.times(), [(P.START, 17), (P.OUR_START, 8)])
        m.stopped(True, "", 41)
        self.assertEqual(P.FAULTS, [])  # no shell: nothing could order a shut-down

    def test_a_line_read_in_two_pieces(self):
        m = self.machine()
        self.say(m, 9, KERNEL[:20])
        self.say(m, 10, KERNEL[20:], LOGIN[:9])
        self.say(m, 12, LOGIN[9:])
        self.assertEqual(self.times(), [(P.START, 12), (P.OUR_START, 2)])

    def test_a_restart_is_its_shut_down_and_the_way_to_the_login(self):
        m = self.booted()
        m.ordered("restart", 100)
        self.say(m, 103, DOWN)
        self.say(m, 104, FIRMWARE)
        self.say(m, 110, KERNEL)
        self.say(m, 118, LOGIN)
        self.assertEqual(self.times()[2:], [(P.SHUTDOWN, 3), (P.OUR_START, 8), (P.RESTART, 18)])
        self.assertEqual(m.boots, 2)

    def test_a_restart_a_script_in_the_guest_orders(self):
        m = self.booted()
        self.say(m, 100, "person-times: order restart\r\n")
        self.say(m, 106, DOWN)
        self.assertEqual(self.times()[2:], [(P.SHUTDOWN, 6)])

    def test_a_shut_down(self):
        m = self.booted()
        m.ordered("off", 100)
        self.say(m, 102, OFF)
        m.stopped(False, "", 103)
        self.assertEqual(self.times()[2:], [(P.SHUTDOWN, 2)])
        self.assertEqual(P.FAULTS, [])

    def test_a_shut_down_with_no_word_on_the_console_ends_with_qemu(self):
        m = self.booted()
        m.ordered("off", 100)
        m.feed(b"", 104)
        m.stopped(False, "", 130)
        self.assertEqual(self.times()[2:], [(P.SHUTDOWN, 4)])

    def test_a_reset_with_no_word_before_it_starts_a_new_boot(self):
        m = self.booted()
        self.say(m, 50, FIRMWARE)
        self.say(m, 55, KERNEL)
        self.say(m, 61, LOGIN)
        self.assertEqual(self.times()[2:], [(P.OUR_START, 6)])

    def test_a_kernel_line_a_test_prints_later_is_not_a_boot(self):
        m = self.booted()
        self.say(m, 50, KERNEL, LOGIN)
        self.assertEqual(len(self.times()), 2)
        self.assertEqual(m.boots, 1)

    def test_a_start_the_test_made_slow_is_shown_and_not_judged(self):
        m = self.booted(at=56)

        class V:
            person = m
        P.slow(V, "the check is made to hang")
        self.assertEqual(self.times(), [])
        bad, lines, _ = P.judge()
        self.assertEqual(bad, [])
        self.assertIn("1 the check is made to hang", "\n".join(lines))


class FirstStarts(Fresh):
    def started(self, *made, after=20, m=None, at=0):
        """A boot that says `made` and reaches its login `after` s past the
        kernel's first line."""
        m = m or self.machine()
        self.say(m, at + 1, FIRMWARE)
        self.say(m, at + 9, KERNEL, CPU)
        self.say(m, at + 9, *made)
        self.say(m, at + 9 + after, LOGIN)
        return m

    def test_the_start_that_makes_the_area_and_the_account_is_a_first_start(self):
        self.started(AREA, ACCOUNT)
        self.assertEqual(self.times()[1], (P.FIRST_START, 20))
        bad, lines, _ = P.judge()
        self.assertEqual(bad, [])
        self.assertIn(P.FIRST_START, "\n".join(lines))

    def test_a_start_that_makes_the_account_after_one_cut_short_is_a_first_start(self):
        self.started(ACCOUNT)
        self.assertEqual(self.times()[1], (P.FIRST_START, 20))
        self.assertEqual(P.judge()[0], [])

    def test_the_same_time_in_any_other_start_is_red(self):
        for made in ((), (AREA,)):
            with self.subTest(made=made):
                self.drop()
                self.started(*made)
                self.assertEqual(self.times()[1], (P.OUR_START, 20))
                self.assertIn("start, from the kernel's first line of X: 20.0 s, over its limit of 18 s", P.judge()[0][0])

    def test_the_next_boot_of_the_same_machine_is_not_a_first_start(self):
        m = self.started(AREA, ACCOUNT)
        m.ordered("restart", 40)
        self.say(m, 41, DOWN)
        self.started(m=m, at=41)
        self.assertEqual([op for op, _ in self.times()].count(P.FIRST_START), 1)
        self.assertIn((P.OUR_START, 20), self.times())

    def test_an_account_made_after_the_login_does_not_make_a_first_start(self):
        m = self.started(AREA)
        self.say(m, 60, ACCOUNT)
        self.assertEqual(self.times()[1][0], P.OUR_START)

    def test_a_first_start_has_a_limit_too(self):
        self.started(AREA, ACCOUNT, after=29)
        self.assertIn("first start", " ".join(P.judge()[0]))


class Hangs(Fresh):
    def test_a_shut_down_that_hangs(self):
        m = self.booted()
        m.ordered("off", 100)
        m.stopped(True, "A stop job is running\r\n", 220)
        self.assertIn("a shut-down was ordered 120 s ago and the machine did not stop", P.FAULTS[0])
        self.assertIn("A stop job is running", P.FAULTS[0])

    def test_a_restart_that_hangs_in_the_shut_down_or_after_it(self):
        for down in (False, True):
            with self.subTest(down=down):
                self.drop()
                m = self.booted()
                m.ordered("restart", 100)
                if down:
                    self.say(m, 103, DOWN)
                m.stopped(True, "", 700)
                self.assertIn("did not come back to a login", P.FAULTS[0])

    def test_a_machine_still_on_its_way_is_asked_what_it_waits_for(self):
        m = self.booted()
        m.ordered("off", 100)
        self.assertIsNone(m.overdue(129))
        self.assertEqual(m.overdue(131), 31)
        self.assertIsNone(m.overdue(150))
        self.assertEqual(m.overdue(201), 101)
        self.assertIsNone(m.overdue(900))
        m.stopped(True, "", 220)
        self.assertIn("asked at 31 and 101 s", P.FAULTS[0])

    def test_a_machine_that_went_down_is_not_asked(self):
        m = self.booted()
        m.ordered("restart", 100)
        self.say(m, 103, DOWN)
        self.assertIsNone(m.overdue(900))

    def test_a_forced_end_with_no_order_and_no_reason(self):
        m = self.booted()
        m.stopped(True, LOGIN, 30)
        self.assertIn("no shut-down ordered", P.FAULTS[0])

    def test_a_forced_end_with_a_reason(self):
        m = self.booted()

        class V:
            person = m
        P.cut(V, "the disk is thrown away")
        m.stopped(True, LOGIN, 30)
        self.assertEqual(P.FAULTS, [])

    def test_an_order_cut_on_purpose_is_not_judged(self):
        m = self.booted()

        class V:
            person = m
        m.ordered("restart", 100)
        P.cut(V, "a reset during the finalize")
        self.say(m, 101, FIRMWARE, KERNEL)
        self.say(m, 150, LOGIN)
        self.assertEqual([op for op, _ in self.times()], [P.START, P.OUR_START, P.OUR_START])

    def test_a_prompt_with_a_line_of_the_kernels_in_its_middle_is_timed_all_the_same(self):
        m = self.machine()
        self.say(m, 3, FIRMWARE, KERNEL)
        self.say(m, 15, "host-3d1e logi[    8.374343] clocksource: Watchdog remote CPU 3 read timed out\n", "n: root (automatic login)\n")
        self.assertEqual([op for op, _ in self.times()], [P.START, P.OUR_START])
        m.ordered("off", 20)
        m.feed(b"", 21)
        m.stopped(False, "n: root (automatic login)", 21)
        self.assertEqual(P.FAULTS, [])

    def test_a_prompt_split_twice_is_timed_too(self):
        m = self.machine()
        self.say(m, 3, FIRMWARE, KERNEL)
        self.say(m, 15, "rouge-c1f4 logi[   11.937774] BTRFS info (device dm-1): enabling free space tree\n",
                 "n: root (automat[   11.937777] BTRFS info (device dm-1): use zstd compression, level 1\n", "ic login)\n")
        self.assertEqual([op for op, _ in self.times()], [P.START, P.OUR_START])

    def test_a_login_that_was_not_timed(self):
        m = self.machine()
        m.stopped(True, LOGIN, 30)
        self.assertIn("a login that was not timed", P.FAULTS[0])


class Tapped(Fresh):
    def test_an_error_in_the_timing_keeps_the_console_and_is_said_once(self):
        ours, guest = socket.socketpair()
        self.addCleanup(ours.close)
        self.addCleanup(guest.close)
        m = self.machine()

        def broken(data, now):
            raise ValueError("a line nobody expected")
        m.feed = broken
        tap = P.Tap(ours, m)
        for said in (b"one\n", b"two\n"):
            guest.sendall(said)
            self.assertEqual(tap.recv(64), said)
        guest.close()
        self.assertEqual(tap.recv(64), b"")
        self.assertEqual(len(P.FAULTS), 1)
        self.assertIn("a line nobody expected", P.FAULTS[0])
        self.assertIn(P.FAULTS[0], P.judge()[0])


class Judged(Fresh):
    def test_each_wait_over_its_limit_fails(self):
        for (kind, condition), (limit, why) in P.LIMITS.items():
            with self.subTest(kind):
                self.assertTrue(why)
                if limit > 10:
                    self.assertIn(kind, (P.START, P.OUR_START, P.FIRST_START, P.RESTART))
                self.drop()
                m = self.machine()
                m.add(kind, limit - 0.1)
                self.assertEqual(P.judge()[0], [])
                P.SEEN["machines"] = 1
                m.add(kind, limit + 0.1)
                bad = P.judge()[0]
                self.assertEqual(len(bad), 1)
                self.assertIn(f"over its limit of {limit} s", bad[0])

    def test_a_slow_start_says_where_it_stood_still(self):
        m = self.machine()
        self.say(m, 3, FIRMWARE)
        self.say(m, 4, KERNEL)
        self.say(m, 9.5, "\x1b[0;32m[    5.8] systemd[1]: attached\x1b[0m\r\n")
        self.say(m, 17.6, "\r\n", "[   13.9] systemd[1]: Stopped Switch Root.\r\n")
        self.say(m, 40, LOGIN)
        start, ours = P.judge()[0]
        self.assertIn('3.0 s between "power on" and "BdsDxe', start)
        self.assertNotIn("power on", ours)
        self.assertIn('8.1 s between "[    5.8] systemd[1]: attached" and "[   13.9] systemd[1]: Stopped Switch Root."', ours)
        self.assertNotIn("\x1b", start + ours)

    def test_a_slow_start_that_never_stood_still_says_so(self):
        m = self.machine()
        for t in range(0, 80):
            self.say(m, t / 2, KERNEL if t == 2 else "a line\r\n")
        self.say(m, 40, LOGIN)
        self.assertIn("the console said nothing for no 1 s together", P.judge()[0][1])

    def test_a_slow_start_says_what_the_disk_did(self):
        with tempfile.TemporaryDirectory() as d:
            self.addCleanup(setattr, P, "DISK", None)
            P.disk(d)
            while not P.DISK.seen():
                time.sleep(0.01)
            self.machine().add(P.OUR_START, 100)
            passed, evidence = P.report(d)
        self.assertFalse(passed)
        self.assertIn("small writes to the disk in those seconds", evidence.splitlines()[0])
        self.assertTrue(P.DISK.over.is_set())

    def test_the_times_file_holds_the_machines_speed(self):
        host = {"before": 0.4, "after": 0.5, "steal": None}
        with tempfile.TemporaryDirectory() as d:
            self.machine().add(P.SHUTDOWN, 100)
            passed, evidence = P.report(d, host)
            with open(os.path.join(d, "person-times.json")) as f:
                self.assertEqual(json.load(f)[0]["host"], host)
        self.assertFalse(passed)
        self.assertIn("over its limit of 10 s", evidence.splitlines()[0])
        self.assertIn(P.request_times.speed(host), evidence.splitlines()[0])

    def test_a_job_that_saw_no_machine_fails(self):
        self.assertEqual(P.judge()[0], ["no machine was seen: nothing was timed"])

    def test_a_job_whose_machines_must_not_log_in_passes(self):
        m = self.machine()
        self.say(m, 5, FIRMWARE, "BdsDxe: failed to load Boot0001: Access Denied\r\n")
        m.stopped(True, "", 30)
        self.assertEqual(P.judge()[0], [])

    def test_the_times_of_all_parts_are_written(self):
        with tempfile.TemporaryDirectory() as d:
            self.machine().add(P.START, 1)
            P.report(d)
            P.SEEN["machines"] = 1
            self.machine().add(P.START, 2)
            passed, evidence = P.report(d)
            with open(os.path.join(d, "person-times.json")) as f:
                self.assertEqual(f.read().count('"op"'), 2)
        self.assertTrue(passed)
        self.assertIn("read every 0.2 s", evidence)


def picture(colour, bar=None, band=None, middle=None, w=200, h=800):
    """A screen of one colour; `bar` (the menu bar's rows), `band` (under it)
    and `middle`: another one there."""
    px = bytearray(bytes(colour) * (w * h))
    for other, rows, columns in ((bar, range(0, 28), range(w)), (band, range(40, 120), range(w)),
                                 (middle, range(240, 560), range(60, 140))):
        if other:
            for y in rows:
                for x in columns:
                    px[(y * w + x) * 3:(y * w + x) * 3 + 3] = bytes(other)
    return w, h, bytes(px)


CONSOLE = picture((0, 0, 0))
# As the session draws it: the menu bar is black, as the console is.
DESKTOP = picture((80, 90, 100), bar=(0, 0, 0))


class Screen(Fresh):
    def test_both_areas_must_be_another_picture(self):
        self.assertTrue(P.changed(CONSOLE, DESKTOP))
        self.assertTrue(P.changed(DESKTOP, CONSOLE))
        self.assertFalse(P.changed(CONSOLE, CONSOLE))
        self.assertFalse(P.changed(CONSOLE, picture((0, 0, 0), band=(220, 220, 220))))
        self.assertFalse(P.changed(CONSOLE, picture((0, 0, 0), middle=(220, 220, 220))))

    def timed(self, pictures, done_at):
        """until_screen_changes over `pictures`, one a reading of the screen,
        with a command that ends at the reading `done_at`."""
        now = [0.0]
        shown = list(pictures)
        machine = self.machine()
        folder = tempfile.mkdtemp()
        self.addCleanup(shutil.rmtree, folder)
        self.kept = folder

        class V:
            person = machine
            log_path = os.path.join(folder, "serial-X.log")

            def mark(self):
                return 0

            def send(self, s):
                pass

            def wait(self, pattern, timeout, since=0):
                if now[0] >= done_at:
                    return pattern, __import__("re").search(pattern, "person-times: ended 0\n")
                return None, None

        rc = P.until_screen_changes(V(), "qmp", "true", P.SIGNIN, clock=lambda: now[0],
                                    grab=lambda q, f: shown.pop(0) if len(shown) > 1 else shown[0],
                                    pause=lambda s: now.__setitem__(0, round(now[0] + s, 3)))
        return rc, self.times()

    def test_the_first_of_two_pictures_in_a_row_ends_the_wait(self):
        rc, times = self.timed([CONSOLE, CONSOLE, DESKTOP, CONSOLE, DESKTOP, DESKTOP], done_at=0)
        self.assertEqual((rc, times), (0, [(P.SIGNIN, 0.6)]))

    def test_the_command_has_to_have_ended(self):
        rc, times = self.timed([CONSOLE, DESKTOP], done_at=3.0)
        self.assertEqual((rc, times), (0, [(P.SIGNIN, 3.0)]))

    def test_a_wait_within_its_limit_keeps_no_picture(self):
        self.timed([CONSOLE, DESKTOP], done_at=0)
        self.assertEqual(os.listdir(self.kept), [])

    def test_a_wait_over_its_limit_keeps_the_screen_before_and_at_the_limit(self):
        self.timed([CONSOLE, DESKTOP], done_at=P.LIMITS[(P.SIGNIN, "")][0] + 1)
        self.assertEqual(sorted(os.listdir(self.kept)),
                         ["X-sign-in-to-the-desktop-before.png", "X-sign-in-to-the-desktop-over-limit.png"])
        with open(os.path.join(self.kept, "X-sign-in-to-the-desktop-before.png"), "rb") as f:
            self.assertEqual(f.read(8), b"\x89PNG\r\n\x1a\n")

    def test_a_screen_that_never_changes_keeps_the_last_picture_too(self):
        self.timed([CONSOLE], done_at=0)
        self.assertIn("X-sign-in-to-the-desktop-given-up.png", os.listdir(self.kept))

    def test_a_screen_that_never_changes(self):
        rc, times = self.timed([CONSOLE], done_at=0)
        self.assertEqual(rc, 0)
        self.assertGreater(times[0][1], P.SCREEN_WAIT)
        self.assertIn("the screen did not change", P.FAULTS[0])


def vmtest_of_our_own(made):
    """vmtest.py loaded apart, its machine a pair of sockets instead of QEMU. `made`: their guest ends."""
    spec = importlib.util.spec_from_file_location("vmtest_for_person_times",
                                                  os.path.join(HERE, "..", "tools", "vmtest.py"))
    vmtest = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(vmtest)

    class Process:
        ended = None

        def poll(self):
            return self.ended

        def send_signal(self, s):
            self.ended = -s

        def wait(self, timeout=None):
            return self.ended

        def kill(self):
            self.ended = -9

    def start(self):
        self.sock, self.guest = socket.socketpair()
        made.append(self.guest)
        self.proc, self.logf = Process(), open(self.log_path, "ab")
        threading.Thread(target=self._reader, daemon=True).start()
        return self

    vmtest.VM.start = start
    P.install(vmtest)
    return vmtest


class Installed(Fresh):
    def setUp(self):
        super().setUp()
        guests = []
        self.vmtest = vmtest_of_our_own(guests)
        self.addCleanup(lambda: [g.close() for g in guests])
        d = tempfile.TemporaryDirectory()
        self.addCleanup(d.cleanup)
        self.log = os.path.join(d.name, "serial-B0.log")

    def vm(self):
        return self.vmtest.VM("disk", self.log, vars_file="v", code="c")

    def until(self, what):
        end = time.time() + 5
        while not what():
            self.assertLess(time.time(), end)
            time.sleep(0.01)

    def login(self, v):
        v.guest.sendall((KERNEL + LOGIN).encode())
        self.until(lambda: v.person.shell)

    def test_a_machine_is_timed_without_a_test_doing_anything(self):
        with self.vm() as v:
            self.login(v)
            v.send("\nsystemctl poweroff\n")
            v.guest.sendall(OFF.encode())
            self.until(lambda: len(P.RECORDS) == 3)
            v.proc.ended = 0
        self.assertEqual([(r["user"], r["op"]) for r in P.RECORDS], [("B0", P.START), ("B0", P.OUR_START), ("B0", P.SHUTDOWN)])
        self.assertEqual(P.judge()[0], [])

    def test_poweroff_of_a_machine_that_does_not_stop_fails(self):
        v = self.vm().start()
        self.until(lambda: hasattr(v, "person"))
        self.login(v)
        v.poweroff(timeout=0.1)
        self.assertIn("did not stop", P.FAULTS[0])

    def test_leaving_the_machine_on_fails(self):
        with self.vm() as v:
            self.login(v)
        self.assertIn("no shut-down ordered", P.FAULTS[0])

    def test_an_order_over_ssh(self):
        with self.vm() as v:
            v.guest.sendall(PRODUCT_LOGIN.encode())
            self.until(lambda: P.RECORDS)
            P.order(v, "off")
        self.assertIn("did not stop", P.FAULTS[0])

    def test_a_test_that_fails_with_an_error_is_not_judged_again(self):
        with self.assertRaises(ValueError):
            with self.vm() as v:
                self.login(v)
                raise ValueError("the test")
        v = self.vm().start()
        self.until(lambda: hasattr(v, "person"))
        self.login(v)
        try:
            raise ValueError("the test")
        except ValueError:
            v.stop()
        self.assertEqual(P.FAULTS, [])

    def test_a_power_cut_says_so_itself(self):
        v = self.vm().start()
        self.until(lambda: hasattr(v, "person"))
        self.login(v)
        v.power_cut()
        self.assertEqual(P.FAULTS, [])


if __name__ == "__main__":
    unittest.main()
