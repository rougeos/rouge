#!/usr/bin/env python3
"""Launches that reach a running app (T486; docs/app-structure.md, "Launches"), in the shard's
sway session and its session bus.

The app (test/app/launches.tsx, built by behaviour.sh) writes each launch it is given to a file.
It is started in a folder whose package.json declares its id and two actions (`quit`, and `echo`
with a text), with or without `kit.runsWithoutWindow`. The session sets KIT_NEW_INSTANCE=test for
every other check; these starts unset it. The calls on the bus are made with `gdbus`, as any
process of the session may make them. Checked:

- **owns**: a started app owns its id on the session bus, and is given its own start's launch.
- **second**: a second `kit-react start --open PATH` ends with 0 and starts nothing; the running
  app is given the open, its path made absolute and normalised.
- **calls**: Activate, Open and ActivateAction from the bus reach the app as launches.
- **refused**: more than 64 URIs, a URI longer than 4096 bytes, a URI that is not a local file,
  an action the app does not export, an action's input that is not its own, and more than 10
  calls in a second are each answered with the error of its name, and none reaches the app.
- **together**: two starts at once give one process, which is given both launches.
- **quitting**: a start while the app quits (its `quit` action; no unit, so nothing restarts it)
  gives a new process that owns the name.
- **new-instance**: KIT_NEW_INSTANCE=test starts a second process that owns nothing; the launcher
  refuses --new-instance for an app that runs without a window, outside dev mode and tests.
- **ending**: a call while the app ends (its closing held) is answered with an error that says it
  did not reach the app, and the app is given nothing more.
- **handoff** (T579): the stop signal the service manager sends as the name goes, sent here the
  moment the name is seen gone, is the closing already under way: the handlers run to their end,
  one closing, status 0. So it is when the closing was itself begun by a signal; a third signal
  then ends the process at once. Calls sent to the app's own connection every 5 ms across its end
  do not keep it: it ends within the closing's time, status 0. Launcher starts sent across an
  app's end are each delivered once, in the ending process or in the one that follows it.
- **activated**: with no process, a call to the name has the bus start the app (a bus service
  file, as the image's will name its unit), holds the call until the app owns its name, and the
  app is given it; its window takes the size its package.json declares (`kit.size`, T561), with
  no `--size` on the command the bus runs.
- **kept**: an app that runs without a window, started with none, opens it on an Activate; a
  second start with none (the session's) asks nothing of it; a second start's open reaches it. The time from the call to its window's first frame is in the
  PASS line, and the cold start's to its own.
- **kept-release**: closed by the person, a kept app collects its heap once its window's tree is
  released (T541; react's release.ts): a collection RELEASE_AFTER_MS later when nothing comes
  first, none when an Activate arrives before it (its arrival holds it, before the app shows
  anything), none while the window is open, and the app's code sees no `gc` at any launch, in its
  realm or in a context it makes. Each round is judged by the time from the release's arming to
  the launch's arrival, as the app saw both; a round between the two (RELEASE_SURE_MS of either
  side) judges nothing. The collection's pause (`collect_ms`, its worst in the line) cannot fall
  while a window's frame is owed: it runs only with no window open nor claimed, a launch's arrival
  holding it. The main thread is not looked at: an app that runs without a window runs
  in the worker model only, so no code of the app runs there, and the launcher's realm on it was
  made before the flag was set and is given no `gc`.

Linux:

    python3 packages/components/test/launches.py

Each check prints PASS or FAIL with what it saw; the exit status is the number of failures."""
import json, os, signal, socket, struct, subprocess, sys, tempfile, time

HERE = os.path.dirname(os.path.abspath(__file__))
KIT = os.path.abspath(os.path.join(HERE, "..", "..", ".."))
sys.path.insert(0, HERE)
sys.path.insert(0, os.path.join(KIT, "tests", "lib"))
from behaviour import check, failures  # noqa: E402
from kitapp import CLI, NODE, PAINTER_ENV, window_rect  # noqa: E402
from painter import wait_for  # noqa: E402
from lifetime import sway_close  # noqa: E402

