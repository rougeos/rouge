#!/usr/bin/env python3
"""A kept app that keeps crashing, and `kit-react did-not-start` beside its next start (T714), in the
real user manager and on the real session bus. Run by kept-app.sh, which sets both up: the unit is the
one service-files.mjs writes, the helper the image's script with the built native module, and the app
this file's `stand-in`, which owns its name or dies before it as a file says.

`did-not-start` is held, where a case says so, by a gate in the check's own launcher, before the
shipped script is run: the helper itself is as shipped.

Prints a PASS or FAIL line a check, NOTE lines for what is measured, and a last line with the counts.
"""
import fcntl, json, os, random, subprocess, sys, time

from gi.repository import Gio, GLib

ID = "com.example.Kept"
PATH = "/" + ID.replace(".", "/")
UNIT = f"app-{ID}.service"
DIR = os.path.join(os.environ["XDG_RUNTIME_DIR"], "kept")
FAULT = os.environ.get("KEPT_FAULT", "")
NOT_STARTED = "com.rougeos.Launch.DidNotStart"
NO_REPLY = "org.freedesktop.DBus.Error.NoReply"


def path(name):
    return os.path.join(DIR, name)


def write(name, text=""):
    with open(path(name), "w") as f:
        f.write(text)


def read(name, otherwise=""):
    try:
        with open(path(name)) as f:
            return f.read()
    except FileNotFoundError:
        return otherwise


def log(**line):
    with open(path("log"), "a") as f:
        f.write(json.dumps(line) + "\n")


# The app. `mode`: how many of the next runs die before they own the name (-1: all). `slow`: seconds a
# run that lives takes to own it.
def stand_in():
    bus = Gio.bus_get_sync(Gio.BusType.SESSION)
    me = bus.get_unique_name()
    dies = int(read("mode", "0"))
    if dies > 0:
        write("mode", str(dies - 1))
    lock = open(path("lock"), "w")
    try:
        fcntl.flock(lock, fcntl.LOCK_EX | fcntl.LOCK_NB)
    except BlockingIOError:
        log(what="overlap")
    log(what="begun", run=me, dies=dies != 0)
    # On the bus, so that the check sees it in order with who owns the name.
    bus.emit_signal(None, "/kept/check", "com.example.Check", "Begun", GLib.Variant("(b)", (dies != 0,)))
    bus.flush_sync()
    if dies != 0:
        sys.exit(1)
    time.sleep(float(read("slow", "0")))
    interface = Gio.DBusNodeInfo.new_for_xml(
        '<node><interface name="org.freedesktop.Application">'
        '<method name="Activate"><arg type="a{sv}" direction="in"/></method></interface></node>'
    ).interfaces[0]

    def called(*args):
        args[-1].return_value(None)

    bus.register_object(PATH, interface, called, None, None)
    (got,) = bus.call_sync("org.freedesktop.DBus", "/org/freedesktop/DBus", "org.freedesktop.DBus", "RequestName",
                           GLib.Variant("(su)", (ID, 4)), None, Gio.DBusCallFlags.NONE, -1, None).unpack()
    if got != 1:
        log(what="refused", run=me)
        sys.exit(0)
    loop = GLib.MainLoop()
    GLib.unix_signal_add(GLib.PRIORITY_DEFAULT, 15, loop.quit)
    loop.run()


# The check.
passed = failed = 0
events = []  # ("begun", run, dies) and ("owner", new owner or ""), in the bus's order
violations = []  # the helper, holding the name once the next start had begun
overlaps = []
bus = None


def check(name, is_so, said=""):
    global passed, failed
    if is_so:
        passed += 1
    else:
        failed += 1
    print(f"{'PASS' if is_so else 'FAIL'} kept-app.{name}{': ' + said if said else ''}", flush=True)


def note(text):
    print(f"NOTE kept-app: {text}", flush=True)


def pump(until, within):
    end = time.monotonic() + within
    context = GLib.MainContext.default()
    while True:
        while context.iteration(False):
            pass
        if until():
            return True
        if time.monotonic() > end:
            return False
        time.sleep(0.005)


def settle(seconds=0.3):
    pump(lambda: False, seconds)


def ctl(*args):
    return subprocess.run(["systemctl", "--user", *args], capture_output=True, text=True, timeout=30).stdout.strip()


def show(prop):
    return ctl("show", UNIT, "-p", prop, "--value")


def runs():
    return [e for e in events if e[0] == "begun"]


def stand_ins():
    return {e[1] for e in runs()}


def owner():
    return next((e[1] for e in reversed(events) if e[0] == "owner"), "")


def app_is_up():
    return owner() in stand_ins()


def helper_takes():
    return [e for e in events if e[0] == "owner" and e[1] and e[1] not in stand_ins()]


