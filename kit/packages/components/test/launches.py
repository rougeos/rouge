#!/usr/bin/env python3
"""Launches that reach a running app (T486; docs/app-structure.md, "Launches"), in the shard's
sway session and its session bus.

The app (test/app/launches.tsx, built by behaviour.sh) writes each launch it is given to a file.
It is started in a folder whose package.json declares its id, two actions (`quit`, and `echo`
with a text) and that it opens folders (`kit.opens`, T558), with or without
`kit.runsWithoutWindow`. The session sets KIT_NEW_INSTANCE=test for
every other check; these starts unset it. The calls on the bus are made with `gdbus`, as any
process of the session may make them. Checked:

- **owns**: a started app owns its id on the session bus, and is given its own start's launch.
- **second**: a second `kit-react start --open PATH` ends with 0 and starts nothing; the running
  app is given the open, its path made absolute against the start's folder and nothing folded (the
  path the bus would carry).
- **calls**: Activate, Open and ActivateAction from the bus reach the app as launches.
- **refused**: more than 64 URIs, a URI longer than 4096 bytes, a URI that is not a local file,
  an action the app does not export, an action's input that is not its own, a file to an app that
  opens folders, a path that cannot be read, and more than 10 calls in a second are each answered
  with the error of its name, and none reaches the app.
- **opens** (T558): an app that declares no kind refuses an open on the bus, and a start of it
  with `--open` ends with 1 and starts nothing; one that opens folders refuses a file from the
  command line; a folder reached through a link and `..` (`link/../x`) names the same path, as
  written, by the command line and by the bus, and the file system's folder, not the text's; an
  empty `--open`, one with no path, and a name that is not UTF-8 are each refused with their
  line; a refused open leaves the focused window as it was (with an accepted open's, beside it). On
  the bus, a name that is not UTF-8 is refused (`NotText`) with nothing of the call opened, and
  a real U+FFFD reaches the app as it is.
- **first** (T558): each visible start delivers one first launch, by the routes the others do not
  start it by: `--open` (the open), `--new-instance` beside a running process (an activate), and
  `kit-react dev` under the `.Devel` id (an activate). A relative path from a folder that is not
  the app's (`--app`) opens what it names from there, cold and to the running app, whether the
  start begins again with the allocator's pools (MALLOC_ARENA_MAX unset) or not.
- **exec** (T558): the app started by its desktop entry's Exec line, as a launcher that does not
  use the bus runs it: no path is an activate, one and two are one open each; a kind the app does
  not declare is refused, with no window, running or not; two paths to an app not running are its
  first launch.
- **together**: two starts at once give one process, which is given both launches.
- **quitting**: a start while the app quits (its `quit` action; no unit, so nothing restarts it)
  gives a new process that owns the name.
- **new-instance**: KIT_NEW_INSTANCE=test starts a second process that owns nothing; the launcher
  refuses --new-instance for an app that runs without a window, outside dev mode and tests.
- **ending**: a call while the app ends (its closing held) is answered with an error that says it
  did not reach the app, and the app is given nothing more.
- **activated**: with no process, a call to the name has the bus start the app (a bus service
  file, as the image's will name its unit), holds the call until the app owns its name, and the
  app is given it; its window takes the size its package.json declares (`kit.size`, T561), with
  no `--size` on the command the bus runs.
- **kept**: an app that runs without a window, started with none, opens it on an Activate; a
  second start with none (the session's) asks nothing of it; a second start's open reaches it. The time from the call to its window's first frame is in the
  PASS line, and the cold start's to its own.

Linux:

    python3 packages/components/test/launches.py

Each check prints PASS or FAIL with what it saw; the exit status is the number of failures."""
import json, os, socket, struct, subprocess, sys, tempfile, time

HERE = os.path.dirname(os.path.abspath(__file__))
KIT = os.path.abspath(os.path.join(HERE, "..", "..", ".."))
sys.path.insert(0, HERE)
sys.path.insert(0, os.path.join(KIT, "tests", "lib"))
from behaviour import check, failures  # noqa: E402
from kitapp import CLI, NODE, PAINTER_ENV, window_rect  # noqa: E402
from painter import wait_for  # noqa: E402

