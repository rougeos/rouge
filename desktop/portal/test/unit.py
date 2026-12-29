#!/usr/bin/env python3
"""The two programs as the image starts them (README.md, "Checks"): by the person's service manager,
from units/, on the person's own bus. Their units are put in the runtime folder and taken away again.

    python3 test/unit.py --program target/checked/rouge-portal --notices target/checked/rouge-portal-notices

It does not run where one of the names it takes is somebody's already. At its end it looks for what it
left, and fails if that is anything. Run by hand: it needs a service manager for the person, which the
workflow's machines do not give.
"""
import argparse, contextlib, os, shutil, signal, socket, subprocess, sys, time
from pathlib import Path

from gi.repository import Gio, GLib

sys.path.insert(0, str(Path(__file__).parent))
import check as portal  # noqa: E402
import notices  # noqa: E402

RUNTIME = Path(f"/run/user/{os.getuid()}")
ENVIRONMENT = {**os.environ, "XDG_RUNTIME_DIR": str(RUNTIME), "DBUS_SESSION_BUS_ADDRESS": f"unix:path={RUNTIME}/bus"}
UNITS, SERVICES = RUNTIME / "systemd/user", RUNTIME / "dbus-1/services"
SOURCE = Path(__file__).parent.parent / "units"
BUS = "org.freedesktop.DBus"


def systemctl(*arguments):
    return subprocess.run(["systemctl", "--user", *arguments], env=ENVIRONMENT, capture_output=True, text=True).stdout.strip()


def in_a_scope(command, *options):
    """The command as a program that the person's service manager started."""
    return ["systemd-run", "--user", "--scope", "--quiet", "--collect", *options, *command]


def titles(given):
    """Of the notices in the program's answer. An answer without them is an error's."""
    return [entry["notice"]["title"] for entry in given["parameters"]["entries"]] if isinstance(given, dict) and "error" not in given else given


def runs(folder, program):
    try:
        return os.readlink(folder / "exe") == program
    except OSError:
        return False


class Unit:
    """A service from units/ with the bus's file for its name, and its socket if it has one."""

    def __init__(self, name, bus_name, program, *arguments, socket=False):
        self.name, self.bus_name = f"{name}.service", bus_name
        self.socket = f"{name}.socket" if socket else None
        self.files = [UNITS / self.name, SERVICES / f"{bus_name}.service", *([UNITS / self.socket] if socket else [])]
        self.command = f"ExecStart=/usr/libexec/rouge-portal/{name}", " ".join([f"ExecStart={program}", *arguments])
        self.connection = Gio.DBusConnection.new_for_address_sync(
            ENVIRONMENT["DBUS_SESSION_BUS_ADDRESS"], Gio.DBusConnectionFlags.AUTHENTICATION_CLIENT | Gio.DBusConnectionFlags.MESSAGE_BUS_CONNECTION, None, None)

    def show(self, name, unit=None):
        return systemctl("show", unit or self.name, "--value", "-p", name)

    def pid(self):
        return int(self.show("MainPID"))

    def call(self, name, interface, method, arguments=None, path=portal.PATH):
        return self.connection.call_sync(name, path, interface, method, arguments, None, 0, 25000, None).unpack()

    def has_owner(self, name=None):
        return self.call(BUS, BUS, "NameHasOwner", GLib.Variant("(s)", (name or self.bus_name,)), "/org/freedesktop/DBus")[0]

    def is_there(self):
        """What there is of it: its files, its units, its name and its process."""
        units = [unit for unit in (self.name, self.socket) if unit and self.show("LoadState", unit) != "not-found"]
        found = [str(file) for file in self.files if file.exists()] + units + [self.bus_name] * self.has_owner()
        program = self.command[1].split()[0].removeprefix("ExecStart=")
        return found + [f"process {folder.name}" for folder in Path("/proc").iterdir() if folder.name.isdigit() and runs(folder, program)]

    def reload(self):
        systemctl("daemon-reload")
        self.call(BUS, BUS, "ReloadConfig", path="/org/freedesktop/DBus")

    def write(self, *changes):
        """Its unit as it is in units/, with the program under test and these lines changed."""
        text = (SOURCE / self.name).read_text()
        for old, new in (self.command, *changes):
            if text.count(f"\n{old}\n") != 1:
                sys.exit(f"{self.name} has not one line {old}")
            text = text.replace(f"\n{old}\n", f"\n{new}\n")
        self.files[0].write_text(text)
        self.reload()

    def __enter__(self):
        for file in self.files:
            shutil.copy(SOURCE / file.name, file)
        # Of 2 s here, or the check would wait for it.
        self.write(("WatchdogSec=30", "WatchdogSec=2"))
        return self

    def __exit__(self, *_):
        systemctl("stop", *filter(None, [self.socket, self.name]))
        for file in self.files:
            file.unlink(missing_ok=True)
        self.reload()
        systemctl("reset-failed", *filter(None, [self.name, self.socket]))

    def is_confined(self):
        status = Path(f"/proc/{self.pid()}/status").read_text()
        portal.check("the unit's lines are in force", "NoNewPrivs:\t1" in status and "Seccomp:\t2" in status and "CapEff:\t0000000000000000" in status)
        portal.check("no swap, and the memory's limit", (self.show("MemorySwapMax"), self.show("MemoryMax")) == ("0", str(128 << 20)))

    def is_watched(self, comes_back):
        """It lives past the time the watchdog allows, so its signs of life come; and without them it is ended."""
        old = self.pid()
        time.sleep(5)
        is_alive = old and self.pid() == old
        portal.check("left alone for 5 s: the same process", is_alive, old)
        if not is_alive:
            return
        os.kill(old, signal.SIGSTOP)
        seconds = portal.timed(lambda: portal.until(lambda: comes_back(old), 15))
        portal.check("it stands still: ended, and started again", self.pid() not in (0, old), f"after {seconds:.1f} s")