BUNDLE = os.path.join(HERE, "app", "dist", "launches.mjs")
ID = "com.rougeos.test.Launches"
PATH = "/com/rougeos/test/Launches"
ACTIONS = [{"name": "quit"}, {"name": "echo", "input": "text"}]
PLAIN = {"id": ID, "actions": ACTIONS}
KEPT = {"id": ID, "actions": ACTIONS, "runsWithoutWindow": True}
# The first size the bus-started app declares (kit.size, T561), not kit's default nor 400 by 300.
DECLARED_SIZE = [520, 340]
# The rate a caller is held to (kit_core::launch::MAX_PER_SECOND), per app process; every gdbus call
# of this check comes from the same control group, so the checks of one process pause past it.
PER_SECOND = 10
# The collection at rest's wait (react's release.ts, RELEASE_AFTER_MS), and how far from it a
# launch must come for its round to judge: past the wait and the collection's own 15 ms at most
# (T541, job 17), or before it by a poll's and a call's start.
RELEASE_AFTER_MS = 50
RELEASE_SURE_MS = 15
# The gaps from the window's going to the next Activate: at once (before the wait ends), past the
# wait, well past it. A round that lands between is tried again, up to RELEASE_TRIES in all.
RELEASE_GAPS_S = (0.0, 0.08, 0.3)
RELEASE_TRIES = 6


def env(**extra):
    """The session's environment, without its KIT_NEW_INSTANCE, and with `extra`."""
    e = {k: v for k, v in os.environ.items() if k != "KIT_NEW_INSTANCE"}
    e.update(extra)
    return e


class Started:
    """One `kit-react start` of the app, in its own folder."""

    def __init__(self, work, label, kit, args=(), extra=None):
        self.dir = os.path.join(work, label)
        os.makedirs(self.dir, exist_ok=True)
        with open(os.path.join(self.dir, "package.json"), "w") as f:
            json.dump({"name": "launches-" + label, "private": True, "kit": kit}, f)
        self.out = os.path.join(self.dir, "launches.jsonl")
        self.err_path = os.path.join(self.dir, "app.err")
        self.err = open(self.err_path, "a")
        self.started = time.monotonic()
        self.p = subprocess.Popen([NODE, CLI, "start", "--bundle", BUNDLE, "--size", "400x300", *args], cwd=self.dir,
                                  env=env(LAUNCHES_OUT=self.out, **PAINTER_ENV["cpu"], **(extra or {})),
                                  stdout=subprocess.DEVNULL, stderr=self.err)

    def again(self, *args, extra=None, timeout=20):
        """A second start in the same folder, to its end: its status and what it said."""
        p = subprocess.run([NODE, CLI, "start", "--bundle", BUNDLE, "--size", "400x300", *args], cwd=self.dir,
                           env=env(LAUNCHES_OUT=self.out, **(extra or {})), capture_output=True, text=True, timeout=timeout)
        return p.returncode, p.stderr.strip()

    def events(self, kind=None):
        try:
            evs = [json.loads(l) for l in open(self.out) if l.strip()]
        except OSError:
            return []
        return [e for e in evs if kind is None or e.get("event") == kind]

    def launches(self):
        return [e["launch"] for e in self.events("launch")]

    def wait_launches(self, n, timeout=10):
        return wait_for(lambda: len(self.launches()) >= n, timeout, 0.01)

    def stderr(self):
        return open(self.err_path, errors="replace").read()[-1500:]

    def alive(self):
        return self.p.poll() is None

    def stop(self):
        if self.alive():
            self.p.terminate()
            try:
                self.p.wait(5)
            except subprocess.TimeoutExpired:
                self.p.kill()


def gdbus(member, *args):
    """A call on the app's interface: its status and what gdbus said (an error's name in it)."""
    p = subprocess.run(["gdbus", "call", "--session", "--dest", ID, "--object-path", PATH, "--method",
                        f"org.freedesktop.Application.{member}", *args], capture_output=True, text=True, timeout=10)
    return p.returncode, (p.stdout + p.stderr).strip()


def owner_pid():
    p = subprocess.run(["gdbus", "call", "--session", "--dest", "org.freedesktop.DBus", "--object-path", "/org/freedesktop/DBus",
                        "--method", "org.freedesktop.DBus.GetConnectionUnixProcessID", ID], capture_output=True, text=True, timeout=10)
    if p.returncode:
        return None
    return int(p.stdout.strip().strip("(),").split()[-1].rstrip(","))


def pause():
    """Past the rate's second."""
    time.sleep(1.1)


def raw_call(sock, serial, dest, path, iface, member, sig="", body=b""):
    """One message on a bus connection, marshalled by hand (the container has no bus library for
    Python): little-endian, its header fields, its body."""
    b = bytearray(b"l\x01\x00\x01")
    pad = lambda n: b.extend(b"\0" * ((-len(b)) % n))
    def u32(v):
        pad(4)
        b.extend(struct.pack("<I", v))
    def text(v):
        u32(len(v.encode()))
        b.extend(v.encode() + b"\0")
    def sig_(v):
        b.append(len(v))
        b.extend(v.encode() + b"\0")
    u32(len(body))
    u32(serial)
    u32(0)
    start = len(b)
    for code, kind, value in [(1, "o", path), (2, "s", iface), (3, "s", member), (6, "s", dest)] + ([(8, "g", sig)] if sig else []):
        pad(8)
        b.append(code)
        sig_(kind)
        (sig_ if kind == "g" else text)(value)
    b[12:16] = struct.pack("<I", len(b) - start)
    pad(8)
    b.extend(body)
    sock.sendall(bytes(b))


