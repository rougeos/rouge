#!/usr/bin/env python3
"""The power modes (T899, T1620), inside the test machine; run by integrity.py's G15.

    power-modes-guest.py USER

As root, while USER's session is the one at the screen, and once the tests'
Flatpak app is installed for them (G10). Prints one line of JSON:
{"checks": {name: bool}, "seen": {...}}.

A virtual machine has no processor to drive. The test's drop-in puts folders of
made-up files where the unit sees the processors' folder, /sys/class and
/sys/firmware: here the files of an Intel processor, in memory. Everything else
is the image's: the program, the unit with its limits, the bus's rules,
polkit's, the session.

Questions of the user's are asked by a service of their own manager, which
opens no session for it: who is in front is what the test is about.
"""
import json
import os
import pwd
import re
import shutil
import subprocess
import sys
import time
import traceback

USER = pwd.getpwnam(sys.argv[1])
UNIT = "rouge-power-modes.service"
NAME, PATH = "org.freedesktop.UPower.PowerProfiles", "/org/freedesktop/UPower/PowerProfiles"
OLD_NAME, OLD_PATH = "net.hadess.PowerProfiles", "/net/hadess/PowerProfiles"
DROPIN = f"/run/systemd/system/{UNIT}.d/50-test.conf"
MOCK = "/run/power-modes-test"
CPU, CLASS, FIRMWARE = f"{MOCK}/cpu", f"{MOCK}/class", f"{MOCK}/firmware"
EPP = f"{CPU}/cpufreq/policy0/energy_performance_preference"
APP = "com.rougeos.test.Wayland"
AS_USER = ["setpriv", f"--reuid={USER.pw_uid}", f"--regid={USER.pw_gid}", "--init-groups", "--", "env", "-i",
           "PATH=/usr/bin:/bin", f"HOME={USER.pw_dir}", f"XDG_RUNTIME_DIR=/run/user/{USER.pw_uid}",
           f"DBUS_SESSION_BUS_ADDRESS=unix:path=/run/user/{USER.pw_uid}/bus"]
# A program of the user's own, in their manager and in no session.
THEIRS = [*AS_USER, "systemd-run", "--user", "--wait", "--pipe", "--quiet", "--collect", "--"]
NOBODY = ["setpriv", "--reuid=65534", "--regid=65534", "--clear-groups", "--"]
ACCESS = "org.freedesktop.DBus.Error.AccessDenied: "
CHECKS, SEEN = {}, {}


def run(argv, timeout=60, **kw):
    """The command's exit status and everything it said."""
    r = subprocess.run(argv, stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True, timeout=timeout, **kw)
    return r.returncode, r.stdout.strip()


def call(who, method, *args, name=NAME, path=PATH):
    return run([*who, "gdbus", "call", "--system", "--timeout", "40", "--dest", name, "--object-path", path,
                "--method", method, *args])


def ask(who, mode, **kw):
    """Set the mode as `who`: what the caller read, then the kernel's file."""
    rc, out = call(who, "org.freedesktop.DBus.Properties.Set", NAME, "ActiveProfile", f"<'{mode}'>", **kw)
    return rc, out, preference()


def modes():
    """Which modes a caller is offered: None when the question fails."""
    rc, out = call([], "org.freedesktop.DBus.Properties.Get", NAME, "Profiles")
    return re.findall(r"'Profile': <'([a-z-]+)'>", out) if rc == 0 else None


def contents(path):
    with open(path) as f:
        return f.read().strip()


def preference():
    return contents(EPP)


def put(path, text):
    os.makedirs(os.path.dirname(path), exist_ok=True)
    with open(path, "w") as f:
        f.write(text + "\n")


def reload():
    """What udev does when a charger comes or goes; the value it leads to."""
    rc, out = run(["systemctl", "reload", UNIT])
    time.sleep(1)
    return [rc, out, preference()]


def unit(*lines):
    """The unit with these lines more, started again; its state."""
    os.makedirs(os.path.dirname(DROPIN), exist_ok=True)
    with open(DROPIN, "w") as f:
        f.write("\n".join(lines) + "\n")
    run(["systemctl", "daemon-reload"])
    run(["systemctl", "restart", UNIT])
    return state()