def judge():
    """Looks through what was seen for the helper beside a start: it owns the name as a run begins, or
    takes it after a run has begun that does not die by itself, before that run has it."""
    held, starting = "", None
    for e in events:
        if e[0] == "begun":
            if held and held not in stand_ins():
                violations.append(f"the helper {held} held the name as {e[1]} began")
            starting = None if e[2] else e[1]
        else:
            held = e[1]
            if held == starting:
                starting = None
            elif held and held not in stand_ins() and starting:
                violations.append(f"the helper {held} took the name after {starting} had begun")
    for line in read("log").splitlines():
        if json.loads(line)["what"] in ("overlap", "refused"):
            overlaps.append(line)


def reset(dies=0, slow=0):
    """The unit stopped and forgotten, its helper over, and the app's next runs as said."""
    write("mode", "0")
    for name in ("gate", "held", "stops"):
        if os.path.exists(path(name)):
            os.remove(path(name))
    ctl("stop", UNIT)
    ctl("reset-failed", UNIT)
    pump(lambda: not owner(), 5)
    settle(0.1)
    judge()
    events.clear()
    write("log")
    write("mode", str(dies))
    write("slow", str(slow))


def drop_in(*lines):
    folder = os.path.expanduser(f"~/.config/systemd/user/{UNIT}.d")
    os.makedirs(folder, exist_ok=True)
    faults = {"norestart": ["Restart=no"], "detached": ["KillMode=process"], "nohelper": ["ExecStopPost="]}
    with open(os.path.join(folder, "check.conf"), "w") as f:
        f.write("\n".join(["[Service]", *lines, *faults.get(FAULT, [])]) + "\n")
    ctl("daemon-reload")


# Waits of a few tens of milliseconds, for the cases that sit through them.
def short_waits():
    drop_in("RestartSec=50ms", "RestartMaxDelaySec=500ms")


# A first wait of 100 ms and then the shipped longest, 30 s: a long wait in two crashes.
def long_waits():
    drop_in("RestartSec=100ms", "RestartSteps=1")


class Press:
    """A call to the app's name, as a press on its icon: the bus has the unit started if nobody has it."""

    def __init__(self):
        self.answer = None
        self.ms = None
        self.at = time.monotonic()
        bus.call(ID, PATH, "org.freedesktop.Application", "Activate", GLib.Variant("(a{sv})", ({},)), None,
                 Gio.DBusCallFlags.NONE, 8000, None, self.done)

    def done(self, connection, result):
        self.ms = (time.monotonic() - self.at) * 1000
        try:
            connection.call_finish(result)
            self.answer = "started"
        except GLib.Error as e:
            name = Gio.DBusError.get_remote_error(e)
            self.answer = {NOT_STARTED: "did-not-start", NO_REPLY: "no-reply"}.get(name, name or e.message)

    def __str__(self):
        return f"{self.answer} in {self.ms:.0f} ms" if self.ms is not None else "no answer"


def answered(*presses, also=()):
    pump(lambda: all(p.answer for p in presses), 10)
    return all(p.answer in ("started", "did-not-start", *also) and p.ms < 5000 for p in presses)


def in_long_wait():
    """An app that dies at each start, until the manager waits its longest before the next."""
    reset(dies=-1)
    long_waits()
    ctl("start", "--no-block", UNIT)
    pump(lambda: len(runs()) >= 2 and show("SubState") == "auto-restart", 10)
    settle(1)
    return f"{show('SubState')}, next restart {show('RestartUSecNext')}, {len(runs())} runs"


def press_in_long_wait(name, count):
    state = in_long_wait()
    check(f"{name}.was-waiting", state == "auto-restart, next restart 30s, 2 runs", state)
    write("mode", "0")
    at = time.monotonic()
    presses = [] if FAULT == "nopress" else [Press() for _ in range(count)]
    up = pump(lambda: app_is_up() and all(p.answer for p in presses), 2)
    ms = (time.monotonic() - at) * 1000
    check(f"{name}.starts-at-once", up and all(p.answer == "started" for p in presses),
          f"the app {'runs' if app_is_up() else 'does not run'} {ms:.0f} ms after the press (bound 2000 ms); "
          + ", ".join(map(str, presses)))
    settle(0.5)
    check(f"{name}.one-start", len(runs()) == 3, f"{len(runs()) - 2} starts")


def crash():
    ctl("kill", "--kill-whom=main", "-s", "KILL", UNIT)
    pump(lambda: not owner(), 5)