def zombie_call(member="Activate"):
    """A call on a connection whose connecting process has exited and is not reaped (a zombie):
    the bus's process descriptor still names it, its group can still be read, its root cannot.
    The child connects, authenticates and says Hello, hands its socket over and exits; this
    process makes the call on it. What the bus answered, as bytes."""
    path = os.environ["DBUS_SESSION_BUS_ADDRESS"].split("unix:path=", 1)[1].split(",")[0]
    here, there = socket.socketpair(socket.AF_UNIX, socket.SOCK_STREAM)
    pid = os.fork()
    if pid == 0:
        try:
            s = socket.socket(socket.AF_UNIX, socket.SOCK_STREAM)
            s.connect(path)
            s.sendall(b"\0AUTH EXTERNAL " + str(os.getuid()).encode().hex().encode() + b"\r\n")
            s.recv(256)
            s.sendall(b"BEGIN\r\n")
            raw_call(s, 1, "org.freedesktop.DBus", "/org/freedesktop/DBus", "org.freedesktop.DBus", "Hello")
            s.settimeout(2)
            s.recv(4096)
            socket.send_fds(there, [b"x"], [s.fileno()])
        finally:
            os._exit(0)
    try:
        _, fds, _, _ = socket.recv_fds(here, 1, 1)
        wait_for(lambda: open(f"/proc/{pid}/stat").read().rsplit(")", 1)[1].split()[0] == "Z", 5, 0.01)
        s = socket.socket(fileno=fds[0])
        raw_call(s, 2, ID, PATH, "org.freedesktop.Application", member, "a{sv}", b"\0" * 8)
        s.settimeout(0.5)
        said, end = b"", time.monotonic() + 3
        while time.monotonic() < end and b"Launch." not in said and b"l\x02" not in said:
            try:
                chunk = s.recv(4096)
            except socket.timeout:
                continue
            if not chunk:
                break
            said += chunk
        s.close()
        return said
    finally:
        os.waitpid(pid, 0)


def flood(unique, every=0.005):
    """Calls to `unique` (a connection's own name) every `every` seconds, on a connection of their
    own, a method its interface does not have, until the returned function is called; the answers
    are read and dropped. That function returns how many were sent."""
    import threading
    path = os.environ["DBUS_SESSION_BUS_ADDRESS"].split("unix:path=", 1)[1].split(",")[0]
    s = socket.socket(socket.AF_UNIX, socket.SOCK_STREAM)
    s.connect(path)
    s.sendall(b"\0AUTH EXTERNAL " + str(os.getuid()).encode().hex().encode() + b"\r\n")
    s.recv(256)
    s.sendall(b"BEGIN\r\n")
    raw_call(s, 1, "org.freedesktop.DBus", "/org/freedesktop/DBus", "org.freedesktop.DBus", "Hello")
    stop, sent = threading.Event(), [0]

    def read():
        s.settimeout(0.2)
        while not stop.is_set():
            try:
                if not s.recv(65536):
                    return
            except socket.timeout:
                continue
            except OSError:
                return

    def write():
        serial = 2
        while not stop.is_set():
            try:
                raw_call(s, serial, unique, PATH, "org.freedesktop.Application", "Flood")
            except OSError:
                return
            serial += 1
            sent[0] += 1
            time.sleep(every)

    threads = [threading.Thread(target=read, daemon=True), threading.Thread(target=write, daemon=True)]
    for t in threads:
        t.start()

    def end():
        stop.set()
        for t in threads:
            t.join(2)
        s.close()
        return sent[0]
    return end


def unique_of(name):
    p = subprocess.run(["gdbus", "call", "--session", "--dest", "org.freedesktop.DBus", "--object-path", "/org/freedesktop/DBus",
                        "--method", "org.freedesktop.DBus.GetNameOwner", name], capture_output=True, text=True, timeout=10)
    return None if p.returncode else p.stdout.strip().strip("(),").strip("'")


def gv_strings(xs):
    return "[" + ", ".join("'" + x.replace("\\", "\\\\").replace("'", "\\'") + "'" for x in xs) + "]"