def desktop_portal(unit):
    read_all = lambda: unit.call(portal.NAME, portal.SETTINGS, "ReadAll", GLib.Variant("(as)", ([],)))[0]
    seconds = portal.timed(read_all)
    portal.check("a call on the person's bus starts the unit", read_all() == portal.DEFAULTS and unit.show("ActiveState") == "active", f"{seconds * 1000:.0f} ms")
    unit.is_confined()
    is_back = lambda old: unit.show("ActiveState") == "active" and unit.pid() not in (0, old)
    unit.is_watched(is_back)
    portal.check("and it answers", read_all() == portal.DEFAULTS)
    # Ended as the kernel ends it at its limit, again as soon as it is back. No call helps it.
    ends, back = 12, []
    while len(back) < ends and (old := unit.pid()):
        os.kill(old, signal.SIGKILL)
        seconds = portal.timed(lambda: portal.until(lambda: is_back(old), 10))
        if unit.pid() in (0, old):
            break
        back.append(seconds)
    portal.check(f"ended {ends} times in a row: started again each time, by itself", len(back) == ends, f"{len(back)} times, after {', '.join(f'{seconds:.1f}' for seconds in back)} s")
    if left := unit.pid():
        os.kill(left, signal.SIGKILL)
    # Once the bus has seen it go: a call before that is lost with the program.
    portal.until(lambda: not unit.has_owner())
    seconds = portal.timed(read_all)
    # The delay is 5 s by now. Measured: 0.1 s, and 1.2 s on a machine busy with other work.
    portal.check("a call in the longest delay does not wait for it", seconds < 2.5, f"{seconds:.1f} s")


def notices_of_apps(unit):
    """`rouge-portal-notices`, with what only a service manager gives: the bus and the socket that start it, and
    a login session, by which it knows a program of the person's."""
    address = RUNTIME / "rouge-portal/notices"
    systemctl("start", unit.socket)
    mode = lambda path: oct(path.stat().st_mode & 0o777)
    portal.check("the socket is there without the program, and the person's alone", unit.pid() == 0 and (mode(address), mode(address.parent)) == ("0o600", "0o700"), (mode(address), mode(address.parent)))

    def call(within=5):
        connection = socket.socket(socket.AF_UNIX)
        connection.connect(str(address))
        connection.sendall(notices.ended({"method": "com.rougeos.AppNotices.Take"}))
        return connection, lambda: notices.answer(connection, within)

    started = time.monotonic()
    waiting, answered = call()
    portal.until(lambda: unit.show("ActiveState") == "active", 5)
    portal.check("the desktop's call starts it", unit.pid() != 0, f"{(time.monotonic() - started) * 1000:.0f} ms")
    unit.is_confined()
    portal.check("it holds the bus's name", unit.has_owner())
    # Nothing is there for it yet. (Refused, it would have its answer.)
    waiting.settimeout(1)
    try:
        seen = waiting.recv(4096)
    except socket.timeout:
        seen = None
    portal.check("a program of the person's is let in: its call waits", seen is None, seen)
    # (The scope alone, without the sandbox's mounts: `rouge-peer`'s own tests have those.)
    ask = f"import sys; sys.path.insert(0, {str(Path(__file__).parent)!r}); import notices, socket; c = socket.socket(socket.AF_UNIX); c.connect({str(address)!r}); print(notices.error(notices.answer(c)))"
    seen = subprocess.run(in_a_scope([sys.executable, "-B", "-c", ask], "--unit=app-flatpak-org.example.Chat-1"), env=ENVIRONMENT, capture_output=True, text=True)
    portal.check("one in the scope of a sandboxed app is refused", seen.stdout.strip() == "com.rougeos.AppNotices.NotAllowed", (seen.stdout, seen.stderr))

    # As the front end, for an app that `rouge-answers`' stand-in has a yes for.
    is_ours = unit.call(BUS, BUS, "RequestName", GLib.Variant("(su)", (portal.FRONT, 4)), "/org/freedesktop/DBus") == (1,)
    portal.check("nobody else is the front end here", is_ours)
    add = lambda id: unit.call(notices.NAME, notices.NOTIFICATION, "AddNotification", GLib.Variant("(ssa{sv})", (notices.CHAT, id, {"title": GLib.Variant("s", id)})))
    add("a")
    seen = notices.answer(waiting, 5)
    portal.check("a notice of an app that is allowed answers it", titles(seen) == ["a"], seen)

    # The desktop asks again when its call has ended without an answer.
    def comes_back(old):
        if (now := unit.pid()) == 0:
            call()
        return now not in (0, old) and unit.show("ActiveState") == "active"
    unit.is_watched(comes_back)

    os.kill(unit.pid(), signal.SIGKILL)
    portal.until(lambda: not unit.has_owner())
    seconds = portal.timed(lambda: add("b"))
    portal.check("killed: the front end's next call starts it", unit.pid() != 0, f"{seconds * 1000:.0f} ms")
    connection, answered = call()
    seen = answered()
    portal.check("and it has its socket", titles(seen) == ["b"], seen)
    print(f"      memory {int(unit.show('MemoryCurrent')) // 1024} KB, {unit.show('TasksCurrent')} threads")

    dies_at_every_start(unit, address, call, add)