BUNDLE = os.path.join(HERE, "app", "dist", "launches.mjs")
ID = "io.rouge.test.Launches"
PATH = "/io/rouge/test/Launches"
ACTIONS = [{"name": "quit"}, {"name": "echo", "input": "text"}]
OPENS = ["inode/directory"]
PLAIN = {"id": ID, "actions": ACTIONS, "opens": OPENS}
KEPT = {"id": ID, "actions": ACTIONS, "opens": OPENS, "runsWithoutWindow": True}
# An app that declares no kind it opens.
NOTHING = {"id": ID, "actions": ACTIONS}
# The first size the bus-started app declares (kit.size, T561), not kit's default nor 400 by 300.
DECLARED_SIZE = [520, 340]
# The rate a caller is held to (kit_core::launch::MAX_PER_SECOND), per app process; every gdbus call
# of this check comes from the same control group, so the checks of one process pause past it.
PER_SECOND = 10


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


def owner_pid(name=ID):
    p = subprocess.run(["gdbus", "call", "--session", "--dest", "org.freedesktop.DBus", "--object-path", "/org/freedesktop/DBus",
                        "--method", "org.freedesktop.DBus.GetConnectionUnixProcessID", name], capture_output=True, text=True, timeout=10)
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

        # A second start, with a relative path and a dot-dot in it: passed on as written.
        os.makedirs(os.path.join(s.dir, "folder", "x"), exist_ok=True)
        t = time.monotonic()
        code, said = s.again("--open", "folder/../folder/./x")
        ms = round((time.monotonic() - t) * 1000)
        s.wait_launches(2)
        want = {"kind": "open", "paths": [s.dir + "/folder/../folder/./x"]}
        check("launches.second", code == 0 and s.alive() and owner_pid() == s.p.pid and s.launches()[1:2] == [want],
              {"status": code, "said": said, "start_ms": ms, "launches": s.launches()[1:], "want": want})

        # From the bus: folders that are there (an open is checked against them).
        base = os.path.join(work, "calls")
        for d in ("a b", "c", "d"):
            os.makedirs(os.path.join(base, d), exist_ok=True)
        with open(os.path.join(base, "note.txt"), "w") as f:
            f.write("x")
        before = len(s.launches())
        r = [gdbus("Activate", "{}"), gdbus("Open", f"['file://{base}/a%20b/../c', 'file://localhost{base}/d']", "{}"),
             gdbus("ActivateAction", "echo", "[<'hello'>]", "{}")]
        s.wait_launches(before + 3)
        check("launches.calls", all(c == 0 for c, _ in r) and s.launches()[before:] == [
            {"kind": "activate"}, {"kind": "open", "paths": [f"{base}/a b/../c", f"{base}/d"]}, {"kind": "action", "name": "echo", "input": "hello"}],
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
            # What the app opens (T558): folders, not a file; a path that is not there; a folder
            # beside a file, refused whole.
            ("a-file", "KindNotOpened", ("Open", f"['file://{base}/note.txt']", "{}")),
            ("unreadable", "Unreadable", ("Open", f"['file://{base}/not-there']", "{}")),
            ("one-of-two", "KindNotOpened", ("Open", f"['file://{base}/d', 'file://{base}/note.txt']", "{}")),
        ]
        for i, (label, name, call) in enumerate(cases):
            # Past the rate a caller is held to: twelve calls would be refused as too fast.
            if i and i % (PER_SECOND - 1) == 0:
                pause()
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


def focused_pid():
    """The process of the window sway has focused."""
    tree = json.loads(subprocess.run(["swaymsg", "-t", "get_tree", "-r"], capture_output=True, text=True, timeout=5).stdout)
    stack = [tree]
    while stack:
        n = stack.pop()
        if n.get("focused"):
            return n.get("pid")
        stack += n.get("nodes", []) + n.get("floating_nodes", [])
    return None


def start_once(folder, *args):
    """A start of the app in `folder` with `args` (text or bytes), to its end: status, what it said."""
    cmd = [NODE, CLI, "start", "--bundle", BUNDLE, "--size", "400x300", *args]
    cmd = [a if isinstance(a, bytes) else a.encode() for a in cmd]
    p = subprocess.run(cmd, cwd=folder, env=env(LAUNCHES_OUT=os.path.join(os.fsdecode(folder), "launches.jsonl")), capture_output=True, timeout=20)
    return p.returncode, p.stderr.decode(errors="replace").strip()