def plain(work):
    s = Started(work, "plain", PLAIN)
    try:
        owned = wait_for(lambda: owner_pid() == s.p.pid, 30, 0.05)
        s.wait_launches(1)
        check("launches.owns", bool(owned) and s.launches()[:1] == [{"kind": "activate"}],
              {"owner_pid": owner_pid(), "pid": s.p.pid, "launches": s.launches(), "stderr": None if owned else s.stderr()})
        if not owned:
            return

        # A second start, with a relative path and a dot-dot in it.
        os.makedirs(os.path.join(s.dir, "folder"), exist_ok=True)
        t = time.monotonic()
        code, said = s.again("--open", "folder/../folder/./x")
        ms = round((time.monotonic() - t) * 1000)
        s.wait_launches(2)
        want = {"kind": "open", "paths": [os.path.join(s.dir, "folder", "x")]}
        check("launches.second", code == 0 and s.alive() and owner_pid() == s.p.pid and s.launches()[1:2] == [want],
              {"status": code, "said": said, "start_ms": ms, "launches": s.launches()[1:], "want": want})

        # From the bus.
        before = len(s.launches())
        r = [gdbus("Activate", "{}"), gdbus("Open", "['file:///a%20b/../c', 'file://localhost/d']", "{}"),
             gdbus("ActivateAction", "echo", "[<'hello'>]", "{}")]
        s.wait_launches(before + 3)
        check("launches.calls", all(c == 0 for c, _ in r) and s.launches()[before:] == [
            {"kind": "activate"}, {"kind": "open", "paths": ["/a b/../c", "/d"]}, {"kind": "action", "name": "echo", "input": "hello"}],
            {"calls": r, "launches": s.launches()[before:]})

        # Refused, each with its name, and none reaches the app.
        pause()
        before = len(s.launches())
        cases = [
            ("too-many", "TooMany", ("Open", gv_strings([f"file:///f{i}" for i in range(65)]), "{}")),
            ("too-long", "TooLong", ("Open", gv_strings(["file:///" + "a" * 4096]), "{}")),
            ("not-a-file", "NotAFile", ("Open", "['https://example.com/']", "{}")),
            ("other-host", "NotAFile", ("Open", "['file://otherhost/etc']", "{}")),
            ("unknown-action", "UnknownAction", ("ActivateAction", "delete-everything", "[]", "{}")),
            ("bad-input", "BadInput", ("ActivateAction", "echo", "[]", "{}")),
            ("bad-escape", "BadPath", ("Open", "['file:///a%+f']", "{}")),
            ("encoded-slash", "BadPath", ("Open", "['file:///a%2Fb']", "{}")),
            ("raw-space", "BadPath", ("Open", "['file:///my report']", "{}")),
        ]
        for label, name, call in cases:
            code, said = gdbus(*call)
            check(f"launches.refused.{label}", code != 0 and f"com.rougeos.Launch.{name}" in said, {"status": code, "said": said[-200:]})
        # A caller whose connecting process is a zombie: its root cannot be read, so it is not known.
        pause()
        said = zombie_call()
        check("launches.refused.zombie", b"com.rougeos.Launch.UnknownCaller" in said,
              {"said": said.decode("latin-1")[-160:]})
        time.sleep(0.3)
        check("launches.refused.none-reached", len(s.launches()) == before, {"launches": s.launches()[before:]})

        pause()
        answers = [gdbus("ActivateAction", "echo", "[<'n%d'>]" % i, "{}") for i in range(PER_SECOND + 2)]
        fast = [i for i, (c, said) in enumerate(answers) if c != 0 and "com.rougeos.Launch.TooFast" in said]
        ok = [i for i, (c, _) in enumerate(answers) if c == 0]
        check("launches.refused.too-fast", len(ok) <= PER_SECOND and fast and ok == list(range(len(ok))),
              {"accepted": len(ok), "refused": fast, "other": [a for a in answers if a[0] != 0 and "TooFast" not in a[1]][:2]})

        # A second instance, for tests: owns nothing, and the name stays the first's.
        second = Started(work, "plain-second", PLAIN, extra={"KIT_NEW_INSTANCE": "test"})
        wait_for(lambda: "first-frame" in second.stderr() or not second.alive(), 20, 0.05)
        time.sleep(0.3)
        check("launches.new-instance", second.alive() and s.alive() and owner_pid() == s.p.pid,
              {"second_alive": second.alive(), "owner_pid": owner_pid(), "first_pid": s.p.pid, "second_pid": second.p.pid,
               "stderr": None if second.alive() else second.stderr()})
        second.stop()

        # A start while the app quits: a new process, the name's new owner.
        pause()
        code, said = gdbus("ActivateAction", "quit", "[]", "{}")
        third = Started(work, "plain-third", PLAIN)
        quit_code = s.p.wait(5) if wait_for(lambda: not s.alive(), 5, 0.01) else None
        owned = wait_for(lambda: owner_pid() == third.p.pid, 15, 0.05)
        check("launches.quitting", code == 0 and quit_code == 0 and third.alive() and bool(owned),
              {"quit_call": [code, said], "first_status": quit_code, "new_alive": third.alive(), "owner_pid": owner_pid(),
               "new_pid": third.p.pid, "stderr": None if owned else third.stderr()})
        third.stop()

        # A call while the app ends (its closing held 150 ms): known not to have reached it.
        wait_for(lambda: owner_pid() is None, 10, 0.05)
        pause()
        ending = Started(work, "plain-ending", PLAIN, extra={"LAUNCHES_SLOW_CLOSING": "1"})
        wait_for(lambda: owner_pid() == ending.p.pid, 30, 0.05)
        ending.wait_launches(1)
        gdbus("ActivateAction", "quit", "[]", "{}")
        time.sleep(0.05)
        code, said = gdbus("Activate", "{}")
        ending.p.wait(5)
        known = any(n in said for n in ("org.freedesktop.DBus.Error.ServiceUnknown", "org.freedesktop.DBus.Error.NameHasNoOwner", "com.rougeos.Launch.Ending"))
        check("launches.ending", code != 0 and known and [l["kind"] for l in ending.launches()] == ["activate", "action"],
              {"status": code, "said": said[-200:], "launches": ending.launches()})
    finally:
        s.stop()