def dies_at_every_start(unit, address, call, add):
    """What a call that waits gets then, and what ends it."""
    systemctl("stop", unit.name)
    unit.files[0].write_text(unit.files[0].read_text().replace(unit.command[1], "ExecStart=/bin/false"))
    unit.reload()
    started = time.monotonic()
    _, answered = call(30)
    try:
        seen = answered()
    except OSError as error:
        seen = type(error).__name__
    after = time.monotonic() - started
    # (Closed with what it had sent unread, a connection is reset.)
    ended = ("closed", "ConnectionResetError")
    portal.check("it dies at every start: the call that waits is ended", seen in ended and after < 10, f"{seen} after {after:.1f} s")
    last_start = lambda: unit.show("ExecMainStartTimestampMonotonic")
    tried = last_start()
    time.sleep(2)
    state = unit.show("ActiveState", unit.socket), last_start() == tried
    portal.check("with nobody waiting nothing is tried, and the socket stays", state == ("active", True), state)
    try:
        seen = call()[1]()
    except OSError as error:
        seen = type(error).__name__
    portal.check("the next call is one new try, and is ended too", seen in ended and last_start() != tried, (seen, tried, last_start()))
    seconds = portal.timed(lambda: portal.refused(lambda: add("c")))
    portal.check("and so does the front end", seconds < 6, f"after {seconds:.1f} s")
    unit.write(("WatchdogSec=30", "WatchdogSec=2"))
    add("d")
    seen = call()[1]()
    portal.check("mended: the next notice brings back the program and its socket", titles(seen) == ["d"], seen)


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--program", required=True, type=Path)
    parser.add_argument("--notices", required=True, type=Path)
    options = parser.parse_args()
    # A program of the person's is one that their service manager started, and so must this be.
    if f"/user@{os.getuid()}.service/" not in Path("/proc/self/cgroup").read_text():
        command = in_a_scope([sys.executable, *sys.argv])
        os.execvpe(command[0], command, ENVIRONMENT)
    # Ended from outside, it still takes its units away.
    for number in (signal.SIGTERM, signal.SIGHUP, signal.SIGINT):
        signal.signal(number, lambda *_: sys.exit(1))
    folder, address = RUNTIME / f"rouge-portal-unit-{os.getpid()}", RUNTIME / "rouge-portal"
    first = Unit("rouge-portal", portal.NAME, options.program.resolve(), f"--folder {folder}/desktop")
    second = Unit("rouge-portal-notices", notices.NAME, options.notices.resolve(), f"--answers {folder}/answers", socket=True)
    # Nothing that is somebody's is taken or replaced.
    if taken := [*first.is_there(), *second.is_there(), *[portal.FRONT] * first.has_owner(portal.FRONT), *[str(address)] * address.exists()]:
        sys.exit(f"it is here already, and not this script's: {', '.join(taken)}")
    folders, is_whole = [made for made in (folder, UNITS, SERVICES) if not made.exists()], False
    try:
        for made in folders:
            made.mkdir(parents=True)
        print("rouge-portal", flush=True)
        with first:
            desktop_portal(first)
        print("\nrouge-portal-notices", flush=True)
        answers = notices.Answers(folder / "answers")
        answers.apps = {notices.CHAT: "yes"}
        with second:
            notices_of_apps(second)
        is_whole = True
    finally:
        (address / "notices").unlink(missing_ok=True)
        shutil.rmtree(folder, ignore_errors=True)
        for made in [address, *folders]:
            # (One that is not empty has something of somebody else's in it, or is told of below.)
            with contextlib.suppress(OSError):
                made.rmdir()
        portal.until(lambda: not first.is_there() + second.is_there(), 5)
        left = [*first.is_there(), *second.is_there(), *[str(made) for made in (folder, address, *folders) if made.exists()]]
        portal.check("nothing of it is left: no file, unit, name, socket or process", not left, left)
        print(f"\n{len(portal.failures)} failed" if portal.failures else "\nall passed" if is_whole else "\nit did not come to its end", flush=True)
    sys.exit(bool(portal.failures))


main()