def cases():
    reset()
    got = [show(p) for p in ("Type", "Restart", "RestartUSec", "RestartSteps", "RestartMaxDelayUSec")]
    check("shipped-waits", got == ["dbus", "on-failure", "1s", "5", "30s"], " ".join(got))
    first = Press()
    check("input-arrives", answered(first) and first.answer == "started" and app_is_up(), str(first))

    # The two racing: a start that dies, and 50 ms after its helper's stop a next one that takes a second
    # to own the name, so that a helper still about would find the name free.
    reset(dies=1, slow=1)
    short_waits()
    ctl("start", "--no-block", UNIT)
    pump(app_is_up, 6)
    seen = ["begun" if e[0] == "begun" else "free" if not e[1] else "app" if e[1] in stand_ins() else "helper"
            for e in events]
    check("beside.helper-gone-before-next-start", seen == ["begun", "helper", "free", "begun", "app"], " ".join(seen))

    # Ten deaths before the name, then back by itself.
    reset(dies=10)
    short_waits()
    at = time.monotonic()
    ctl("start", "--no-block", UNIT)
    back = pump(app_is_up, 20)
    check("ten.comes-back", back and len(runs()) == 11,
          f"{len(runs())} runs, {'up' if app_is_up() else 'not up'} after {time.monotonic() - at:.1f} s")
    check("ten.helper-each-time", len(helper_takes()) == 10, f"the helper had the name {len(helper_takes())} times")

    press_in_long_wait("press", 1)
    press_in_long_wait("two-presses", 2)

    # What a good run leaves of the waits, measured and said: no start between cleared the counter.
    before = len(helper_takes())
    crash()
    pump(lambda: show("SubState") == "auto-restart", 3)
    note(f"after a run that was up, a crash: {show('SubState')}, restarts so far {show('NRestarts')}, "
         f"next one in {show('RestartUSecNext')} (the first is 100 ms here)")
    press = Press()
    check("after-crash.press-starts", answered(press) and press.answer == "started", str(press))
    check("after-crash.no-helper", len(helper_takes()) == before, f"{len(helper_takes()) - before} times")

    reset()
    short_waits()
    ctl("start", UNIT)
    pump(app_is_up, 5)
    crash()
    check("had-name.comes-back", pump(app_is_up, 5) and len(runs()) == 2, f"{len(runs())} runs")

    # A press while the helper is about to run, after a start that failed.
    reset(dies=-1)
    long_waits()
    write("gate")
    one = Press()
    held = pump(lambda: os.path.exists(path("held")), 5)
    check("gate.held", held)
    two = Press()
    settle()
    write("mode", "0")
    if held:
        os.remove(path("gate"))
    check("gate.answered", answered(one, two), f"{one}; {two}")
    # Once the helper has gone: a call in its last moment is told that there is no answer.
    pump(lambda: not owner(), 5)
    three = Press()
    check("gate.press-after", answered(three) and three.answer == "started", str(three))

    # The same after a crash of an app that was up: the press is for the next run, not the helper's.
    reset()
    short_waits()
    ctl("start", UNIT)
    pump(app_is_up, 5)
    write("gate")
    crash()
    held = pump(lambda: os.path.exists(path("held")), 5)
    press = Press()
    settle()
    if held:
        os.remove(path("gate"))
    ok = answered(press)
    check("gate.had-name", held and ok and press.answer == "started" and len(runs()) == 2 and not helper_takes(),
          f"{'held' if held else 'the helper was not held'}, {press}, {len(runs())} runs, {show('SubState')}, "
          f"stops {read('stops').split()}, "
          f"the helper had the name {len(helper_takes())} times")

    # And at moments of no one's choosing.
    seed = random.randrange(1 << 30)
    chance = random.Random(seed)
    tally, bad = {}, []
    short_waits()
    for i in range(20):
        reset(dies=-1)
        one = Press()
        settle(chance.uniform(0, 0.25))
        if chance.random() < 0.5:
            write("mode", "0")
        two = Press()
        # `no-reply`: the call reached the helper as it was ending, the app's answer not known
        # (app-lifetime.md, section 4). No run here dies with a call in hand.
        if not answered(one, two, also=("no-reply",)):
            bad.append(f"round {i}: {one}; {two}")
        for p in (one, two):
            tally[p.answer] = tally.get(p.answer, 0) + 1
        if bad:
            break  # a call that hangs takes its 8 s in every round
    check("rounds.answered", not bad, "; ".join(bad) or f"20 rounds (seed {seed}): {tally}")

    reset()
    check("helper.never-once-next-began", not violations, "; ".join(violations[:3]))
    check("app.never-twice", not overlaps, "; ".join(overlaps[:3]))


def main():
    global bus
    os.makedirs(DIR, exist_ok=True)
    if FAULT == "detached":
        write("detach")
    bus = Gio.bus_get_sync(Gio.BusType.SESSION)
    bus.signal_subscribe("org.freedesktop.DBus", "org.freedesktop.DBus", "NameOwnerChanged", None, ID,
                         Gio.DBusSignalFlags.NONE, lambda *a: events.append(("owner", a[5][2])))
    bus.signal_subscribe(None, "com.example.Check", "Begun", "/kept/check", None, Gio.DBusSignalFlags.NONE,
                         lambda *a: events.append(("begun", a[1], a[5][0])))
    note(f"systemd {ctl('--version').split()[1]}{', with the fault ' + FAULT if FAULT else ''}")
    cases()
    print(f"kept-app: {passed} passed, {failed} failed", flush=True)
    sys.exit(0 if failed == 0 and passed > 0 else 1)


if __name__ == "__main__":
    stand_in() if sys.argv[1:] == ["stand-in"] else main()