def handoff(work):
    """The ending of an app, as its Type=dbus unit sees it (T579): the name goes first, and the
    manager's stop signal follows at once. The check plays the manager."""
    wait_for(lambda: owner_pid() is None, 10, 0.05)
    pause()
    s = Started(work, "handoff-stop", PLAIN, extra={"LAUNCHES_SLOW_CLOSING": "1", "KIT_TRACE_WINDOW": "1"})
    try:
        wait_for(lambda: owner_pid() == s.p.pid, 30, 0.05)
        s.wait_launches(1)
        gdbus("ActivateAction", "quit", "[]", "{}")
        gone = wait_for(lambda: owner_pid() is None, 5, 0.001)
        signalled = False
        if gone and s.alive():
            os.kill(s.p.pid, signal.SIGTERM)
            signalled = True
        status = s.p.wait(5) if wait_for(lambda: not s.alive(), 5, 0.01) else None
        closings, done = s.events("closing"), s.events("closing-done")
        trace = "signal-in-closing" in open(s.err_path, errors="replace").read()
        check("launches.handoff.stop-in-closing", bool(gone) and signalled and status == 0 and len(closings) == 1 and len(done) == 1 and trace,
              {"name_gone": bool(gone), "signalled": signalled, "status": status, "closing": closings, "closing_done": done,
               "traced": trace, "stderr": None if status == 0 else s.stderr()})
    finally:
        s.stop()

    # The closing begun by a signal (a person's or a tool's), and the manager's stop as the name
    # goes: that second signal is the closing under way. A third ends the process at once.
    for label, thirds in (("signal-then-stop", False), ("third-signal", True)):
        wait_for(lambda: owner_pid() is None, 10, 0.05)
        pause()
        s = Started(work, f"handoff-{label}", PLAIN, extra={"LAUNCHES_SLOW_CLOSING": "1", "KIT_TRACE_WINDOW": "1"})
        try:
            wait_for(lambda: owner_pid() == s.p.pid, 30, 0.05)
            s.wait_launches(1)
            os.kill(s.p.pid, signal.SIGTERM)
            gone = wait_for(lambda: owner_pid() is None, 5, 0.001)
            signalled = bool(gone) and s.alive()
            if signalled:
                os.kill(s.p.pid, signal.SIGTERM)
            t = time.monotonic()
            if thirds and signalled:
                time.sleep(0.02)
                signalled = s.alive()
                if signalled:
                    os.kill(s.p.pid, signal.SIGTERM)
            status = s.p.wait(5) if wait_for(lambda: not s.alive(), 5, 0.002) else None
            ms = round((time.monotonic() - t) * 1000)
            closings, done = s.events("closing"), s.events("closing-done")
            trace = "signal-in-closing" in open(s.err_path, errors="replace").read()
            if thirds:
                # Its handlers take 150 ms: cut short by the third, which came 20 ms after the second.
                ok = signalled and status == -signal.SIGTERM and len(closings) == 1 and done == [] and trace and ms < 150
            else:
                ok = signalled and status == 0 and len(closings) == 1 and len(done) == 1 and trace
            check(f"launches.handoff.{label}", bool(gone) and ok,
                  {"name_gone": bool(gone), "signalled": signalled, "status": status, "closing": closings, "closing_done": done,
                   "traced": trace, "ms_from_second": ms, "stderr": None if ok else s.stderr()})
        finally:
            s.stop()

    # Calls to the app's own connection every 5 ms, from before its quit to past its end: the
    # reading after the release is bounded (bus.rs, DRAIN_WITHIN), so the process still ends
    # within the closing's time (CLOSING_BOUND 200 ms, and HELD_MARGIN's 300 ms past it).
    wait_for(lambda: owner_pid() is None, 10, 0.05)
    pause()
    s = Started(work, "handoff-flood", PLAIN, extra={"LAUNCHES_SLOW_CLOSING": "1"})
    end = None
    try:
        wait_for(lambda: owner_pid() == s.p.pid, 30, 0.05)
        s.wait_launches(1)
        unique = unique_of(ID)
        end = flood(unique) if unique else None
        time.sleep(0.2)
        t = time.monotonic()
        code, said = gdbus("ActivateAction", "quit", "[]", "{}")
        status = s.p.wait(5) if wait_for(lambda: not s.alive(), 5, 0.002) else None
        ms = round((time.monotonic() - t) * 1000)
        time.sleep(0.2)
        sent = end() if end else 0
        end = None
        done = s.events("closing-done")
        check("launches.handoff.drain-bounded", bool(unique) and code == 0 and status == 0 and len(done) == 1 and ms <= 500 and sent > 20,
              {"unique": unique, "quit": [code, said[-200:]], "status": status, "quit_to_exit_ms": ms, "closing_done": done, "calls_sent": sent,
               "stderr": None if status == 0 else s.stderr()})
    finally:
        if end:
            end()
        s.stop()

    # Starts across the end: each with its own folder, sent 25 ms apart (under the rate a caller
    # is held to) while the app quits after the third. Each is delivered once: to the ending
    # process if it came before its closing, else (answered Ending, sent again by the launcher)
    # to the process that one of them became.
    wait_for(lambda: owner_pid() is None, 10, 0.05)
    pause()
    a = Started(work, "handoff-across", PLAIN, extra={"LAUNCHES_SLOW_CLOSING": "1"})
    starts = []
    try:
        wait_for(lambda: owner_pid() == a.p.pid, 30, 0.05)
        a.wait_launches(1)
        folders = [os.path.join(a.dir, f"f{i}") for i in range(8)]
        for f in folders:
            os.makedirs(f, exist_ok=True)
        for i, f in enumerate(folders):
            if i == 3:
                gdbus("ActivateAction", "quit", "[]", "{}")
            starts.append(subprocess.Popen([NODE, CLI, "start", "--bundle", BUNDLE, "--size", "400x300", "--open", f], cwd=a.dir,
                                           env=env(LAUNCHES_OUT=a.out, **PAINTER_ENV["cpu"]), stdout=subprocess.DEVNULL, stderr=subprocess.PIPE, text=True))
            time.sleep(0.025)
        wait_for(lambda: not a.alive(), 5, 0.01)
        owner = wait_for(owner_pid, 15, 0.05)
        wait_for(lambda: sum(1 for p in starts if p.poll() is not None) >= len(starts) - 1, 20, 0.05)
        time.sleep(0.5)
        opened = [p for l in a.launches() if l["kind"] == "open" for p in l["paths"]]
        ended = [p for p in starts if p.poll() is not None]
        staying = [p for p in starts if p.poll() is None]
        said = [p.stderr.read()[-200:] for p in ended if p.returncode != 0]
        check("launches.handoff.across-the-end", sorted(opened) == sorted(folders) and all(p.returncode == 0 for p in ended)
              and len(staying) == 1 and owner == staying[0].pid and a.p.returncode == 0,
              {"opened": [os.path.basename(p) for p in opened], "statuses": [p.returncode for p in ended], "staying": [p.pid for p in staying],
               "owner": owner, "first_status": a.p.returncode, "said": said})
    finally:
        a.stop()
        for p in starts:
            if p.poll() is None:
                p.terminate()
                try:
                    p.wait(5)
                except subprocess.TimeoutExpired:
                    p.kill()


