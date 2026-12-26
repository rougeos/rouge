#!/usr/bin/env python3
"""The program as the image starts it (README.md, "Checks"): by the person's service manager, from
units/, on the person's own bus. Its unit is put in the runtime folder and taken away again.

    python3 test/unit.py --program target/checked/rouge-portal

It refuses to run where the desktop's own portal backend is installed. Run by hand: it needs a
service manager for the person, which the workflow's machines do not give.
"""
import argparse, os, shutil, signal, subprocess, sys, tempfile, time
from pathlib import Path

from gi.repository import Gio, GLib

sys.path.insert(0, str(Path(__file__).parent))
import check as portal  # noqa: E402

UNIT = "rouge-portal.service"
RUNTIME = Path(f"/run/user/{os.getuid()}")
ENVIRONMENT = {**os.environ, "XDG_RUNTIME_DIR": str(RUNTIME), "DBUS_SESSION_BUS_ADDRESS": f"unix:path={RUNTIME}/bus"}


def systemctl(*arguments):
    return subprocess.run(["systemctl", "--user", *arguments], env=ENVIRONMENT, capture_output=True, text=True).stdout.strip()


def show(name):
    return systemctl("show", UNIT, "--value", "-p", name)


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--program", required=True, type=Path)
    program = parser.parse_args().program.resolve()
    # Ended from outside, it still takes its unit away.
    signal.signal(signal.SIGTERM, lambda *_: sys.exit(1))
    if show("LoadState") != "not-found":
        sys.exit(f"{UNIT} is installed here already")
    units, services = RUNTIME / "systemd/user", RUNTIME / "dbus-1/services"
    folder = Path(tempfile.mkdtemp(prefix="rouge-portal-unit-", dir=RUNTIME))
    source = Path(__file__).parent.parent / "units"
    installed = [units / UNIT, services / f"{portal.NAME}.service"]
    connection = Gio.DBusConnection.new_for_address_sync(
        ENVIRONMENT["DBUS_SESSION_BUS_ADDRESS"], Gio.DBusConnectionFlags.AUTHENTICATION_CLIENT | Gio.DBusConnectionFlags.MESSAGE_BUS_CONNECTION, None, None)

    def call(name, interface, method, arguments=None, path=portal.PATH):
        return connection.call_sync(name, path, interface, method, arguments, None, 0, 25000, None).unpack()

    def reload():
        systemctl("daemon-reload")
        call("org.freedesktop.DBus", "org.freedesktop.DBus", "ReloadConfig", path="/org/freedesktop/DBus")

    read_all = lambda: call(portal.NAME, portal.SETTINGS, "ReadAll", GLib.Variant("(as)", ([],)))[0]
    has_owner = lambda: call("org.freedesktop.DBus", "org.freedesktop.DBus", "NameHasOwner", GLib.Variant("(s)", (portal.NAME,)), "/org/freedesktop/DBus")[0]
    pid = lambda: int(show("MainPID"))
    try:
        for file in installed:
            file.parent.mkdir(parents=True, exist_ok=True)
            shutil.copy(source / file.name, file)
        text = installed[0].read_text()
        portal.check("the unit has a watchdog, of 30 s", text.count("\nWatchdogSec=30\n") == 1)
        # Of 2 s here, or the check would wait for it.
        text = text.replace("\nWatchdogSec=30\n", "\nWatchdogSec=2\n")
        installed[0].write_text(text.replace("ExecStart=/usr/libexec/rouge-portal/rouge-portal", f"ExecStart={program} --folder {folder}/desktop"))
        reload()
        seconds = portal.timed(read_all)
        portal.check("a call on the person's bus starts the unit", read_all() == portal.DEFAULTS and show("ActiveState") == "active", f"{seconds * 1000:.0f} ms")
        status = Path(f"/proc/{pid()}/status").read_text()
        portal.check("the unit's lines are in force", "NoNewPrivs:\t1" in status and "Seccomp:\t2" in status and "CapEff:\t0000000000000000" in status)
        portal.check("no swap, and the memory's limit", (show("MemorySwapMax"), show("MemoryMax")) == ("0", str(128 << 20)))
        # It answers past the time the watchdog allows, so its signs of life come.
        old = pid()
        time.sleep(5)
        portal.check("left alone for 5 s: the same process", old and pid() == old, old)
        os.kill(old, signal.SIGSTOP)
        seconds = portal.timed(lambda: portal.until(lambda: show("ActiveState") == "active" and pid() not in (0, old), 15))
        portal.check("it stands still: ended, and started again by itself", pid() not in (0, old), f"after {seconds:.1f} s")
        portal.check("and it answers", read_all() == portal.DEFAULTS)
        # Ended as the kernel ends it at its limit, again as soon as it is back. No call helps it.
        ends, back = 12, []
        while len(back) < ends and (old := pid()):
            os.kill(old, signal.SIGKILL)
            seconds = portal.timed(lambda: portal.until(lambda: show("ActiveState") == "active" and pid() not in (0, old), 10))
            if pid() in (0, old):
                break
            back.append(seconds)
        portal.check(f"ended {ends} times in a row: started again each time, by itself", len(back) == ends, f"{len(back)} times, after {', '.join(f'{seconds:.1f}' for seconds in back)} s")
        if left := pid():
            os.kill(left, signal.SIGKILL)
        # Once the bus has seen it go: a call before that is lost with the program.
        portal.until(lambda: not has_owner())
        seconds = portal.timed(read_all)
        # The delay is 5 s by now. Measured: 0.1 s, and 1.2 s on a machine busy with other work.
        portal.check("a call in the longest delay does not wait for it", seconds < 2.5, f"{seconds:.1f} s")
    finally:
        systemctl("stop", UNIT)
        for file in installed:
            file.unlink(missing_ok=True)
        reload()
        systemctl("reset-failed", UNIT)
        shutil.rmtree(folder)
    sys.exit(bool(portal.failures))


main()