def opens(work):
    """T558: what an app opens (kit.opens), checked before any of its code sees an open."""
    base = os.path.join(work, "opens")
    os.makedirs(os.path.join(base, "real", "sub"))
    os.makedirs(os.path.join(base, "real", "x"))
    os.symlink(os.path.join(base, "real", "sub"), os.path.join(base, "link"))
    note = os.path.join(base, "note.txt")
    with open(note, "w") as f:
        f.write("x")
    wait_for(lambda: owner_pid() is None, 10, 0.05)

    # An app that declares nothing: a start with an open starts nothing.
    d = os.path.join(work, "opens-nothing")
    os.makedirs(d)
    with open(os.path.join(d, "package.json"), "w") as f:
        json.dump({"name": "launches-opens-nothing", "private": True, "kit": NOTHING}, f)
    code, said = start_once(d, "--open", base)
    check("launches.opens.nothing-start", code == 1 and "opens no file or folder" in said and len(said.splitlines()) == 1
          and owner_pid() is None and not os.path.exists(os.path.join(d, "launches.jsonl")),
          {"status": code, "said": said[-300:], "owner_pid": owner_pid()})
    # Running, it refuses an open on the bus.
    s = Started(work, "opens-nothing-running", NOTHING)
    try:
        wait_for(lambda: owner_pid() == s.p.pid, 30, 0.05)
        s.wait_launches(1)
        code, said = gdbus("Open", f"['file://{base}/real']", "{}")
        time.sleep(0.3)
        check("launches.opens.nothing-bus", code != 0 and "com.rougeos.Launch.OpensNothing" in said and s.launches() == [{"kind": "activate"}],
              {"status": code, "said": said[-200:], "launches": s.launches()})
    finally:
        s.stop()
    wait_for(lambda: owner_pid() is None, 10, 0.05)
    pause()

    s = Started(work, "opens-folders", PLAIN)
    other = None
    try:
        wait_for(lambda: owner_pid() == s.p.pid, 30, 0.05)
        s.wait_launches(1)
        # A file from the command line, to an app that opens folders: refused, nothing sent.
        code, said = s.again("--open", note)
        time.sleep(0.3)
        check("launches.opens.file-refused", code == 1 and "is a file, which this app does not open; it opens inode/directory" in said
              and len(said.splitlines()) == 1 and s.launches() == [{"kind": "activate"}],
              {"status": code, "said": said[-300:], "launches": s.launches()})
        # Through a link and `..`, by the command line (relative to the start's folder) and by the
        # bus: the same path, as written; the link's parent's folder, which the text's is not.
        rel = os.path.relpath(base, s.dir) + "/link/../x"
        code1, said1 = s.again("--open", rel)
        code2, said2 = gdbus("Open", f"['file://{base}/link/../x']", "{}")
        s.wait_launches(3)
        by_line, by_bus = s.dir + "/" + rel, base + "/link/../x"
        got = s.launches()[1:]
        check("launches.opens.link-dotdot", code1 == 0 and code2 == 0 and got == [{"kind": "open", "paths": [by_line]}, {"kind": "open", "paths": [by_bus]}]
              and os.path.samefile(by_line, by_bus) and os.path.samefile(by_bus, os.path.join(base, "real", "x"))
              and not os.path.exists(os.path.normpath(by_bus)),
              {"line": [code1, said1[-200:]], "bus": [code2, said2[-200:]], "launches": got, "want": [by_line, by_bus]})
        # What names no path.
        for label, args, words in [("empty", ["--open", ""], "an empty path names nothing"), ("no-path", ["--open"], "--open needs a path after it"),
                                   ("not-utf8", [b"--open", base.encode() + b"/caf\xff"], "U+FFFD"), ("a-flag", ["--open", "--windowless"], "a flag, not a path")]:
            code, said = start_once(s.dir, *args)
            check(f"launches.opens.refused.{label}", code == 1 and words in said and len(said.splitlines()) == 1, {"status": code, "said": said[-300:]})
        # Two sibling folders whose names Node reads alike: one ends in a byte that is not UTF-8,
        # the other in a real U+FFFD, each holding Item. From either, a relative path is refused
        # (the folder cannot be told from the other); an absolute one is taken.
        # The app is named by its folder in full (`--app`): from a folder whose name is not text,
        # Node cannot read a declaration in it either.
        for label, name in (("byte", b"cwd\xff"), ("char", "cwd\ufffd".encode())):
            odd = os.path.join(s.dir.encode(), name)
            os.makedirs(os.path.join(odd, b"Item"))
            code, said = start_once(odd, "--app", s.dir, "--open", "Item")
            check(f"launches.opens.refused.cwd-not-utf8.{label}", code == 1 and "may not be text" in said and len(said.splitlines()) == 1,
                  {"status": code, "said": said[-300:]})
            before = len(s.launches())
            code, said = start_once(odd, "--app", s.dir, "--open", f"{base}/real")
            s.wait_launches(before + 1)
            check(f"launches.opens.cwd-not-utf8.{label}.absolute", code == 0 and s.launches()[before:] == [{"kind": "open", "paths": [f"{base}/real"]}],
                  {"status": code, "said": said[-300:], "launches": s.launches()[before:]})
        check("launches.opens.refused.none-reached", len(s.launches()) == 5, {"launches": s.launches()[3:]})
        pause()

        # Names on the bus: one that is not UTF-8 is not text, refused by its name with nothing
        # else of the call opened; a real U+FFFD is text, delivered to the folder of that name.
        os.makedirs(os.path.join(base, "\ufffd"))
        known = len(s.launches())
        code1, said1 = gdbus("Open", f"['file://{base}/real', 'file://{base}/%FF']", "{}")
        code2, said2 = gdbus("Open", f"['file://{base}/%EF%BF%BD']", "{}")
        s.wait_launches(known + 1)
        got = s.launches()[known:]
        check("launches.opens.name.not-text", code1 != 0 and "com.rougeos.Launch.NotText" in said1 and "not text" in s.stderr()
              and all(l.get("paths") != [base + "/real"] for l in got),
              {"status": code1, "said": said1[-200:], "launches": got})
        check("launches.opens.name.replacement-char", code2 == 0 and got[-1:] == [{"kind": "open", "paths": [base + "/\ufffd"]}]
              and os.path.isdir(got[-1]["paths"][0]),
              {"status": code2, "said": said2[-200:], "launches": got})
        pause()

        # A refused open leaves the focused window as it was: another window is focused, the
        # app is sent a file; then, beside it, an accepted open (whether sway gives focus to a
        # window brought forward with no activation token is its own).
        other = Started(work, "opens-other", PLAIN, extra={"KIT_NEW_INSTANCE": "test"})
        wait_for(lambda: window_rect(other.p.pid), 20, 0.05)
        time.sleep(0.3)
        before = focused_pid()
        code, said = gdbus("Open", f"['file://{note}']", "{}")
        time.sleep(0.3)
        after = focused_pid()
        accepted, _ = gdbus("Open", f"['file://{base}/real']", "{}")
        time.sleep(0.3)
        check("launches.opens.raises-nothing", code != 0 and "KindNotOpened" in said and before == other.p.pid and after == before,
              {"refused": [code, said[-160:]], "focused_before": before, "focused_after": after, "other": other.p.pid, "app": s.p.pid,
               "after_an_accepted_open": {"status": accepted, "focused": focused_pid()}})
    finally:
        if other:
            other.stop()
        s.stop()