def together(work):
    a, b = Started(work, "together", PLAIN), Started(work, "together", PLAIN)
    try:
        ended = wait_for(lambda: (not a.alive()) or (not b.alive()), 30, 0.05)
        time.sleep(1)
        alive = [x for x in (a, b) if x.alive()]
        gone = [x for x in (a, b) if not x.alive()]
        one = alive[0] if len(alive) == 1 else None
        if one:
            one.wait_launches(2, 5)
        check("launches.together", bool(ended) and len(alive) == 1 and gone[0].p.returncode == 0 and owner_pid() == one.p.pid
              and one.launches() == [{"kind": "activate"}, {"kind": "activate"}],
              {"alive": len(alive), "ended_status": [x.p.returncode for x in gone], "owner_pid": owner_pid(),
               "launches": one.launches() if one else None, "stderr": [x.stderr()[-300:] for x in (a, b)]})
    finally:
        a.stop()
        b.stop()


def kept(work):
    s = Started(work, "kept", KEPT, args=["--windowless"])
    try:
        owned = wait_for(lambda: owner_pid() == s.p.pid, 30, 0.05)
        time.sleep(0.5)
        none_at_start = s.alive() and window_rect(s.p.pid) is None and s.launches() == []
        t = time.time() * 1000
        code, said = gdbus("Activate", "{}")
        shown = wait_for(lambda: s.events("shown"), 10, 0.005)
        # From the call (gdbus's own start included, a few ms) to the window's first frame.
        outside_ms = round(shown[0]["frameAt"] - t, 1) if shown else None
        window = wait_for(lambda: window_rect(s.p.pid), 5, 0.02)
        check("launches.kept.activate", bool(owned) and none_at_start and code == 0 and bool(shown) and bool(window),
              {"owned": bool(owned), "no_window_at_start": none_at_start, "call": [code, said], "window": window,
               "handler_to_first_frame_ms": shown[0]["ms"] if shown else None, "call_to_first_frame_ms": outside_ms,
               "stderr": None if window else s.stderr()})
        code, said = s.again("--windowless")
        time.sleep(0.3)
        check("launches.kept.windowless-second", code == 0 and s.launches() == [{"kind": "activate"}],
              {"status": code, "said": said, "launches": s.launches()})
        code, said = s.again("--open", "/tmp")
        s.wait_launches(2)
        check("launches.kept.second", code == 0 and s.launches()[1:] == [{"kind": "open", "paths": ["/tmp"]}],
              {"status": code, "said": said, "launches": s.launches()})
        code, said = s.again("--new-instance")
        check("launches.kept.new-instance-refused", code == 1 and "--new-instance is refused" in said and len(said.splitlines()) == 1,
              {"status": code, "said": said[-300:]})
    finally:
        s.stop()