def state():
    return run(["systemctl", "show", UNIT, "-P", "ActiveState"])[1]


def active():
    _, session = run(["loginctl", "show-user", USER.pw_name, "-P", "Display"])
    return run(["loginctl", "show-session", session, "-P", "Active"])[1]


def as_it_is():
    """The machine as it started, and what orders the daemon before a sign-in."""
    SEEN["as it started"] = [state(), modes(), run(["systemctl", "show", UNIT, "-P", "ConditionResult"])[1]]
    CHECKS["the unit is wanted at every start, before anybody signs in"] = (
        UNIT in run(["systemctl", "show", "multi-user.target", "-P", "Wants"])[1].split()
        and UNIT in run(["systemctl", "show", "systemd-user-sessions.service", "-P", "After"])[1].split())


def nothing_to_drive():
    was = unit("[Unit]", "ConditionPathExists=", "ConditionPathExists=/run/power-modes-test-nothing")
    start = time.monotonic()
    rc, out = call([], "org.freedesktop.DBus.Properties.GetAll", NAME)
    took = time.monotonic() - start
    SEEN["nothing to drive"] = [was, rc, out, round(took, 3)]
    CHECKS["with nothing to drive there is no such name, told at once"] = (
        was == "inactive" and rc != 0 and "org.freedesktop.DBus.Error.ServiceUnknown" in out and took < 2)


def made_up(*conditions):
    """The drop-in's lines that show the unit the made-up files."""
    for folder in (CPU, CLASS, FIRMWARE):
        os.makedirs(folder, exist_ok=True)
    return ("[Unit]", "ConditionPathExists=", *[f"ConditionPathExists={c}" for c in conditions], "[Service]",
            f"BindPaths={CPU}:/sys/devices/system/cpu {CLASS}:/sys/class {FIRMWARE}:/sys/firmware")


def a_processor():
    for path, text in ((f"{CPU}/intel_pstate/status", "active"),
                       (f"{CPU}/cpufreq/policy0/scaling_governor", "powersave"), (EPP, "balance_performance")):
        put(path, text)
    drive = made_up(EPP)
    first = []
    for _ in range(5):
        first.append([unit(*drive), modes()])
    SEEN["the first question after a start"] = first
    CHECKS["with a processor to drive, the first question after a start reads the three modes"] = all(
        s == "active" and m == ["power-saver", "balanced", "performance"] for s, m in first)


def charger():
    """A battery and a charger, unplugged and plugged in again, in balanced."""
    supply = f"{CLASS}/power_supply"
    put(f"{supply}/BAT0/type", "Battery")
    put(f"{supply}/BAT0/status", "Discharging")
    put(f"{supply}/AC/type", "Mains")
    ask([], "balanced")
    put(f"{supply}/AC/online", "0")
    unplugged = reload()
    put(f"{supply}/AC/online", "1")
    plugged = reload()
    SEEN["unplugged, then plugged in"] = [unplugged, plugged]
    CHECKS["a reload writes balanced anew for the battery and for the charger"] = (
        unplugged[0] == 0 and unplugged[2] == "balance_power"
        and plugged[0] == 0 and plugged[2] == "balance_performance")
    shutil.rmtree(supply)


def kept():
    """The mode after a restart of the service alone."""
    ask([], "power-saver")
    put(EPP, "balance_performance")
    run(["systemctl", "restart", UNIT])
    seen = [state(), call([], "org.freedesktop.DBus.Properties.Get", NAME, "ActiveProfile")[1], preference()]
    SEEN["after a restart of the service"] = seen
    CHECKS["a restart of the service keeps the mode, and writes it"] = (
        seen[0] == "active" and "'power-saver'" in seen[1] and seen[2] == "power")
    ask([], "balanced")


