"""rouge-lean (os/files/power-modes/rouge-lean.c) on a made-up /sys, with a
made-up power-profiles-daemon and UPower on a bus of its own. It is compiled
here: gcc, libsystemd's headers, dbus-daemon and python3-gi are needed.

A plain file holds what was written, where the kernel reads a number back as a
name. So the program is compiled with its write() replaced by one that does as
intel_pstate does (KERNEL, below), set by FAKE="balance performance" (the
numbers two names stand for) or FAKE="numbers" (amd_pstate)."""
import os
import shlex
import shutil
import signal
import subprocess
import tempfile
import time
import unittest

from gi.repository import Gio, GLib

SOURCE = os.path.join(os.path.dirname(os.path.realpath(__file__)), "..", "files", "power-modes", "rouge-lean.c")
DAEMON, DAEMON_PATH = "org.freedesktop.UPower.PowerProfiles", "/org/freedesktop/UPower/PowerProfiles"
UPOWER, UPOWER_PATH = "org.freedesktop.UPower", "/org/freedesktop/UPower"
KERNEL = r"""
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <unistd.h>
static ssize_t kernel_write(int fd, const void *value, size_t size) {
    const char *fake = getenv("FAKE"), *name = NULL;
    int balance, performance, n;
    char text[64];
    snprintf(text, sizeof text, "%.*s", (int) size, (const char *) value);
    if (strcmp(fake, "numbers") && sscanf(text, "%d", &n) == 1 && sscanf(fake, "%d %d", &balance, &performance) == 2)
        name = n == balance ? "balance_performance" : n == performance ? "performance" : n == 0 ? "default"
            : n == 255 ? "power" : n == 192 ? "balance_power" : NULL;
    if (!name)
        return write(fd, value, size);
    return write(fd, name, strlen(name)) < 0 ? -1 : (ssize_t) size;
}
#define write kernel_write
"""
# Longer than the program waits before it reads (200 ms).
SETTLED = 0.7


def pump(seconds, until=lambda: False):
    """The made-up services answer only while this runs."""
    end = time.monotonic() + seconds
    while time.monotonic() < end and not until():
        while GLib.MainContext.default().iteration(False):
            pass
        time.sleep(0.005)


class Services:
    """Both names, on one connection each, so that each can leave."""

    def __init__(self, address):
        self.address = address
        self.mode, self.battery = "balanced", False
        # Answers for the next questions about the mode, before `mode`.
        self.modes_first = []
        self.up = {}

    def start(self, name):
        path, prop, value = {
            DAEMON: (DAEMON_PATH, ("ActiveProfile", "s"), lambda: self.modes_first.pop(0) if self.modes_first else self.mode),
            UPOWER: (UPOWER_PATH, ("OnBattery", "b"), lambda: self.battery),
        }[name]
        bus = Gio.DBusConnection.new_for_address_sync(
            self.address, Gio.DBusConnectionFlags.AUTHENTICATION_CLIENT
            | Gio.DBusConnectionFlags.MESSAGE_BUS_CONNECTION, None, None)
        info = Gio.DBusNodeInfo.new_for_xml(
            f'<node><interface name="{name}"><property name="{prop[0]}" type="{prop[1]}" access="read"/>'
            '</interface></node>').interfaces[0]
        bus.register_object(path, info, None, lambda *_: GLib.Variant(prop[1], value()), None)
        bus.call_sync("org.freedesktop.DBus", "/org/freedesktop/DBus", "org.freedesktop.DBus", "RequestName",
                      GLib.Variant("(su)", (name, 0)), None, Gio.DBusCallFlags.NONE, -1, None)
        self.up[name] = (bus, path, prop, value)

    def stop(self, name):
        self.up.pop(name)[0].close_sync(None)

    def changed(self, name):
        bus, path, prop, value = self.up[name]
        bus.emit_signal(None, path, "org.freedesktop.DBus.Properties", "PropertiesChanged",
                        GLib.Variant("(sa{sv}as)", (name, {prop[0]: GLib.Variant(prop[1], value())}, [])))
        bus.flush_sync(None)