def kept_release(work):
    s = Started(work, "kept-release", KEPT, args=["--windowless"])
    try:
        owned = wait_for(lambda: owner_pid() == s.p.pid, 30, 0.05)
        time.sleep(0.5)
        rounds, problems = [], []
        gaps = list(RELEASE_GAPS_S)
        tries = 0
        while gaps and tries < RELEASE_TRIES and s.alive():
            tries += 1
            shown = len(s.events("shown"))
            code, said = gdbus("Activate", "{}")
            if not wait_for(lambda: len(s.events("shown")) > shown, 10, 0.005) or not wait_for(lambda: window_rect(s.p.pid), 5, 0.01):
                problems.append(f"no window on Activate: {[code, said]}")
                break
            time.sleep(0.2)
            opened = s.events("shown")[-1]["release"]
            sway_close(s.p.pid)
            wait_for(lambda: window_rect(s.p.pid) is None, 5, 0.005)
            time.sleep(gaps[0])
            launches = len(s.events("launch"))
            code, said = gdbus("Activate", "{}")
            if not wait_for(lambda: len(s.events("launch")) > launches, 5, 0.005):
                problems.append(f"the Activate did not reach the app: {[code, said]}")
                break
            arrived = s.events("launch")[-1]
            r = arrived["release"]
            gap = arrived["at"] - r["armedAt"]
            kind = "before" if gap < RELEASE_AFTER_MS - RELEASE_SURE_MS else "after" if gap > RELEASE_AFTER_MS + RELEASE_SURE_MS else "between"
            ran, held = r["ran"] - opened["ran"], r["held"] - opened["held"]
            rounds.append({"gap_s": gaps[0], "armed_to_launch_ms": gap, "kind": kind, "ran": ran, "held": held, "collect_ms": r["ms"]})
            if kind == "before" and (ran, held) != (0, 1):
                problems.append(f"a launch {gap} ms after the release's arming: {ran} ran, {held} held")
            if kind == "after" and (ran, held) != (1, 0):
                problems.append(f"a launch {gap} ms after the release's arming: {ran} ran, {held} held")
            if kind != "between":
                gaps.pop(0)
            wait_for(lambda: window_rect(s.p.pid), 5, 0.01)
            time.sleep(0.2)
            sway_close(s.p.pid)
            wait_for(lambda: window_rect(s.p.pid) is None, 5, 0.005)
            time.sleep(0.3)
        notes = [e["release"] for e in s.events() if "release" in e]
        sighted = sorted({(n["gc"], n["contextGc"]) for n in notes})
        open_ran = [e["release"]["ran"] - prev["release"]["ran"] for prev, e in zip(s.events("launch"), s.events("shown")) if "release" in prev and "release" in e]
        check("launches.kept-release", bool(owned) and not problems and not gaps and sighted == [("undefined", "undefined")]
              and not any(open_ran), {"worst_collect_ms": max([r["collect_ms"] for r in rounds] or [0]), "rounds": rounds, "unjudged_gaps_s": gaps, "gc_seen": sighted, "ran_while_opening": open_ran,
                                      "problems": problems[:3], "stderr": s.stderr()[-400:] if problems else None})
    finally:
        s.stop()