def two_modes():
    """A platform profile with no fast choice, on a computer without ACPI and
    with no preference to set. The variant's drop-in opens the file there."""
    device = f"{CLASS}/platform-profile/platform-profile-0"
    put(f"{device}/choices", "low-power balanced")
    put(f"{device}/profile", "balanced")
    os.rename(f"{CPU}/cpufreq", f"{MOCK}/cpufreq-aside")
    try:
        was = unit(*made_up(f"{device}/profile"), "ReadWritePaths=-/sys/class/platform-profile")
        offered = modes()
        rc, _ = call([], "org.freedesktop.DBus.Properties.Set", NAME, "ActiveProfile", "<'power-saver'>")
        saver = [rc, contents(f"{device}/profile")]
        fast = call([], "org.freedesktop.DBus.Properties.Set", NAME, "ActiveProfile", "<'performance'>")
        SEEN["a two-choice profile"] = [was, offered, saver, fast]
        CHECKS["a computer with two modes offers two, and writes its profile"] = (
            was == "active" and offered == ["power-saver", "balanced"] and saver == [0, "low-power"]
            and fast[0] != 0 and "Invalid profile name" in fast[1])
    finally:
        os.rename(f"{MOCK}/cpufreq-aside", f"{CPU}/cpufreq")
        shutil.rmtree(f"{CLASS}/platform-profile")
        unit(*made_up(EPP))


def who_may():
    front = [active(), ask(THEIRS, "performance"), ask(THEIRS, "power-saver")]
    SEEN["in front"] = front
    CHECKS["the person in front changes the mode, and the kernel's file shows it"] = (
        front[0] == "yes" and [(rc, epp) for rc, _, epp in front[1:]] == [(0, "performance"), (0, "power")])

    other, control = ask(NOBODY, "performance"), ask([], "balanced")
    SEEN["another account, then root"] = [other, control]
    CHECKS["another account is refused, and root is not"] = (
        other[0] != 0 and f"{ACCESS}Not Authorized" in other[1] and other[2] == "power"
        and (control[0], control[2]) == (0, "balance_performance"))

    _, session = run(["loginctl", "show-user", USER.pw_name, "-P", "Display"])
    _, vt = run(["loginctl", "show-session", session, "-P", "VTNr"])
    try:
        run(["chvt", "1"])
        time.sleep(2)
        away = [active(), ask(THEIRS, "performance")]
    finally:
        run(["chvt", vt])
        time.sleep(3)
    back = [active(), ask(THEIRS, "performance")]
    SEEN["in the background, then in front again"] = [away, back]
    CHECKS["the same person in the background is refused, and in front again is not"] = (
        away[0] == "no" and away[1][0] != 0 and f"{ACCESS}Not Authorized" in away[1][1] and away[1][2] == "balance_performance"
        and back[0] == "yes" and (back[1][0], back[1][2]) == (0, "performance"))


def sandboxed():
    """The same question from bash in the app, from the app asking for the
    name too, and from bash outside."""
    script = (f"gdbus call --system --timeout 10 --dest {NAME} --object-path {PATH} --method "
              f"org.freedesktop.DBus.Properties.Set {NAME} ActiveProfile \"<'power-saver'>\"; echo ran=$?")
    flatpak = [*THEIRS, "flatpak", "run", "--command=bash"]
    ask([], "balanced")
    # What gdbus says when there is no bus to connect to.
    no_bus = "Error connecting: Could not connect: No such file or directory\nran=1"
    tries = {}
    for what, argv in (("in the sandbox", [*flatpak, APP, "-c", script]),
                       ("asking for the name", [*flatpak, f"--system-talk-name={NAME}", APP, "-c", script]),
                       ("outside", [*THEIRS, "bash", "-c", script])):
        rc, out = run(argv, timeout=120)
        tries[what] = [rc, out[-600:], preference()]
    SEEN["a sandboxed app"] = tries
    inside = [tries["in the sandbox"], tries["asking for the name"]]
    CHECKS["a sandboxed app reaches nothing, also when it asks for the name; the same program outside does"] = (
        all(out == no_bus and epp == "balance_performance" for _, out, epp in inside)
        and "ran=0" in tries["outside"][1] and tries["outside"][2] == "power")


