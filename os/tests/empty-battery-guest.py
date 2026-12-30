#!/usr/bin/env python3
"""Integrity test EB1, inside the machine: the empty battery (spec 22, P6;
os/services/idle-guard). Runs as a unit of its own, as root.

The kernel has no test battery (CONFIG_TEST_POWER is off), so a made-up tree
in the kernel's shape is mounted over /sys/class/power_supply, the lid is an
input device of this script's own, and the suspend is a stand-in that changes
the battery as a sleep would. logind, its inhibitors, the guard's unit and its
alarm are the image's own.

    empty-battery-guest.py          the steps; writes /run/eb1/result, one
                                    `name=ok|fail` a line, and at the end
                                    empties the battery: the machine turns off
    empty-battery-guest.py lid      be the lid, as /run/eb1/lid says, until killed
    empty-battery-guest.py asleep   the stand-in suspend
"""
import fcntl
import glob
import json
import os
import struct
import subprocess
import sys
import time

DIR = "/run/eb1"
SUPPLIES = "/sys/class/power_supply"
LID = f"{DIR}/lid"
WOKE_BY = "/run/rouge/sleep/woke-by"
SUCCESS = "/sys/power/suspend_stats/success"
SELF = os.path.abspath(__file__)


def write(path, text):
    with open(path, "w") as f:
        f.write(text)


def supply(name, **files):
    os.makedirs(f"{SUPPLIES}/{name}", exist_ok=True)
    for file, value in files.items():
        write(f"{SUPPLIES}/{name}/{file}", f"{value}\n")


def battery(percent):
    supply("BAT0", type="Battery", present=1, status="Discharging", capacity=percent,
           energy_full=50000000, energy_now=500000 * percent, power_now=1000000)


def lid():
    """An input device with a lid switch, as logind looks for one."""
    fd = os.open("/dev/uinput", os.O_WRONLY)
    fcntl.ioctl(fd, 0x40045564, 5)  # UI_SET_EVBIT EV_SW
    fcntl.ioctl(fd, 0x4004556D, 0)  # UI_SET_SWBIT SW_LID
    fcntl.ioctl(fd, 0x405C5503, struct.pack("<HHHH80sI", 6, 1, 1, 1, b"EB1 lid", 0))  # UI_DEV_SETUP
    fcntl.ioctl(fd, 0x5501)  # UI_DEV_CREATE
    said = 0
    while True:
        closed = 1 if os.path.exists(LID) else 0
        if closed != said:
            os.write(fd, struct.pack("<qqHHi", 0, 0, 5, 0, closed) + struct.pack("<qqHHi", 0, 0, 0, 0, 0))
            said = closed
        time.sleep(0.2)


def uptime():
    with open("/proc/uptime") as f:
        return float(f.read().split()[0])


def asleep():
    with open(f"{DIR}/seen", "a") as f:
        f.write("woke-by\n" if os.path.exists(WOKE_BY) else "none\n")
    with open(f"{DIR}/during") as f:
        during = json.load(f)
    with open(f"{DIR}/alarms", "a") as f:
        f.write(f"{len(alarms())}\n")
    # The clock ends this sleep: the alarm's time, as the guard says it, is
    # now; or some seconds off, and the wake is somebody's.
    early = during.pop("early", False)
    if during.pop("clock", False) or early:
        write("/run/rouge/sleep/alarm", f"{int(uptime()) + (10 if early else 2)}\n")
        write(f"{DIR}/during", json.dumps(during))
    time.sleep(3)
    with open(SUCCESS) as f:
        count = int(f.read())
    write(SUCCESS, f"{count + 1}\n")
    for name, files in during.items():
        supply(name, **files)
    with open(f"{DIR}/slept", "a") as f:
        f.write("\n")


def run(*command):
    return subprocess.run(command, capture_output=True, text=True, timeout=60)