def activated(work):
    """Started by the bus for a call to its name (the image's way, without systemd here): the
    bus holds the call until the app owns its name, and the app is given it."""
    d = os.path.join(work, "activated")
    os.makedirs(d, exist_ok=True)
    with open(os.path.join(d, "package.json"), "w") as f:
        json.dump({"name": "launches-activated", "private": True, "kit": {**KEPT, "size": DECLARED_SIZE}}, f)
    out = os.path.join(d, "launches.jsonl")
    script = os.path.join(d, "start.sh")
    with open(script, "w") as f:
        f.write("#!/bin/sh\n")
        for k in ("WAYLAND_DISPLAY", "XDG_RUNTIME_DIR", "DBUS_SESSION_BUS_ADDRESS", "PATH", "HOME"):
            f.write(f"export {k}='{os.environ.get(k, '')}'\n")
        f.write(f"export LAUNCHES_OUT='{out}' RUNE_CPU_FIRST=only\nunset KIT_NEW_INSTANCE\ncd '{d}'\n")
        f.write(f"exec '{NODE}' '{CLI}' start --bundle '{BUNDLE}' --windowless 2>'{d}/app.err'\n")
    os.chmod(script, 0o755)
    services = os.path.join(os.environ["XDG_RUNTIME_DIR"], "dbus-1", "services")
    os.makedirs(services, exist_ok=True)
    service = os.path.join(services, ID + ".service")
    with open(service, "w") as f:
        f.write(f"[D-BUS Service]\nName={ID}\nExec={script}\n")
    subprocess.run(["gdbus", "call", "--session", "--dest", "org.freedesktop.DBus", "--object-path", "/org/freedesktop/DBus",
                    "--method", "org.freedesktop.DBus.ReloadConfig"], capture_output=True, timeout=10)
    pid = None
    try:
        t = time.monotonic()
        code, said = gdbus("Activate", "{}")
        ms = round((time.monotonic() - t) * 1000)
        pid = owner_pid()
        window = wait_for(lambda: pid and window_rect(pid), 10, 0.02)
        launches = wait_for(lambda: [json.loads(l)["launch"] for l in open(out) if '"launch"' in l] if os.path.exists(out) else None, 5, 0.02)
        err = open(os.path.join(d, "app.err"), errors="replace").read()[-600:] if os.path.exists(os.path.join(d, "app.err")) else None
        check("launches.activated", code == 0 and bool(pid) and bool(window) and launches == [{"kind": "activate"}],
              {"call": [code, said[-200:]], "call_ms": ms, "owner_pid": pid, "window": window, "launches": launches, "stderr": None if window else err})
        size = [window["width"], window["height"]] if window else None
        check("launches.activated.declared-size", size == DECLARED_SIZE, {"window": size, "declared": DECLARED_SIZE})
    finally:
        os.remove(service)
        if pid:
            try:
                os.kill(pid, 15)
            except OSError:
                pass
            wait_for(lambda: owner_pid() is None, 5, 0.05)


def main():
    if not os.path.exists(BUNDLE):
        print(f"FAIL launches.bundle {BUNDLE} is missing: behaviour.sh builds it")
        return 1
    with tempfile.TemporaryDirectory(prefix="launches-") as work:
        for part in (plain, handoff, together, kept, kept_release, activated):
            try:
                part(work)
            except Exception as e:  # a part that cannot run is a failure, and the others still run
                check(f"launches.{part.__name__}.ran", False, repr(e))
    return len(failures)


if __name__ == "__main__":
    sys.exit(main())