class Lean(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.build = tempfile.mkdtemp()
        cls.program = os.path.join(cls.build, "lean")
        flags = shlex.split(subprocess.check_output(["pkg-config", "--cflags", "--libs", "libsystemd"], text=True))
        kernel = os.path.join(cls.build, "kernel.h")
        with open(kernel, "w") as f:
            f.write(KERNEL)
        subprocess.check_call(["gcc", "-O2", "-Wall", "-Werror", "-include", kernel, "-o", cls.program, SOURCE, *flags])

    @classmethod
    def tearDownClass(cls):
        shutil.rmtree(cls.build)

    def setUp(self):
        self.dir = tempfile.mkdtemp()
        self.addCleanup(shutil.rmtree, self.dir)
        daemon = subprocess.Popen(["dbus-daemon", "--session", "--nofork", "--print-address",
                                   f"--address=unix:dir={self.dir}"], stdout=subprocess.PIPE, text=True)
        self.addCleanup(daemon.wait)
        self.addCleanup(daemon.kill)
        self.addCleanup(daemon.stdout.close)
        self.address = daemon.stdout.readline().strip()
        self.services = Services(self.address)
        for n in (0, 1):
            self.put(f"cpufreq/policy{n}/energy_performance_preference", "balance_performance")
        self.put("cpu1/online", "1")
        self.put("cpu2/online", "0")
        self.put("smt/control", "on")
        self.program_run = None

    def put(self, name, text):
        """What a write by the daemon or the kernel looks like."""
        path = os.path.join(self.dir, "cpu", name)
        os.makedirs(os.path.dirname(path), exist_ok=True)
        with open(path, "w") as f:
            f.write(text + "\n")

    def get(self, n):
        with open(os.path.join(self.dir, f"cpu/cpufreq/policy{n}/energy_performance_preference")) as f:
            return f.read().strip()

    def run_program(self, *names, fake="128 0"):
        for name in names or (DAEMON, UPOWER):
            self.services.start(name)
        self.program_run = subprocess.Popen([self.program, os.path.join(self.dir, "cpu")],
                                            env={"DBUS_SYSTEM_BUS_ADDRESS": self.address, "FAKE": fake},
                                            stderr=subprocess.PIPE, text=True)
        self.addCleanup(self.program_run.stderr.close)
        self.addCleanup(self.program_run.wait)
        self.addCleanup(self.program_run.kill)
        pump(SETTLED)

    def stop_program(self):
        self.program_run.send_signal(signal.SIGTERM)
        pump(5, lambda: self.program_run.poll() is not None)
        self.assertEqual(self.program_run.poll(), 0)

    def both(self):
        return [self.get(0), self.get(1)]

    def daemon_writes(self, value, *policies):
        for n in policies or (0, 1):
            self.put(f"cpufreq/policy{n}/energy_performance_preference", value)

    def test_the_number_is_half_of_balance_performance(self):
        # An Arrow Lake's numbers, then the usual ones.
        for fake, balance, half in (("64 16", "64", "32"), ("128 0", "128", "64"), ("102 0", "102", "51")):
            self.daemon_writes("balance_performance")
            self.run_program(fake=fake)
            self.assertEqual(self.both(), [half] * 2, fake)
            self.stop_program()
            self.assertEqual(self.program_run.stderr.read(),
                             f"balance_performance is {balance} here, on mains balanced writes {half}\n")
            self.assertEqual(self.both(), ["balance_performance"] * 2, fake)
            for name in list(self.services.up):
                self.services.stop(name)

    def test_a_driver_that_reads_numbers_back(self):
        self.run_program(fake="numbers")
        pump(5, lambda: self.program_run.poll() is not None)
        self.assertEqual(self.program_run.poll(), 0)
        self.assertIn("nothing to do", self.program_run.stderr.read())
        self.assertEqual(self.both(), ["balance_performance"] * 2)

    def test_a_half_that_reads_back_as_a_name(self):
        # Not told from the daemon's own: nothing is done.
        self.run_program(fake="32 16")
        pump(5, lambda: self.program_run.poll() is not None)
        self.assertEqual(self.program_run.poll(), 0)
        self.assertEqual(self.both(), ["balance_performance"] * 2)

    def test_mains_battery_mains(self):
        self.run_program()
        self.services.battery = True
        self.daemon_writes("balance_power")
        self.services.changed(UPOWER)
        pump(SETTLED)
        self.assertEqual(self.both(), ["balance_power"] * 2)
        self.services.battery = False
        self.daemon_writes("balance_performance")
        self.services.changed(UPOWER)
        pump(SETTLED)
        self.assertEqual(self.both(), ["64"] * 2)

    def test_each_mode(self):
        self.run_program()
        for mode, value in (("power-saver", "power"), ("performance", "performance"),
                            ("balanced", "balance_performance")):
            self.services.mode = mode
            self.daemon_writes(value)
            self.services.changed(DAEMON)
            pump(SETTLED)
            self.assertEqual(self.both(), ["64" if mode == "balanced" else value] * 2, mode)

    def test_the_daemons_values_stay_in_any_other_case(self):
        for mode, battery, value in (("power-saver", False, "power"), ("performance", False, "performance"),
                                     ("balanced", True, "balance_power")):
            self.services = Services(self.address)
            self.services.mode, self.services.battery = mode, battery
            self.daemon_writes(value)
            # One that the daemon does not write in this state is left too.
            self.daemon_writes("balance_performance", 1)
            self.run_program()
            self.services.changed(DAEMON)
            pump(SETTLED)
            self.assertEqual(self.both(), [value, "balance_performance"], mode)
            self.stop_program()
            self.assertEqual(self.both(), [value, "balance_performance"], mode)
            for name in list(self.services.up):
                self.services.stop(name)

    def test_its_number_in_another_state(self):
        # A processor that the daemon does not write, or one left by a kill.
        self.run_program()
        self.services.mode = "power-saver"
        self.daemon_writes("power", 0)
        self.services.changed(DAEMON)
        pump(SETTLED)
        self.assertEqual(self.both(), ["power"] * 2)

    def test_a_start_repairs_a_policy_left_at_any_number(self):
        for mode, want in (("balanced", "64"), ("power-saver", "power")):
            self.services = Services(self.address)
            self.services.mode = mode
            self.daemon_writes("17", 0)
            self.run_program()
            self.assertEqual(self.get(0), want, mode)
            self.stop_program()
            for name in list(self.services.up):
                self.services.stop(name)

    def test_no_daemon_no_upower(self):
        for name in (DAEMON, UPOWER):
            self.services = Services(self.address)
            self.run_program(name)
            self.assertEqual(self.both(), ["balance_performance"] * 2, name)
            self.stop_program()
            self.services.stop(name)

    def test_the_daemon_writes_late(self):
        self.run_program()
        self.services.mode = "power-saver"
        self.daemon_writes("power")
        self.services.changed(DAEMON)
        pump(SETTLED)
        self.services.mode = "balanced"
        self.services.changed(DAEMON)
        pump(SETTLED * 2)
        self.daemon_writes("balance_performance")
        pump(SETTLED)
        self.assertEqual(self.both(), ["64"] * 2)

    def test_the_mode_changes_under_its_write(self):
        self.run_program()
        self.services.mode = "power-saver"
        self.daemon_writes("power")
        pump(SETTLED)
        # The next question is answered from before the change.
        self.services.modes_first = ["balanced"]
        self.daemon_writes("balance_performance")
        pump(SETTLED)
        self.assertEqual(self.both(), ["power"] * 2)

    def test_a_processor_comes_online(self):
        self.run_program()
        self.put("cpufreq/policy2/energy_performance_preference", "balance_performance")
        self.put("cpu2/online", "1")
        pump(SETTLED)
        self.assertEqual(self.get(2), "64")

    def test_after_a_sleep(self):
        self.run_program()
        # A value that changes with no write anybody can see: the file is a
        # link here, and is led elsewhere.
        path = os.path.join(self.dir, "cpu/cpufreq/policy0/energy_performance_preference")
        for name, value in (("before", "64"), ("after", "balance_performance")):
            self.put(name, value)
        os.remove(path)
        os.symlink(os.path.join(self.dir, "cpu/before"), path)
        pump(SETTLED)
        os.remove(path)
        os.symlink(os.path.join(self.dir, "cpu/after"), path)
        pump(SETTLED)
        self.assertEqual(self.get(0), "balance_performance")
        bus = self.services.up[DAEMON][0]
        bus.emit_signal(None, "/org/freedesktop/login1", "org.freedesktop.login1.Manager", "PrepareForSleep",
                        GLib.Variant("(b)", (False,)))
        pump(SETTLED)
        self.assertEqual(self.get(0), "64")

    def test_the_daemon_restarts(self):
        self.run_program()
        self.services.stop(DAEMON)
        pump(SETTLED)
        self.daemon_writes("balance_performance")
        pump(SETTLED)
        self.assertEqual(self.both(), ["balance_performance"] * 2)
        self.services.start(DAEMON)
        pump(SETTLED)
        self.assertEqual(self.both(), ["64"] * 2)

    def test_stopped(self):
        self.run_program()
        self.stop_program()
        self.assertEqual(self.both(), ["balance_performance"] * 2)

    def test_stopped_in_another_mode(self):
        self.run_program()
        # The daemon's own "performance": not ours to take back.
        self.services.mode = "performance"
        self.services.changed(DAEMON)
        self.stop_program()
        self.assertEqual(self.both(), ["performance"] * 2)


if __name__ == "__main__":
    # Newer Pythons warn at each turn of gi's loop.
    unittest.main(warnings="ignore")