def stops():
    """Asked to end, it ends: it is number 1 in its own PID namespace, which
    only a handler of its own lets be told."""
    start = time.monotonic()
    rc, out = run(["systemctl", "stop", UNIT], timeout=150)
    took = time.monotonic() - start
    seen = [rc, out, round(took, 1), run(["systemctl", "show", UNIT, "-P", "Result"])[1]]
    run(["systemctl", "start", UNIT])
    SEEN["stopped"] = seen
    CHECKS["asked to stop, it ends at once"] = rc == 0 and took < 1.5 and seen[3] == "success" and state() == "active"


def closed():
    """What the bus refuses to everybody: asked as root, whom polkit lets
    through, so that a refusal is the bus's. The name from before 2024 is not
    owned."""
    tries = {
        "hold": call([], f"{NAME}.HoldProfile", "performance", "a", "b"),
        "release": call(NOBODY, f"{NAME}.ReleaseProfile", "1"),
        "action": call([], f"{NAME}.SetActionEnabled", "trickle_charge", "true"),
    }
    old = call([], "org.freedesktop.DBus.Properties.Get", OLD_NAME, "ActiveProfile", name=OLD_NAME, path=OLD_PATH)
    SEEN["closed"] = [tries, old]
    CHECKS["holds and actions are refused by the bus, to root too"] = all(
        rc != 0 and f"{ACCESS}Rejected send message" in out for rc, out in tries.values())
    CHECKS["there is no old name"] = old[0] != 0 and "org.freedesktop.DBus.Error.ServiceUnknown" in old[1]


def not_offered():
    """BatteryAware, which the interface has and nobody may set here."""
    def battery(who):
        rc, out = call(who, "org.freedesktop.DBus.Properties.Set", NAME, "BatteryAware", "<false>")
        return rc, out, call([], "org.freedesktop.DBus.Properties.Get", NAME, "BatteryAware")[1]

    theirs, root = battery(THEIRS), battery([])
    SEEN["BatteryAware: the person in front, then root"] = [active(), theirs, root]
    CHECKS["nobody sets BatteryAware, and it reads true"] = active() == "yes" and all(
        rc != 0 and f"{ACCESS}Not Authorized" in out and "true" in value for rc, out, value in (theirs, root))


def hangs():
    """A stand-in that never takes the name and does not answer the order to
    end: how long the service that lets people sign in waits for it."""
    sign_in = "systemd-user-sessions.service"
    unit("[Unit]", "ConditionPathExists=", "ConditionPathExists=/run/power-modes-test-nothing")
    with open(DROPIN, "w") as f:
        f.write("[Unit]\nConditionPathExists=\n[Service]\nExecStart=\n"
                "ExecStart=/bin/sh -c 'trap \"\" TERM; while :; do sleep 1; done'\n")
    run(["systemctl", "daemon-reload"])
    run(["systemctl", "stop", sign_in])
    start = time.monotonic()
    run(["systemctl", "start", "--no-block", UNIT])
    rc, out = run(["systemctl", "start", sign_in], timeout=150)
    took = time.monotonic() - start
    ended = run(["systemctl", "show", UNIT, "-P", "Result"])[1]
    SEEN["a daemon that hangs"] = [round(took, 1), rc, out, ended]
    # Not under 4.5 s: then nothing waited, and nothing is shown.
    CHECKS["a daemon that hangs holds a sign-in for 5 seconds, not more"] = rc == 0 and 4.5 < took < 8


def main():
    shutil.rmtree(MOCK, ignore_errors=True)
    try:
        for part in (as_it_is, nothing_to_drive, a_processor, who_may, not_offered, sandboxed, closed,
                     charger, kept, stops, two_modes, hangs):
            try:
                part()
            except Exception:
                CHECKS[f"{part.__name__} ran to its end"] = False
                SEEN[f"{part.__name__} stopped"] = traceback.format_exc()[-1500:]
    finally:
        shutil.rmtree(os.path.dirname(DROPIN), ignore_errors=True)
        run(["systemctl", "daemon-reload"])
        run(["systemctl", "restart", UNIT])
        shutil.rmtree(MOCK, ignore_errors=True)
    print(json.dumps({"checks": CHECKS, "seen": SEEN}))


main()