def first_launches(work):
    """Every visible start delivers one first launch (docs/app-structure.md, "Where they come
    from"), by the routes the other parts do not start the app by: `--open`, `--new-instance`
    beside a running one, and `kit-react dev` under the `.Devel` id."""
    folder = os.path.join(work, "first", "folder")
    os.makedirs(folder)
    wait_for(lambda: owner_pid() is None, 10, 0.05)
    s = Started(work, "first-open", PLAIN, args=("--open", folder))
    second = None
    try:
        wait_for(lambda: owner_pid() == s.p.pid, 30, 0.05)
        s.wait_launches(1)
        check("launches.first.open", s.launches() == [{"kind": "open", "paths": [folder]}], {"launches": s.launches(), "stderr": s.stderr()[-300:]})
        second = Started(work, "first-new-instance", PLAIN, args=("--new-instance",))
        second.wait_launches(1, 30)
        check("launches.first.new-instance", second.launches() == [{"kind": "activate"}] and owner_pid() == s.p.pid,
              {"launches": second.launches(), "owner_pid": owner_pid(), "first_pid": s.p.pid, "stderr": second.stderr()[-300:]})
    finally:
        if second:
            second.stop()
        s.stop()
    wait_for(lambda: owner_pid() is None, 10, 0.05)
    # A relative path, from a folder that is not the app's (`--app`), to an app that runs without
    # a window: it starts itself again with the allocator's pools when MALLOC_ARENA_MAX is unset,
    # in the app's folder, and opens what the person named from theirs; with it set, it does not.
    for label, arenas in (("again", None), ("once", "4")):
        top = os.path.join(work, "first-relative-" + label)
        app, elsewhere = os.path.join(top, "app"), os.path.join(top, "elsewhere")
        os.makedirs(app)
        for f_ in ("f1", "f2"):
            os.makedirs(os.path.join(elsewhere, f_))
        with open(os.path.join(app, "package.json"), "w") as f:
            json.dump({"name": "launches-relative", "private": True, "kit": KEPT}, f)
        out = os.path.join(app, "launches.jsonl")
        e = env(LAUNCHES_OUT=out, **PAINTER_ENV["cpu"])
        e.pop("MALLOC_ARENA_MAX", None)
        if arenas:
            e["MALLOC_ARENA_MAX"] = arenas
        cmd = [NODE, CLI, "start", "--app", os.path.relpath(app, elsewhere), "--bundle", BUNDLE, "--size", "400x300"]
        got = lambda: [json.loads(l)["launch"] for l in open(out) if '"launch"' in l] if os.path.exists(out) else []
        p = subprocess.Popen(cmd + ["--open", "f1"], cwd=elsewhere, env=e, stdout=subprocess.DEVNULL, stderr=open(os.path.join(top, "app.err"), "w"))
        try:
            wait_for(lambda: got() or p.poll() is not None, 30, 0.02)
            pid = owner_pid()
            try:
                pools = next((v.split(b"=", 1)[1].decode() for v in open(f"/proc/{pid}/environ", "rb").read().split(b"\0") if v.startswith(b"MALLOC_ARENA_MAX=")), None)
            except (OSError, TypeError):
                pools = None
            check(f"launches.first.relative.{label}.cold", got() == [{"kind": "open", "paths": [elsewhere + "/f1"]}] and pid == p.pid and pools == (arenas or "2"),
                  {"launches": got(), "pid": pid, "start_pid": p.pid, "pools": pools, "stderr": open(os.path.join(top, "app.err"), errors="replace").read()[-300:]})
            r = subprocess.run(cmd + ["--files", "f2"], cwd=elsewhere, env=e, capture_output=True, text=True, timeout=20)
            wait_for(lambda: len(got()) >= 2, 10, 0.02)
            check(f"launches.first.relative.{label}.running", r.returncode == 0 and got()[1:] == [{"kind": "open", "paths": [elsewhere + "/f2"]}],
                  {"status": r.returncode, "said": r.stderr[-300:], "launches": got()[1:]})
        finally:
            p.terminate()
            try:
                p.wait(5)
            except subprocess.TimeoutExpired:
                p.kill()
        wait_for(lambda: owner_pid() is None, 10, 0.05)
        pause()
    # `--app` through a link and `..`, relative and absolute: the app the system's folder holds
    # (the link followed, then `..`), not the one the text names, with the second start and
    # without it.
    top = os.path.join(work, "first-app-link")
    caller, actual = os.path.join(top, "caller"), os.path.join(top, "actual")
    os.makedirs(os.path.join(actual, "leaf"))
    os.makedirs(caller)
    os.symlink(os.path.join(actual, "leaf"), os.path.join(caller, "link"))
    decoy = ID + "Lexical"
    for d_, kit in ((os.path.join(actual, "app"), KEPT), (os.path.join(caller, "app"), {**KEPT, "id": decoy})):
        os.makedirs(d_)
        with open(os.path.join(d_, "package.json"), "w") as f:
            json.dump({"name": "launches-app-link", "private": True, "kit": kit}, f)
    for how, app_arg in (("relative", "link/../app"), ("absolute", caller + "/link/../app")):
        for label, arenas in (("again", None), ("once", "4")):
            e = env(LAUNCHES_OUT=os.path.join(top, f"{how}-{label}.jsonl"), **PAINTER_ENV["cpu"])
            e.pop("MALLOC_ARENA_MAX", None)
            if arenas:
                e["MALLOC_ARENA_MAX"] = arenas
            p = subprocess.Popen([NODE, CLI, "start", "--app", app_arg, "--bundle", BUNDLE, "--size", "400x300"], cwd=caller, env=e,
                                 stdout=subprocess.DEVNULL, stderr=open(os.path.join(top, f"{how}-{label}.err"), "w"))
            try:
                owner = wait_for(lambda: owner_pid() or owner_pid(decoy) or (p.poll() is not None and -1), 30, 0.05)
                check(f"launches.first.app-link.{how}.{label}", owner == p.pid and owner_pid(ID) == p.pid and owner_pid(decoy) is None,
                      {"owner": owner, "pid": p.pid, "decoy_owner": owner_pid(decoy),
                       "stderr": open(os.path.join(top, f"{how}-{label}.err"), errors="replace").read()[-300:]})
            finally:
                p.terminate()
                try:
                    p.wait(5)
                except subprocess.TimeoutExpired:
                    p.kill()
            wait_for(lambda: owner_pid() is None and owner_pid(decoy) is None, 10, 0.05)
    # Dev mode: the app's id with `.Devel`, one process too.
    d = os.path.join(work, "first-dev")
    os.makedirs(d)
    with open(os.path.join(d, "package.json"), "w") as f:
        json.dump({"name": "launches-first-dev", "private": True, "kit": PLAIN}, f)
    out = os.path.join(d, "launches.jsonl")
    p = subprocess.Popen([NODE, CLI, "dev", "--entry", os.path.join(HERE, "app", "launches.tsx"), "--css", os.path.join(HERE, "app", "app.css"),
                          "--size", "400x300"], cwd=d, env=env(LAUNCHES_OUT=out, **PAINTER_ENV["cpu"]),
                         stdout=subprocess.DEVNULL, stderr=open(os.path.join(d, "app.err"), "w"))
    try:
        got = lambda: [json.loads(l)["launch"] for l in open(out) if '"launch"' in l] if os.path.exists(out) else []
        wait_for(lambda: got() or p.poll() is not None, 60, 0.05)
        check("launches.first.dev", got() == [{"kind": "activate"}] and owner_pid(ID + ".Devel") == p.pid,
              {"launches": got(), "owner_pid": owner_pid(ID + ".Devel"), "pid": p.pid,
               "stderr": open(os.path.join(d, "app.err"), errors="replace").read()[-300:]})
    finally:
        p.terminate()
        try:
            p.wait(5)
        except subprocess.TimeoutExpired:
            p.kill()