def must(*command):
    done = run(*command)
    if done.returncode != 0:
        check("setup", False, f"{command}: {done.stderr.strip()}")
        sys.exit(1)
    return done.stdout


def check(name, ok, seen=""):
    with open(f"{DIR}/result", "a") as f:
        f.write(f"{name}={'ok' if ok else 'fail'}\n")
    print(f"--- {name}: {'ok' if ok else 'fail'} {seen}", flush=True)
    if not ok:
        with open("/dev/console", "w") as console:
            console.write(f"eb1-fail: {name}: {str(seen)[-600:]}\n")


def until(what, seconds):
    end = time.monotonic() + seconds
    while True:
        ok = what()
        if ok or time.monotonic() > end:
            return ok
        time.sleep(1)


def look():
    must("systemctl", "reload", "rouge-idle-guard")
    time.sleep(2)


def charge():
    done = run("varlinkctl", "call", "--json=short", "/run/rouge-idle-guard/socket", "com.rougeos.Sleep.GetCharge", "{}")
    return json.loads(done.stdout) if done.returncode == 0 else {}


def alarms():
    """Seconds left on the guard's timers that wake a sleeping computer."""
    pid = must("systemctl", "show", "-p", "MainPID", "--value", "rouge-idle-guard").strip()
    left = []
    for info in glob.glob(f"/proc/{pid}/fdinfo/*"):
        try:
            with open(info) as f:
                lines = dict(line.split(":", 1) for line in f.read().splitlines() if ":" in line)
        except OSError:
            continue
        if lines.get("clockid", "").strip() == "9":  # CLOCK_BOOTTIME_ALARM
            left.append(int(lines["it_value"].strip(" ()").split(",")[0]))
    return left


def log():
    return run("journalctl", "-b", "--no-pager", "-o", "cat", "-u", "rouge-idle-guard").stdout


def hold(unit, who, *how):
    must("systemd-run", "--collect", f"--unit={unit}", *how, "systemd-inhibit", "--what=shutdown", "--mode=block",
         f"--who={who}", "sleep", "900")
    held = until(lambda: who in run("systemd-inhibit", "--list", "--no-pager").stdout, 10)
    if not held:
        check("setup", False, f"{unit}: " + run("journalctl", "-b", "--no-pager", "-u", unit).stdout[-400:])


def lid_is(closed):
    write(LID, "") if closed else os.path.exists(LID) and os.unlink(LID)
    said = "b true" if closed else "b false"
    return until(lambda: said in run("busctl", "get-property", "org.freedesktop.login1", "/org/freedesktop/login1",
                                     "org.freedesktop.login1.Manager", "LidClosed").stdout, 15)


def sleep_by_hand(during):
    write(f"{DIR}/during", json.dumps(during))
    n = os.path.getsize(f"{DIR}/slept")
    must("systemctl", "suspend")
    return until(lambda: os.path.getsize(f"{DIR}/slept") > n, 30)