def exec_line(work):
    """T558: the app started by its desktop entry's Exec line (`kit-react service-files`), as a
    launcher that does not use the bus runs it, with the paths it opens in place of `%F`: none is
    an activate, one or two are one open of them all, a kind the app does not declare is refused
    with no window, running or not."""
    app, out = os.path.join(work, "exec-app"), os.path.join(work, "exec-files")
    os.makedirs(app)
    with open(os.path.join(app, "package.json"), "w") as f:
        json.dump({"name": "launches-exec", "private": True, "kit": PLAIN}, f)
    a, b_, note = (os.path.join(work, "exec", n) for n in ("a", "b", "note.txt"))
    os.makedirs(a)
    os.makedirs(b_)
    with open(note, "w") as f:
        f.write("x")
    made = subprocess.run([NODE, CLI, "service-files", "--installed", app, "--bundle", BUNDLE, "--launcher", CLI, "--out", out],
                          cwd=app, capture_output=True, text=True, timeout=20)
    entry = open(os.path.join(out, "applications", ID + ".desktop")).read() if made.returncode == 0 else ""
    line = next((l[5:] for l in entry.splitlines() if l.startswith("Exec=")), "")
    check("launches.exec.entry", line.endswith(" --files %F") and f"MimeType={OPENS[0]};" in entry, {"exec": line, "said": made.stderr[-200:]})
    if not line.endswith(" --files %F"):
        return
    launches_out = os.path.join(app, "launches.jsonl")

    def run(*paths, wait=True):
        """The Exec line with `paths` for %F, run as a launcher runs it (its program, the launcher,
        by Node): a Popen, or its end when `wait`."""
        argv = [NODE] + [t for tok in line.split() for t in (paths if tok == "%F" else (tok,))]
        e = env(LAUNCHES_OUT=launches_out, **PAINTER_ENV["cpu"])
        if wait:
            p = subprocess.run(argv, cwd=work, env=e, capture_output=True, text=True, timeout=20)
            return p.returncode, p.stderr.strip()
        return subprocess.Popen(argv, cwd=work, env=e, stdout=subprocess.DEVNULL, stderr=open(os.path.join(app, "app.err"), "a"))

    def launches():
        try:
            return [json.loads(l)["launch"] for l in open(launches_out) if '"launch"' in l]
        except OSError:
            return []

    wait_for(lambda: owner_pid() is None, 10, 0.05)
    # Not running: a kind it does not declare starts nothing.
    code, said = run(note)
    check("launches.exec.refused-cold", code == 1 and "is a file, which this app does not open" in said and owner_pid() is None and not launches(),
          {"status": code, "said": said[-300:], "owner_pid": owner_pid()})
    p = run(wait=False)
    try:
        wait_for(lambda: owner_pid() == p.pid, 30, 0.05)
        wait_for(lambda: len(launches()) >= 1, 10, 0.01)
        check("launches.exec.none", launches() == [{"kind": "activate"}], {"launches": launches()})
        c1, s1 = run(a)
        c2, s2 = run(a, b_)
        wait_for(lambda: len(launches()) >= 3, 10, 0.01)
        check("launches.exec.one-and-two", c1 == 0 and c2 == 0 and launches()[1:] == [{"kind": "open", "paths": [a]}, {"kind": "open", "paths": [a, b_]}],
              {"one": [c1, s1[-200:]], "two": [c2, s2[-200:]], "launches": launches()[1:]})
        c3, s3 = run(a, note)
        time.sleep(0.3)
        check("launches.exec.refused-running", c3 == 1 and "is a file, which this app does not open" in s3 and len(launches()) == 3,
              {"status": c3, "said": s3[-300:], "launches": launches()[3:]})
    finally:
        p.terminate()
        try:
            p.wait(5)
        except subprocess.TimeoutExpired:
            p.kill()
    wait_for(lambda: owner_pid() is None, 10, 0.05)
    pause()
    # Not running, two folders: the start's first launch is the open of both, not an activate.
    os.remove(launches_out)
    q = run(a, b_, wait=False)
    try:
        wait_for(lambda: len(launches()) >= 1, 30, 0.01)
        time.sleep(0.3)
        check("launches.exec.two-cold", launches() == [{"kind": "open", "paths": [a, b_]}], {"launches": launches(), "alive": q.poll() is None})
    finally:
        q.terminate()
        try:
            q.wait(5)
        except subprocess.TimeoutExpired:
            q.kill()
    wait_for(lambda: owner_pid() is None, 10, 0.05)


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


def from_bus(work):
    """Started by the bus with `--from-bus`, as the image's unit starts an app (T558, step 4): the
    call the bus holds is the app's first launch, and the start waits for it before any of the
    app's code runs. A refused open answers the error, shows nothing and evaluates no bundle; an
    accepted one opens; a start with no call (one of its unit by hand) acts as `activate`."""
    d = os.path.join(work, "from-bus")
    os.makedirs(d, exist_ok=True)
    with open(os.path.join(d, "package.json"), "w") as f:
        json.dump({"name": "launches-from-bus", "private": True, "kit": PLAIN}, f)
    base = os.path.join(work, "from-bus-paths")
    os.makedirs(os.path.join(base, "folder"), exist_ok=True)
    note = os.path.join(base, "note.txt")
    with open(note, "w") as f:
        f.write("a note\n")
    out = os.path.join(d, "launches.jsonl")
    script = os.path.join(d, "start.sh")
    with open(script, "w") as f:
        f.write("#!/bin/sh\n")
        for k in ("WAYLAND_DISPLAY", "XDG_RUNTIME_DIR", "DBUS_SESSION_BUS_ADDRESS", "PATH", "HOME"):
            f.write(f"export {k}='{os.environ.get(k, '')}'\n")
        f.write(f"export LAUNCHES_OUT='{out}' RUNE_CPU_FIRST=only KIT_TRACE_LAUNCH=1\nunset KIT_NEW_INSTANCE\ncd '{d}'\n")
        f.write(f"exec '{NODE}' '{CLI}' start --bundle '{BUNDLE}' --size 400x300 --from-bus 2>>'{d}/app.err'\n")
    os.chmod(script, 0o755)
    services = os.path.join(os.environ["XDG_RUNTIME_DIR"], "dbus-1", "services")
    os.makedirs(services, exist_ok=True)
    service = os.path.join(services, ID + ".service")
    with open(service, "w") as f:
        f.write(f"[D-BUS Service]\nName={ID}\nExec={script}\n")
    subprocess.run(["gdbus", "call", "--session", "--dest", "org.freedesktop.DBus", "--object-path", "/org/freedesktop/DBus",
                    "--method", "org.freedesktop.DBus.ReloadConfig"], capture_output=True, timeout=10)

    def events():
        try:
            return [json.loads(l) for l in open(out) if l.strip()]
        except OSError:
            return []

    def first_calls():
        try:
            return [json.loads(l) for l in open(os.path.join(d, "app.err"), errors="replace") if '"first-call"' in l]
        except OSError:
            return []

    def stop():
        pid = owner_pid()
        if pid:
            try:
                os.kill(pid, 15)
            except OSError:
                pass
        wait_for(lambda: owner_pid() is None, 5, 0.05)

    try:
        # A refused open, the app not running: the bus starts it for the call, which is answered.
        code, said = gdbus("Open", f"['file://{note}']", "{}")
        gone = wait_for(lambda: owner_pid() is None, 5, 0.02)
        time.sleep(0.3)
        check("launches.from-bus.refused", code != 0 and "KindNotOpened" in said and bool(gone) and events() == [],
              {"call": [code, said[-200:]], "ended": bool(gone), "app": events(), "first_call": first_calls()[-1:]})

        # An accepted open: the call is the app's one launch (not an activate before it).
        code, said = gdbus("Open", f"['file://{base}/folder']", "{}")
        pid = owner_pid()
        window = wait_for(lambda: pid and window_rect(pid), 10, 0.02)
        got = wait_for(lambda: [e["launch"] for e in events() if e.get("event") == "launch"] or None, 5, 0.02)
        check("launches.from-bus.accepted", code == 0 and bool(window) and got == [{"kind": "open", "paths": [f"{base}/folder"]}],
              {"call": [code, said[-200:]], "window": window, "launches": got, "first_call": first_calls()[-1:]})
        stop()

        # No call: the unit started by hand. The start acts as `activate` once the bound is past.
        before = len([e for e in events() if e.get("event") == "launch"])
        t = time.monotonic()
        p = subprocess.Popen([script], stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
        pid = wait_for(owner_pid, 10, 0.02)
        window = wait_for(lambda: pid and window_rect(pid), 10, 0.02)
        ms = round((time.monotonic() - t) * 1000)
        # The window opens with the app's start; the launch is written as the app handles it.
        wait_for(lambda: len([e for e in events() if e.get("event") == "launch"]) > before, 5, 0.02)
        got = [e["launch"] for e in events() if e.get("event") == "launch"][before:]
        fc = first_calls()[-1:]
        check("launches.from-bus.no-call", bool(window) and got == [{"kind": "activate"}] and bool(fc) and fc[0].get("came_ms") is None,
              {"window": window, "launches": got, "start_to_window_ms": ms, "first_call": fc})
        stop()
        try:
            p.wait(5)
        except subprocess.TimeoutExpired:
            p.kill()
    finally:
        os.remove(service)
        stop()


def main():
    if not os.path.exists(BUNDLE):
        print(f"FAIL launches.bundle {BUNDLE} is missing: behaviour.sh builds it")
        return 1
    with tempfile.TemporaryDirectory(prefix="launches-") as work:
        for part in (plain, together, kept, opens, first_launches, exec_line, activated, from_bus):
            try:
                part(work)
            except Exception as e:  # a part that cannot run is a failure, and the others still run
                check(f"launches.{part.__name__}.ran", False, repr(e))
    return len(failures)


if __name__ == "__main__":
    sys.exit(main())