def steps():
    write(f"{DIR}/result", "")
    write(f"{DIR}/slept", "")
    must("mount", "-t", "tmpfs", "-o", "mode=0755", "eb1", SUPPLIES)
    # The kernel's count of sleeps that succeeded, for the stand-in to raise.
    write(f"{DIR}/success", "0\n")
    write(f"{DIR}/seen", "")
    write(f"{DIR}/alarms", "")
    must("mount", "--bind", f"{DIR}/success", SUCCESS)
    supply("AC", type="Mains", online=0)
    battery(50)
    must("modprobe", "uinput")
    must("systemd-run", "--collect", "--unit=eb1-lid", sys.executable, SELF, "lid")
    for d in ["/run/systemd/logind.conf.d", "/run/systemd/system/systemd-suspend.service.d"]:
        os.makedirs(d, exist_ok=True)
    # A closed lid is only a closed lid here: logind is not to sleep by it.
    write("/run/systemd/logind.conf.d/90-eb1.conf",
          "[Login]\nHandleLidSwitch=ignore\nHandleLidSwitchExternalPower=ignore\nHandleLidSwitchDocked=ignore\n")
    write("/run/systemd/system/systemd-suspend.service.d/90-eb1.conf",
          f"[Service]\nExecStart=\nExecStart={sys.executable} {SELF} asleep\n")
    must("systemctl", "daemon-reload")
    must("systemctl", "restart", "systemd-logind")
    must("systemctl", "restart", "rouge-idle-guard")
    look()

    got = charge()
    check("charge_said", got == {"on_battery": True, "percent": 50, "minutes": 1410, "low": False, "off_percent": 3}, got)
    # (50 - 5) % at 5 % an hour, halved: 4.5 h.
    left = alarms()
    check("alarm_set", len(left) == 1 and 15000 < left[0] <= 16200, left)

    hold("eb1-root", "eb1-root")
    battery(8)
    look()
    got = charge()
    check("low_said", got.get("low") is True and got.get("percent") == 8, got)

    # The system's own line holds: firmware being written.
    battery(2)
    look()
    check("system_line_holds", until(lambda: "not turned off while eb1-root" in log(), 30), log()[-300:])

    # A second battery, full, waiting for its turn: not an empty computer. Then
    # empty too.
    supply("BAT1", type="Battery", present=1, status="Full", capacity=100, energy_full=50000000,
           energy_now=50000000, power_now=0)
    look()
    got = charge()
    check("two_batteries", got.get("percent") == 51, got)
    supply("BAT1", status="Not charging", capacity=2, energy_now=1000000)
    look()
    got = charge()
    check("two_batteries_both_low", got.get("percent") == 2 and got.get("low") is True, got)
    for file in glob.glob(f"{SUPPLIES}/BAT1/*"):
        os.unlink(file)
    os.rmdir(f"{SUPPLIES}/BAT1")

    # A charger online and the battery draining all the same: still looked at,
    # with no alarm.
    supply("AC", online=1)
    look()
    got = charge()
    check("weak_charger_seen", got.get("on_battery") is False and got.get("percent") == 2 and len(alarms()) == 1, (got, alarms()))
    supply("BAT0", status="Charging")
    look()
    got = charge()
    check("charger_stops", got.get("on_battery") is False and "percent" not in got and alarms() == [], (got, alarms()))
    supply("AC", online=0)
    battery(40)
    look()

    check("lid", lid_is(True))
    # A wake by the clock: its word is there before logind says awake, and with
    # the lid closed and enough charge it sleeps again.
    n = os.path.getsize(f"{DIR}/slept")
    check("clock_slept", sleep_by_hand({"clock": True}))
    there = until(lambda: os.path.exists(WOKE_BY), 10)
    said = open(WOKE_BY).read() if there else ""
    st = os.stat(WOKE_BY) if there else None
    check("woke_by_said", said == '{"woke_by":"clock"}\n' and st.st_uid == 0 and st.st_mode & 0o777 == 0o644, said)
    journal = run("journalctl", "-b", "--no-pager", "-o", "json", "-u", "systemd-logind").stdout.splitlines()
    finished = [int(e["__REALTIME_TIMESTAMP"]) / 1e6 for e in map(json.loads, journal)
                if str(e.get("MESSAGE", "")).startswith("Operation 'suspend' finished")]
    check("woke_by_before_signal", there and finished and st.st_mtime <= finished[-1], (st and st.st_mtime, finished[-1:]))
    check("sleeps_again", until(lambda: os.path.getsize(f"{DIR}/slept") >= n + 2, 45), log()[-300:])
    time.sleep(8)
    check("by_hand_no_word", not os.path.exists(WOKE_BY) and open(f"{DIR}/seen").read().split() == ["none", "none"],
          open(f"{DIR}/seen").read())
    time.sleep(12)
    check("sleeps_once", os.path.getsize(f"{DIR}/slept") == n + 2)
    # The clock again, and the lid opened before the 10 s are over: it stays.
    n = os.path.getsize(f"{DIR}/slept")
    check("clock_slept_again", sleep_by_hand({"clock": True}))
    until(lambda: os.path.exists(WOKE_BY), 10)
    lid_is(False)
    time.sleep(25)
    check("opened_stays_awake", os.path.getsize(f"{DIR}/slept") == n + 1, log()[-300:])
    lid_is(True)
    check("early_slept", sleep_by_hand({"early": True}))
    time.sleep(3)
    check("early_wake_is_no_clock", not os.path.exists(WOKE_BY))
    # A charger that goes just before a sleep, with no word of it: the alarm is
    # there as the computer goes down.
    supply("AC", online=1)
    supply("BAT0", status="Charging")
    look()
    check("no_alarm_at_a_charger", alarms() == [], alarms())
    supply("AC", online=0)
    supply("BAT0", status="Discharging")
    check("slept_unplugged", sleep_by_hand({}))
    with open(f"{DIR}/alarms") as f:
        last = f.read().split()[-1]
    check("alarm_set_before_sleep", last == "1", last)
    time.sleep(3)
    # A charger comes while it sleeps, at an empty battery.
    refused = lambda: log().count("not turned off")
    before = refused()
    check("slept", sleep_by_hand({"BAT0": {"status": "Charging", "capacity": 4, "energy_now": 2000000}, "AC": {"online": 1}}))
    time.sleep(25)
    check("charger_in_sleep_stops", refused() == before, log()[-300:])
    supply("AC", online=0)
    battery(40)
    look()
    # 4 % on waking, the lid closed: above the 3 % of an awake computer, and too
    # low to stay asleep. The system's line is still held, so it says and waits.
    must("systemctl", "stop", "eb1-root")
    hold("eb1-root2", "eb1-root2")
    check("slept_again", sleep_by_hand({"BAT0": {"status": "Discharging", "capacity": 4, "energy_now": 2000000}}))
    check("too_low_to_sleep", until(lambda: "not turned off while eb1-root2" in log(), 40), log()[-400:])

    # Somebody opens it: at 4 % an awake computer stays on.
    check("lid_open", lid_is(False))
    supply("AC", online=1)
    look()
    supply("AC", online=0)
    battery(4)
    look()
    n = refused()
    time.sleep(15)
    check("awake_at_4_stays", refused() == n, log()[-300:])
    must("systemctl", "stop", "eb1-root2")

    # A person's full line does not hold an empty battery.
    must("useradd", "-M", "eb1person")
    # A full line of a person who is not at the screen needs polkit's yes: this
    # test machine gives it, so that there is one to pass over.
    os.makedirs("/run/polkit-1/rules.d", exist_ok=True)
    write("/run/polkit-1/rules.d/10-eb1.rules",
          'polkit.addRule(function(action, subject) {\n'
          '  if (subject.user == "eb1person" && action.id.indexOf("org.freedesktop.login1.inhibit-") == 0)\n'
          '    return polkit.Result.YES;\n});\n')
    time.sleep(3)
    hold("eb1-person", "eb1-person", "-p", "User=eb1person", "-p", "PAMName=login")
    check("persons_line_held", "eb1-person" in run("systemd-inhibit", "--list", "--no-pager").stdout)
    with open("/dev/console", "w") as console:
        console.write(f"eb1: results {open(f'{DIR}/result').read().split()}\n")
        console.write("eb1: emptying\n")
    battery(2)
    look()
    time.sleep(90)
    check("turned_off", False, run("systemd-inhibit", "--list", "--no-pager").stdout + log()[-600:])
    with open("/dev/console", "w") as console:
        console.write("eb1: still on\n")


if __name__ == "__main__":
    {"lid": lid, "asleep": asleep}.get(sys.argv[1] if len(sys.argv) > 1 else "", steps)()
