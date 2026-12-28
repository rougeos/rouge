"""rouge-menus against stand-in apps on a private bus (T741).

    python3 tests/menus.py TARGET_DIR

TARGET_DIR holds the programs of kit-system-fake-menus (cargo's release folder). The
control groups of the apps' processes are a file (KIT_FAKE_GROUPS). Prints one PASS or FAIL line a
case, and exits non-zero on any FAIL.
"""
import json, os, queue, signal, socket, subprocess, sys, tempfile, threading, time

from gi.repository import Gio, GLib

target = sys.argv[1]
failed = 0
REGISTRAR = "com.canonical.AppMenu.Registrar"
READER = "com.rougeos.Menus"
DENIED = "org.freedesktop.DBus.Error.AccessDenied"


def report(ok, name, detail=""):
    global failed
    print(f"{'PASS' if ok else 'FAIL'} menus.{name}{': ' + str(detail)[:400] if detail != '' else ''}", flush=True)
    failed += not ok


class Lines:
    """A process's lines, in and out."""

    def __init__(self, args, env, stderr=None):
        self.proc = subprocess.Popen(args, stdin=subprocess.PIPE, stdout=subprocess.PIPE, stderr=stderr, env=env)
        # Read all along, as the shell does: a full pipe would hold the process up.
        self.lines = queue.SimpleQueue()
        threading.Thread(target=self.read, daemon=True).start()

    def read(self):
        for line in self.proc.stdout:
            self.lines.put(line.decode().rstrip("\n"))
        self.lines.put(None)

    def next(self, timeout=10.0):
        """The next line, or None when none comes in time, or it has ended."""
        try:
            line = self.lines.get(timeout=max(timeout, 0))
        except queue.Empty:
            return None
        if line is None:
            self.lines.put(None)
        return line

    def say(self, message):
        self.proc.stdin.write((json.dumps(message) + "\n").encode())
        self.proc.stdin.flush()

    def end(self):
        self.proc.stdin.close()
        return self.proc.wait(5)


state = tempfile.mkdtemp(prefix="t741-menus-")
groups = os.path.join(state, "groups")
open(groups, "w").close()
SLICE = f"/user.slice/user-{os.getuid()}.slice/user@{os.getuid()}.service/app.slice"
log = os.path.join(state, "log")
apps = []


class Bus:
    """A private bus, with the limits that a session's has. `limits`: others."""

    LIMITS = {"max_incoming_bytes": 10**9, "max_outgoing_bytes": 10**9, "max_completed_connections": 10**5, "max_connections_per_user": 10**5,
              "max_names_per_connection": 50000, "max_match_rules_per_connection": 50000, "max_replies_per_connection": 50000}

    def __init__(self, name, limits=None):
        self.address = f"unix:path={state}/{name}"
        self.config = os.path.join(state, name + ".conf")
        self.limit(limits or {})
        daemon = subprocess.run(["dbus-daemon", f"--config-file={self.config}", "--fork", "--print-address=1", "--print-pid=1"],
                                capture_output=True, text=True, check=True)
        self.pid = int(daemon.stdout.split()[1])
        self.env = dict(os.environ, DBUS_SESSION_BUS_ADDRESS=self.address, XDG_RUNTIME_DIR=state, KIT_FAKE_GROUPS=groups, MALLOC_ARENA_MAX="2")

    def limit(self, limits):
        with open(self.config, "w") as f:
            f.write(f"<busconfig><type>session</type><listen>{self.address}</listen><policy context='default'>"
                    "<allow send_destination='*' eavesdrop='true'/><allow eavesdrop='true'/><allow own='*'/></policy>"
                    + "".join(f"<limit name='{name}'>{n}</limit>" for name, n in (self.LIMITS | limits).items()) + "</busconfig>")


class Relay:
    """Between one program and the bus, so that a connection of it, by its number, can hear nothing for a while."""

    def __init__(self, on, name):
        self.bus, self.env = on.address, dict(on.env, DBUS_SESSION_BUS_ADDRESS=f"unix:path={state}/{name}")
        self.gates, self.words = {}, {}
        self.listener = socket.socket(socket.AF_UNIX)
        self.listener.bind(f"{state}/{name}")
        self.listener.listen()
        threading.Thread(target=self.accept, daemon=True).start()

    def accept(self):
        while True:
            program, bus = self.listener.accept()[0], socket.socket(socket.AF_UNIX)
            bus.connect(self.bus.removeprefix("unix:path="))
            n = len(self.gates) // 2
            for way, source, sink in ((n, bus, program), (~n, program, bus)):
                self.gates[way] = threading.Event()
                self.gates[way].set()
                threading.Thread(target=self.pump, args=(way, source, sink), daemon=True).start()

    def pump(self, way, source, sink):
        try:
            while (got := socket.recv_fds(source, 1 << 16, 16))[0]:
                if way in self.words and self.words[way] in got[0]:
                    self.gates[way].clear()
                self.gates[way].wait()
                socket.send_fds(sink, [got[0]], got[1])
                [os.close(fd) for fd in got[1]]
            sink.shutdown(socket.SHUT_WR)
        except OSError:
            pass

    def hears_nothing(self, n):
        """From now on: what the bus says to it waits."""
        self.gates[n].clear()

    def is_not_heard(self, n, word):
        """What it says to the bus waits, from this word on."""
        self.words[~n] = word

    def go_on(self):
        self.words.clear()
        [gate.set() for gate in self.gates.values()]


def connection(on):
    """One of this program's own."""
    return Gio.DBusConnection.new_for_address_sync(on.address, Gio.DBusConnectionFlags.AUTHENTICATION_CLIENT | Gio.DBusConnectionFlags.MESSAGE_BUS_CONNECTION, None, None)


class App(Lines):
    """A stand-in app. `calls` is what it was asked since the last look."""

    def __init__(self, menu, on=None):
        super().__init__([os.path.join(target, "kit-system-fake-menu-app")], (on or bus).env)
        _, self.name, pid = self.next().split()
        self.pid, self.heard = int(pid), []
        apps.append(self)
        self.tell({"menu": menu})

    def tell(self, message):
        """What it says of it, but for the calls it got meanwhile."""
        self.say(message)
        return self.told()

    def told(self):
        said = []
        while (line := self.next()) != "set":
            assert line is not None, "a stand-in does not answer"
            (self.heard if line.split()[0] in ("GetLayout", "AboutToShow", "Event") else said).append(line)
        return said

    def calls(self, quiet=0.3):
        while (line := self.next(quiet)) is not None:
            self.heard.append(line)
        heard, self.heard = self.heard, []
        return heard

    def end(self):
        apps.remove(self)
        return super().end()


def item(id, label, children=None, **more):
    return {"id": id, "label": label, **({} if children is None else {"children": children}), **more}


class Program(Lines):
    """rouge-menus. `binding` is the last one of each window, `table` what the shell would keep, and `unknown` who was said to
    have gone and was not in it."""

    def __init__(self, on=None):
        with open(log, "a") as err:
            super().__init__([os.path.join(target, "kit-system-fake-menus")], (on or bus).env, err)
        self.first, self.binding, self.table, self.unknown = self.next(), {}, {}, []

    def keep(self, name, menus):
        """What the shell kept, as it says it to a program that starts."""
        self.table[name] = menus
        self.say({"registered": {"name": name, "menus": [{"window": w, "path": p} for w, p in menus.items()]}})

    def line(self, timeout):
        line = self.next(timeout)
        if line is None:
            return None
        line = json.loads(line)
        if "press" not in line and "binding" in line:
            self.binding[line["window"]] = line["binding"]
        if of := line.get("registered"):
            if self.table.pop(of["name"], None) is None and not of["menus"]:
                self.unknown.append(of["name"])
            if of["menus"]:
                self.table[of["name"]] = {m["window"]: m["path"] for m in of["menus"]}
        return line

    def until(self, wanted, timeout=5.0):
        """The first line that `wanted` takes, or None."""
        end = time.monotonic() + timeout
        while (left := end - time.monotonic()) > 0 and (line := self.line(left)) is not None:
            if wanted(line):
                return line
        return None

    def rest(self, quiet=0.4):
        lines = []
        while (line := self.line(quiet)) is not None:
            lines.append(line)
        return lines

    def keeps(self, wanted, timeout=5.0):
        """Whether what is registered comes to be this."""
        self.table == wanted or self.until(lambda l: self.table == wanted, timeout)
        return self.table == wanted

    def front(self, window, client, service=None, path="/menu/1", is_only=True):
        """A window comes to the front: what is said of its top menus."""
        menus = {} if service is None else {"menus": {"service": service, "path": path}}
        self.say({"front": {"window": window, "client": client, "title": "t", "isOnly": is_only, **menus}})
        return self.top(window)

    def top(self, window, timeout=5.0):
        return self.until(lambda l: is_top(l, window), timeout)

    def ask(self, window, binding=None, **ask):
        self.say({"window": window, "binding": self.binding.get(window, 0) if binding is None else binding, **ask})


def is_top(line, window):
    return line.get("window") == window and not {"menu", "all", "press"} & line.keys()


def titles(line):
    return [i.get("title") for i in (line or {}).get("items", [])]


def state_of(line):
    return (line or {}).get("state")


def is_process(app):
    return {"process": app.pid}


def sandbox(instance, app_id="org.example.Boxed", engine="org.flatpak"):
    return {"sandbox": {"engine": engine, "app": app_id, "instance": str(instance)}}


def put_in(instance, app, app_id="org.example.Boxed", facts=True):
    """Puts the app's process in a sandbox's own control group, with the sandbox's facts."""
    scope = f"{SLICE}/app-flatpak-{app_id}-{instance}.scope"
    if facts:
        folder = os.path.join(state, ".flatpak", str(instance))
        os.makedirs(folder)
        for name, content in (("info", f"[Application]\nname={app_id}\n"), ("pid", str(app.pid))):
            with open(os.path.join(folder, name), "w") as f:
                f.write(content)
    with open(groups, "a") as f:
        f.write(f"{app.pid} {scope}\n")


MENU = [item(1, "_File", [item(5, "SecretOpen"), item(6, "Save", shortcut=[["Control", "S"]])]),
        item(2, "Recent", [item(7, "SecretOne"), item(8, "More", [item(9, "Deep")], isLazy=True)], isLazy=True)]
TOP = ["File", "Recent"]


def whose_menu(desk, a, b, boxed, twin, bare):
    """Nothing of another program's is ever read or called."""
    got = desk.front(12, is_process(a), a.name)
    calls = a.calls()
    report(titles(got) == TOP and "items" not in got["items"][0] and calls == ["GetLayout 0 1"], "a-windows-own", f"{got}, {calls}")
    b.calls()
    got = desk.front(13, is_process(a), b.name)
    for ask in ({"open": 1}, {"all": True}, {"press": 5}):
        desk.ask(13, **ask)
    calls = b.calls()
    report(state_of(got) == "none" and calls == [], "another-programs", f"{got}, it was called {calls}")
    took = b.tell({"take": "org.example.Other"}), a.tell({"take": "org.example.Mine"})
    got = desk.front(14, is_process(a), "org.example.Other")
    desk.ask(14, press=5)
    calls = b.calls()
    report(took == (["took"], ["took"]) and state_of(got) == "none" and calls == [], "another-programs-by-its-name", f"{got}, it was called {calls}")
    got = desk.front(15, is_process(a), "org.example.Mine")
    report(titles(got) == TOP, "its-own-by-its-name", got)
    # The name goes to another program while the window is in front, and comes back.
    a.calls(), b.calls()
    before = desk.binding[15]
    b.tell({"take": "org.example.Mine"})
    got = desk.top(15)
    desk.ask(15, before, press=5), desk.ask(15, press=5)
    calls = a.calls(), b.calls()
    a.tell({"take": "org.example.Mine"})
    back = desk.until(lambda l: is_top(l, 15) and state_of(l) == "ready")
    report(state_of(got) == "none" and calls == ([], []) and titles(back) == TOP, "a-name-that-goes-to-another", f"{got}, {calls}, {back}")
    # A name that nobody has yet, and that is given back.
    got = desk.front(16, is_process(a), "org.example.Later")
    a.tell({"take": "org.example.Later"})
    then = desk.top(16)
    a.tell({"release": "org.example.Later"})
    after = desk.top(16)
    report((state_of(got), titles(then), state_of(after)) == ("none", TOP, "none"), "a-name-that-comes-and-goes", f"{got}, {then}, {after}")
    # One that comes and goes without end is looked up now and then.
    desk.rest(0.1)
    start = time.monotonic()
    a.tell({"flaps": 300, "name": "org.example.Later"})
    a.tell({"take": "org.example.Later"})
    took, told = time.monotonic() - start, desk.rest()
    report(titles(told[-1]) == TOP and len(told) <= 45 * took + 3, "a-name-that-flaps", f"{len(told)} lines for 300 in {took:.2f} s, {told[-1]}")
    a.tell({"release": "org.example.Later"})
    got = [state_of(desk.front(17 + i, client, name)) for i, (client, name) in enumerate((
        (is_process(a), "org.example.Nobody"), (is_process(a), ":1.9999"), (is_process(a), "org.freedesktop.DBus"), (None, a.name), ({}, a.name)))]
    report(got == ["none"] * 5, "nobodys", got)

    # In a sandbox the connection is the proxy's, in the instance's own control group.
    got = desk.front(30, sandbox(77), boxed.name)
    report(titles(got) == TOP, "a-sandboxed-apps-own", got)
    for app in (a, boxed, twin, bare):
        app.calls(0.1)
    cases = {
        "another-instance-of-the-app": (sandbox(77), twin),
        "a-program-outside": (sandbox(77), a),
        "of-a-sandbox-with-no-facts": (sandbox(79), bare),
        "of-another-app": (sandbox(77, "org.example.Else"), boxed),
        "of-another-kind-of-sandbox": (sandbox(77, engine="org.example"), boxed),
        "a-sandboxed-apps-for-a-program": (is_process(a), boxed),
    }
    for i, (case, (client, app)) in enumerate(cases.items()):
        got = desk.front(31 + i, client, app.name)
        desk.ask(31 + i, press=1)
        calls = app.calls()
        report(state_of(got) == "none" and calls == [], case, f"{got}, it was called {calls}")


def a_press(desk, a):
    """Once, and of the window in front with the menu it has now."""
    desk.front(50, is_process(a), a.name)
    first = desk.binding[50]
    desk.front(51, is_process(a), a.name)
    desk.front(50, is_process(a), a.name)
    now = desk.binding[50]
    desk.rest(0.1), a.calls()
    for window, binding, press in ((51, desk.binding[51], 5), (50, first, 5), (50, None, 5), (50, now, 6)):
        desk.say({"window": window, "binding": binding, "press": press})
    for ask in ({"open": 1}, {"all": True}):
        desk.say({"window": 50, "binding": first, **ask})
    got, calls = desk.rest(), a.calls()
    refused = [{"window": w, "binding": b, "press": 5, "state": "refused"} for w, b in ((51, desk.binding[51]), (50, first), (50, None))]
    report(calls == ["Event 6 clicked"] and got == refused and first != now, "a-press", f"{calls}, {got}")


def an_open_menu(desk, a, b, twin):
    desk.rest(0.1)
    desk.ask(50, open=2)
    got = desk.until(lambda l: l.get("menu") == 2)
    calls = a.calls()
    report(titles(got) == ["SecretOne", "More"] and calls == ["AboutToShow 2", "Event 2 opened", "GetLayout 2 1"], "a-menu-opens", f"{got}, {calls}")
    desk.ask(50, open=1)
    got = desk.until(lambda l: l.get("menu") == 1)
    report(titles(got) == ["SecretOpen", "Save"] and got["items"][1].get("shortcut") == ["Control", "S"], "a-shortcut", got)
    a.tell({"signals": 1})
    got = desk.rest()
    report(got == [], "nothing-changed-and-nothing-is-said", got)
    a.calls()
    changed = [item(1, "File", [item(5, "SecretOpen", enabled=False)]), item(3, "New", [])]
    a.tell({"menu": changed, "isSaid": True})
    got, calls = desk.rest(), a.calls()
    top = [l for l in got if "menu" not in l]
    of = {l["menu"]: l for l in got if "menu" in l}
    report([titles(l) for l in top] == [["File", "New"]] and of[1]["items"] == [{"id": 5, "title": "SecretOpen", "isDisabled": True}]
           and state_of(of.get(2)) == "none" and not any(c.startswith("AboutToShow") for c in calls), "a-change-while-open", f"{got}, {calls}")
    desk.ask(50, close=1)
    desk.ask(50, close=2)
    calls = a.calls()
    report(calls == ["Event 1 closed", "Event 2 closed"], "a-menu-closes", calls)
    # Only the app's own signals count.
    b.tell({"signals": 3})
    twin.tell({"signals": 3})
    calls = a.calls()
    report(calls == [], "anothers-signals", calls)

    # What an app puts in a menu as it is told that it opened, without a word of it.
    a.tell({"menu": MENU, "isSaid": True})
    desk.rest(), a.calls()
    a.tell({"atOpened": [item(1, "File", [item(5, "Fresh")]), MENU[1]]})
    desk.ask(50, open=1)
    got = desk.until(lambda l: l.get("menu") == 1)
    report(titles(got) == ["Fresh"], "a-menu-filled-as-it-opened", got)
    # Closed and opened again in one breath: it is another opening.
    a.calls()
    desk.ask(50, close=1), desk.ask(50, open=1)
    got, calls = desk.until(lambda l: l.get("menu") == 1), a.calls()
    report(titles(got) == ["Fresh"] and calls == ["Event 1 closed", "AboutToShow 1", "Event 1 opened", "GetLayout 1 1"], "opened-again", f"{got}, {calls}")
    # One that there is not is not open: it is closed in the app, and not asked for again.
    desk.ask(50, open=999)
    got, calls = desk.until(lambda l: l.get("menu") == 999), a.calls()
    a.tell({"signals": 1})
    after = a.calls()
    report(state_of(got) == "none" and calls[-1:] == ["Event 999 closed"] and after == ["GetLayout 0 1", "GetLayout 1 1"], "a-menu-that-is-not-there", f"{got}, {calls}, {after}")
    # The app answers with the items of another menu.
    a.tell({"root": 5})
    desk.ask(50, open=2)
    got = desk.until(lambda l: l.get("menu") == 2)
    a.tell({"root": None, "menu": MENU, "isSaid": True})
    report(state_of(got) == "none", "another-menus-items", got)
    desk.ask(50, close=2), desk.ask(50, close=999)
    # Another window comes to the front: what is open is closed in the app, and nothing more is said of it.
    desk.rest(), a.calls()
    desk.front(52, is_process(twin), None)
    a.tell({"menu": [item(1, "Unseen")], "isSaid": True})
    got, calls = desk.rest(), a.calls()
    report(calls == ["Event 1 closed"] and got == [], "open-as-its-window-leaves", f"{calls}, {got}")
    a.tell({"menu": MENU})
    desk.front(50, is_process(a), a.name)


def an_app_that_is_slow(desk, a):
    desk.rest(), a.calls()
    a.tell({"slow": 300})
    desk.ask(50, open=1)
    time.sleep(0.45)
    desk.ask(50, close=1), desk.ask(50, open=2)
    at = time.monotonic()
    got = desk.until(lambda l: "menu" in l)
    took, calls = time.monotonic() - at, a.calls()
    report(got["menu"] == 2 and state_of(got) == "ready" and took < 0.85
           and calls == ["AboutToShow 1", "Event 1 opened", "GetLayout 1 1", "Event 1 closed", "AboutToShow 2", "Event 2 opened", "GetLayout 2 1"],
           "closed-before-it-is-read", f"{got} after {took:.2f} s, {calls}")
    for _ in range(50):
        for id in (1, 2):
            desk.ask(50, open=id), desk.ask(50, close=id)
    desk.ask(50, open=1)
    got = desk.until(lambda l: l.get("menu") == 1)
    desk.rest()
    calls = a.calls()
    events = [c.split()[1:] for c in calls if c.startswith("Event")]
    is_open = {id: sum(1 if what == "opened" else -1 for i, what in events if i == id) for id in ("1", "2")}
    report(titles(got) == ["SecretOpen", "Save"] and is_open == {"1": 1, "2": -1} and len(calls) < 30, "many-opens-and-closes", f"{is_open} of {len(calls)} calls")
    desk.ask(50, close=1)
    # Too slow to be read whole: what there is by then, and what the person opens does not wait for it.
    a.tell({"slow": 900})
    desk.rest(0.1)
    at = time.monotonic()
    desk.ask(50, all=True)
    time.sleep(0.1)
    desk.ask(50, open=1)
    one = desk.until(lambda l: l.get("menu") == 1)
    first = time.monotonic() - at
    got = desk.until(lambda l: "all" in l)
    took = time.monotonic() - at
    report(state_of(one) == "silent" and first < 1.4 and titles(got) == TOP and titles(got["items"][0]) == ["SecretOpen", "Save"] and took < 3.4,
           "a-slow-whole-menu", f"{one} after {first:.2f} s, {got} after {took:.2f} s")
    desk.ask(50, close=1)
    a.tell({"slow": 0})
    desk.rest(1), a.calls()


def the_whole_menu(desk, a):
    """For the launcher: a menu that is filled as it opens is there too."""
    desk.ask(50, all=True), desk.ask(50, all=True)
    got = desk.until(lambda l: "all" in l)
    calls, more = a.calls(), desk.rest()
    inner = next((i for i in got["items"][1].get("items", []) if i["title"] == "More"), {})
    report(titles(got) == TOP and titles(inner) == ["Deep"] and more == []
           and sorted(c for c in calls if c.startswith("About")) == ["AboutToShow 1", "AboutToShow 2", "AboutToShow 8"]
           and not any(c.startswith("Event") for c in calls), "the-whole-menu", f"{got}, {calls}, {more}")


def too_much(desk, a, twin):
    desk.rest(), a.calls()
    start = time.monotonic()
    a.tell({"signals": 1000, "isPaced": True})
    took = time.monotonic() - start
    a.tell({"signals": 3000})
    a.tell({"menu": [item(1, "After")], "isSaid": True})
    got = desk.until(lambda l: titles(l) == ["After"], 4)
    calls = a.calls(1.5)
    report(got is not None and took > 0.9 and 0 < len(calls) <= 3 * (took + 2), "a-flood", f"{got}, read {len(calls)} times in {took:.1f} s and after")

    # A picture that nobody asked for, just under the longest answer: passed over, at the cost of its bytes.
    def peak():
        with open(f"/proc/{desk.proc.pid}/status") as f:
            return next(int(l.split()[1]) for l in f if l.startswith("VmHWM"))

    before = peak()
    a.tell({"menu": [item(1, "Pictured", **{"icon-data": [7, 1_000_000]})], "isSaid": True})
    got = desk.until(lambda l: titles(l) == ["Pictured"], 4)
    more = peak() - before
    report(got is not None and more < 6 * 1024, "a-picture-is-passed-over", f"{more} kB more at the peak, over {before}")
    a.tell({"menu": [item(1, "x" * 2_000_000)], "isSaid": True})
    got = desk.top(50, 4)
    report(state_of(got) == "none", "too-long-an-answer", str(got)[:200])
    a.tell({"menu": [item(i, "x") for i in range(2500)], "isSaid": True})
    got = desk.top(50, 4)
    report(len(titles(got)) == 2000, "too-many-items", len(titles(got)))
    a.tell({"menu": MENU})

    # An app whose menu comes after its window, and says nothing of it.
    a.calls()
    a.tell({"fails": 2})
    at = time.monotonic()
    got = desk.front(53, is_process(a), a.name)
    then = desk.top(53, 6)
    took, calls = time.monotonic() - at, a.calls()
    report(state_of(got) == "none" and titles(then) == TOP and 2 < took < 5 and calls == ["GetLayout 0 1"] * 3, "a-menu-that-is-late", f"{got}, {then} after {took:.1f} s, {calls}")

    # An app that does not answer, and another beside it.
    os.kill(twin.pid, signal.SIGSTOP)
    desk.rest(0.1)
    at = time.monotonic()
    got = desk.front(60, sandbox(78), twin.name)
    took = time.monotonic() - at
    report(state_of(got) == "silent" and 0.8 < took < 2.5, "a-silent-app", f"{got}, {took:.2f} s")
    desk.ask(60, all=True)
    at = time.monotonic()
    got = desk.front(61, is_process(a), a.name)
    took = time.monotonic() - at
    report(titles(got) == TOP and took < 0.5, "holds-up-nobody", f"{got}, {took:.2f} s")
    os.kill(twin.pid, signal.SIGCONT)

    # The bus itself does not answer for a while: whose menu it is is asked again.
    os.kill(bus.pid, signal.SIGSTOP)
    desk.say({"front": {"window": 62, "client": is_process(a), "menus": {"service": a.name, "path": "/menu/1"}, "isOnly": True}})
    time.sleep(1.4)
    os.kill(bus.pid, signal.SIGCONT)
    got = desk.top(62)
    report(titles(got) == TOP, "a-bus-that-is-late", got)


def the_registrar(desk, a, b, boxed):
    got = a.tell({"register": [1, "/menu/1"]})
    report(got == ["refused"], "no-registrar-before-it-is-wanted", got)
    desk.say({"own": True})
    got = desk.until(lambda l: "registrar" in l), b.tell({"take": REGISTRAR})
    report(got == ({"registrar": "owned"}, ["refused"]), "the-name-is-kept", got)
    got = desk.front(70, is_process(a))
    report(state_of(got) == "none", "a-window-that-names-no-menu", got)
    said = a.tell({"register": [1, "/menu/1"]})
    got = desk.top(70)
    report(said == ["done"] and titles(got) == TOP, "a-registered-menu", got)
    got = [b.tell({"unregister": 1}), b.tell({"ask": "GetMenus"}), b.tell({"ask": "GetMenuForWindow"}), a.tell({"ask": "GetMenus"})]
    after = [l for l in desk.rest() if "registered" not in l]
    report(got == [["done"], ["refused"], ["refused"], ["refused"]] and after == [], "nobody-reads-or-touches-anothers", f"{got}, {after}")
    # The number that came with it says nothing of the window: one of several is not known.
    got = desk.front(75, is_process(a), is_only=False)
    then = desk.front(75, is_process(a))
    report(state_of(got) == "none" and titles(then) == TOP, "of-a-program-with-several-windows", f"{got}, {then}")
    # Taken back, and pressed at that moment.
    desk.rest(0.1), a.calls()
    before = desk.binding[75]
    a.tell({"unregister": 1})
    desk.ask(75, before, press=5)
    got, calls = desk.rest(), a.calls()
    report([l["state"] for l in got if "state" in l] == ["none", "refused"] and calls == [], "taken-back", f"{got}, {calls}")
    a.tell({"register": [1, "/menu/1"]})
    got = desk.front(71, is_process(b))
    report(state_of(got) == "none", "another-programs-registered-menu", got)
    boxed.tell({"register": [1, "/menu/1"]})
    got = desk.front(72, sandbox(77)), desk.front(73, sandbox(78))
    report(titles(got[0]) == TOP and state_of(got[1]) == "none", "a-sandboxed-apps-registered-menu", got)
    desk.front(74, is_process(a))
    a.tell({"register": [2, "/menu/2"]})
    got = desk.top(74)
    a.tell({"unregister": 2})
    back = desk.top(74)
    report(state_of(got) == "none" and titles(back) == TOP, "several-of-one-program", f"{got}, {back}")
    # What a program sends in one go counts in its order.
    said = b.tell({"burst": [[1, "/menu/1"], [1], [1, "/menu/2"], [2, "/menu/1"], [2], [3], [3, "/menu/1"], [1, "/menu/1"], [1, "/menu/2"], [3]] * 3})
    is_so = desk.keeps({a.name: {1: "/menu/1"}, b.name: {1: "/menu/2"}, boxed.name: {1: "/menu/1"}})
    b.tell({"unregister": 1})
    report(said == ["done"] * 30 and is_so, "in-their-order", f"{said.count('done')} done, {desk.table}")


def what_one_app_may_take(desk, a, b, boxed):
    said = [b.tell({"register": [window, "/menu/1"]})[0] for window in range(100, 140)]
    said += b.tell({"register": [100, "/menu/2"]}) + b.tell({"register": [100, "/" + "x" * 300]})
    report(said == ["done"] * 32 + ["refused"] * 8 + ["done", "refused"], "the-menus-of-a-connection", said)
    # From many connections, while another registers.
    late = App([item(1, "Late")])
    b.say({"register": [1, "/menu/1"], "connections": 300})
    at = time.monotonic()
    good = late.tell({"register": [1, "/menu/1"]})
    took = time.monotonic() - at
    said = b.told()
    is_so = desk.until(lambda l: desk.table.get(late.name) == {1: "/menu/1"}) is not None
    after = App([item(1, "After")])
    last = after.tell({"register": [1, "/menu/1"]})
    report(said == ["done"] * 7 + ["refused"] * 293 and good == last == ["done"] and took < 2 and is_so, "the-menus-of-a-program",
           f"{said.count('done')} of {len(said)}, the others {good} after {took:.2f} s and {last}")
    # One that found no room has it as soon as there is some.
    said = b.tell({"register": [1, "/menu/1"], "on": 20})
    b.tell({"drop": 0})
    time.sleep(0.2)
    said += b.tell({"register": [1, "/menu/1"], "on": 20}) + b.tell({"register": [1, "/menu/1"], "on": 21})
    b.tell({"unregister": 1, "on": 20})
    said += b.tell({"register": [1, "/menu/1"], "on": 21})
    report(said == ["refused", "done", "refused", "done"], "a-place-that-comes-free", said)
    late.end(), after.end()


def one_at_a_time(desk, a, b, boxed):
    """What a caller has to do to have another refused, or something kept that is no more. `b` is one program."""
    desk.rest(1.3)
    before = dict(desk.table)
    # Connections that register and go at once.
    c = App([item(1, "First")])
    c.tell({"register": [1, "/menu/1"]})
    desk.unknown.clear()
    c.tell({"comeAndGo": 50})
    is_so = desk.keeps(before | {c.name: {1: "/menu/1"}}, 10)
    desk.rest(1.3)
    # (The shell hears of one only if it was told that it has a menu.)
    report(is_so and desk.table == before | {c.name: {1: "/menu/1"}} and not desk.unknown, "gone-before-its-answer",
           f"{[n for n in desk.table if n not in before]}, said to be gone and never told of: {len(desk.unknown)}")
    # One of its two connections goes: which menu is its window's is known again.
    got = desk.front(91, is_process(c))
    c.tell({"register": [1, "/menu/2"], "connections": 1})
    several = desk.top(91)
    c.tell({"drop": 0})
    back = desk.top(91)
    report([titles(got), state_of(several), titles(back)] == [["First"], "none", ["First"]], "one-of-two-that-goes", f"{got}, {several}, {back}")
    # A connection that has as many as it may gives one back, all in one go.
    said = c.tell({"burst": [[window, "/menu/1"] for window in range(32)] + [[3], [40, "/menu/1"], [41, "/menu/1"]], "isNew": True})
    report(said == ["done"] * 34 + ["refused"], "given-back-in-its-turn", said)
    # Each call is answered.
    said = c.tell({"burst": [[1, "/menu/1"], [2, "/" + "x" * 300]], "times": 150})
    report(said == ["done", "refused"] * 150, "each-is-answered", {word: said.count(word) for word in set(said)})
    # Beside a program that has some calls waiting, the menu in front is read and another's call is answered in time.
    late = App([item(1, "Late")])
    c.say({"burst": [[1, "/menu/1"]], "times": 100})
    at = time.monotonic()
    late.say({"register": [1, "/menu/1"]})
    got = desk.front(92, is_process(a), a.name)
    said, took = late.told(), time.monotonic() - at
    report(titles(got) == TOP and said == ["done"] and took < 2, "answered-in-time", f"{got}, {said} after {took:.2f} s")
    c.told(), late.end(), c.end()
    # Files that come with a call, which nobody asked for.
    files = lambda: len(os.listdir(f"/proc/{desk.proc.pid}/fd"))
    at_rest, most = files(), 0
    senders = [connection(bus) for _ in range(40)]
    with open(os.devnull) as null:
        sent = Gio.UnixFDList()
        for _ in range(16):
            sent.append(null.fileno())
    for window in range(30):
        for sender in senders:
            call = Gio.DBusMessage.new_method_call(REGISTRAR, "/com/canonical/AppMenu/Registrar", REGISTRAR, "RegisterWindow")
            call.set_body(GLib.Variant("(uo)", (window, "/menu/1")))
            call.set_unix_fd_list(sent)
            call.set_flags(Gio.DBusMessageFlags.NO_REPLY_EXPECTED)
            sender.send_message(call, Gio.DBusSendMessageFlags.NONE)
        most = max(most, files())
    until = time.monotonic() + 3
    while time.monotonic() < until:
        most = max(most, files())
    good = boxed.tell({"register": [4, "/menu/2"]})
    report(most <= at_rest + 100 and good == ["done"], "files-with-a-call", f"{at_rest} at rest, {most} at most, another {good}")
    [sender.close_sync(None) for sender in senders]
    desk.rest(1.3)


def the_bus_says_nothing(on, c):
    """Whose a connection is the bus does not say for a while: one that the shell kept, and one that calls now."""
    relay = Relay(on, "relay")
    desk, more, back, gone, new = Program(relay), *(App([item(1, name)], on) for name in ("More", "Back", "Gone", "New"))
    relay.hears_nothing(0)
    two = {1: "/menu/1", 2: "/menu/2"}
    for name in (more.name, back.name, gone.name, ":1.99999"):
        desk.keep(name, two)
    desk.keep(c.name, {1: "/menu/1"})
    at = time.monotonic()
    desk.say({"own": True})
    owned = desk.until(lambda l: "registrar" in l), time.monotonic() - at
    report(owned[0] == {"registrar": "owned"} and owned[1] < 3, "a-name-while-the-bus-says-nothing", owned)
    said = [more.tell({"register": [3, "/menu/1"]}), back.tell({"unregister": 1}), new.tell({"register": [1, "/menu/1"]})]
    gone.end()
    is_front = desk.front(1, is_process(c)), desk.front(2, is_process(new))
    desk.rest(1.3)
    table = lambda name: desk.table.get(name)
    report(said[0] == ["done"] and table(more.name) == two | {3: "/menu/1"}, "kept-and-one-more", table(more.name))
    report(said[1] == ["done"] and table(back.name) == {2: "/menu/2"}, "kept-and-taken-back", table(back.name))
    report(table(gone.name) is None, "kept-and-gone", table(gone.name))
    report(table(":1.99999") == two and table(c.name) == {1: "/menu/1"}, "kept-while-the-bus-says-nothing", desk.table)
    report(said[2] == ["done"] and table(new.name) == {1: "/menu/1"} and [state_of(top) for top in is_front] == ["none"] * 2, "new-while-the-bus-says-nothing", f"{said[2]}, {is_front}")
    # It answers again, and is asked again.
    relay.go_on()
    top, front = desk.top(2, 20), desk.front(1, is_process(c))
    desk.rest(1.3)
    report(titles(top) == ["New"] and titles(front) == ["Heard"] and table(":1.99999") is None and len(desk.table) == 4,
           "known-later", f"{top}, {front}, {desk.table}")
    desk.end(), more.end(), back.end(), new.end()


def a_name_that_is_late(on):
    """The bus hears late that the registrar's name is wanted: nobody else has it, and it is asked for again."""
    relay = Relay(on, "late")
    desk = Program(relay)
    relay.is_not_heard(1, b"RequestName")
    desk.say({"own": True})
    early = desk.rest(1.5)
    relay.go_on()
    late = desk.until(lambda l: "registrar" in l)
    report(early == [] and late == {"registrar": "owned"}, "a-name-that-is-late", f"{early}, {late}")
    desk.end()


def an_icons_menu():
    """A menu that is read as itself the one that the person opened (kit_system::menus, Begins::Open): whole, and the app is told."""
    late = [item(1, "Late", [item(2, "Inner", [item(3, "Deep")])]), item(4, "Quit")]
    a = App([item(1, "Early")])
    a.tell({"atOpened": late})
    a.calls()
    reader = Lines([os.path.join(target, "kit-system-fake-menu-reader"), a.name, "/menu/1"], bus.env)
    value = lambda timeout=5: (json.loads(reader.next(timeout) or "{}")).get("value")
    whole = lambda value: [(i["title"], whole({"items": i["items"]}) if "items" in i else None) for i in (value or {}).get("items", [])]
    got, calls = value(), a.calls()
    report(got and got["nth"] == 1 and got["state"] == "ready" and whole(got) == [("Late", [("Inner", [("Deep", None)])]), ("Quit", None)]
           and calls == ["AboutToShow 0", "Event 0 opened", "GetLayout 0 5"], "a-menu-that-begins-open", f"{got}, {calls}")
    a.tell({"menu": [item(1, "Other", [item(2, "Inside")])], "isSaid": True})
    got, calls = value(), a.calls()
    report(whole(got) == [("Other", [("Inside", None)])] and set(calls) == {"GetLayout 0 5"}, "it-is-read-whole-again", f"{got}, {calls}")
    reader.say({"press": 2})
    pressed = a.calls()
    # It cannot be read for once: it is closed then, and opened again a moment later.
    a.tell({"fails": 1, "signals": 1})
    states, calls = [(value() or {}).get("state"), (value() or {}).get("state")], a.calls()
    report(states == ["none", "ready"] and calls == ["GetLayout 0 5", "Event 0 closed", "AboutToShow 0", "Event 0 opened", "GetLayout 0 5"],
           "it-is-opened-again", f"{states}, {calls}")
    reader.say({"ends": True})
    calls = a.calls()
    a.tell({"menu": [item(1, "Unheard")], "isSaid": True})
    after = value(0.5), a.calls()
    report(pressed == ["Event 2 clicked"] and calls == ["Event 0 closed"] and after == (None, []), "it-is-closed-at-its-end", f"{pressed}, {calls}, {after}")

    # Changed over and over, it is read now and then: the first change at once, and the last one in the end.
    reader.say({"begins": True})
    value()
    time.sleep(0.4)
    a.calls(0.05)
    start = time.monotonic()
    a.tell({"menu": [item(1, "Change")], "isSaid": True})
    first, at = value(), time.monotonic() - start
    for i in range(24):
        a.tell({"menu": [item(1, f"Change {i}")], "isSaid": True})
        time.sleep(0.06)
    took, last = time.monotonic() - start, None
    while (more := value(0.6)) is not None:
        last = more
    readings = len(a.calls())
    report(titles(first) == ["Change"] and at < 0.2 and titles(last) == ["Change 23"] and readings <= took / 0.25 + 2, "it-is-read-now-and-then",
           f"after {at:.2f} s, {readings} readings in {took:.1f} s, {last}")

    # Closed and opened again before a slow app has answered: it is not told of the first one's end after the second's beginning.
    reader.say({"ends": True})
    a.tell({"slow": 400}), a.calls()
    reader.say({"begins": True})
    time.sleep(0.1)
    reader.say({"ends": True})
    time.sleep(0.2)
    reader.say({"begins": True})
    got, events = value(), [call for call in a.calls(1) if call.startswith("Event")]
    report(state_of(got) == "ready" and got["nth"] == 4 and events[-1:] == ["Event 0 opened"], "closed-and-opened-again", f"{got}, {events}")
    reader.end(), a.end()


def the_readers_name(desk, b):
    got = b.tell({"calls": READER}), b.tell({"take": READER})
    report(got == ([DENIED] * 3, ["refused"]), "the-reader-answers-nobody", got)


try:
    bus = Bus("bus")
    desk = Program()
    report(desk.first == '{"protocol":1}', "the-protocol-first", desk.first)
    a, b = App(MENU), App([item(1, "Other", [item(5, "Delete everything")])])
    boxed, twin, bare = App(MENU), App([item(1, "Twin")]), App([item(1, "Bare")])
    put_in(77, boxed), put_in(78, twin), put_in(79, bare, facts=False)
    the_readers_name(desk, b)
    whose_menu(desk, a, b, boxed, twin, bare)
    a_press(desk, a)
    an_open_menu(desk, a, b, twin)
    the_whole_menu(desk, a)
    an_app_that_is_slow(desk, a)
    too_much(desk, a, twin)
    the_registrar(desk, a, b, boxed)

    # A program that registers without end keeps nobody out, and the shell hears of it now and then.
    desk.rest(1.3)
    start = time.monotonic()
    b.tell({"registers": 1000, "isPaced": True})
    b.tell({"registers": 3000})
    boxed.tell({"register": [4, "/menu/2"]})
    told = desk.rest(1.3)
    took = time.monotonic() - start
    report(desk.table == {a.name: {1: "/menu/1"}, b.name: {1: "/menu/2"}, boxed.name: {1: "/menu/1", 4: "/menu/2"}} and len(told) <= 2 * took and took < 8,
           "a-flood-of-registrations", f"{len(told)} lines in {took:.2f} s, at the end {desk.table}")
    b.tell({"unregister": 1})
    what_one_app_may_take(desk, a, b, boxed)
    one_at_a_time(desk, a, b, boxed)
    b.end()
    is_so = desk.keeps({a.name: {1: "/menu/1"}, boxed.name: {1: "/menu/1", 4: "/menu/2"}})
    report(is_so, "gone-with-its-app", desk.table)
    # An app's connection goes, and its window is still there.
    c = App([item(1, "Gone soon")])
    got = desk.front(90, is_process(c), c.name)
    c.end()
    after = desk.top(90)
    report(titles(got) == ["Gone soon"] and state_of(after) == "none", "a-menu-that-goes", f"{got}, {after}")

    # A program after this one is given what this one said, and nothing in it is believed unseen: also of
    # an app that registered all it may, with the longest paths.
    b = App([])
    long = "/" + "x" * 254
    for on in range(8):
        b.tell({"register": [0, long], "connections": 1})
        for window in range(1, 32):
            b.tell({"register": [window, long], "on": on})
    desk.rest(1.3)
    kept, size = desk.table, len(json.dumps(desk.table))
    code = desk.end()
    desk = Program()
    for name, menus in [*kept.items(), (":1.9999", {1: "/menu/1"})]:
        desk.keep(name, menus)
    for odd in ({"name": 5}, {"name": a.name, "menus": [None, {"window": -1}]}, None):
        desk.say({"registered": odd})
    desk.say({"own": True})
    owned = desk.until(lambda l: "registrar" in l)
    lines = desk.rest(1.3)
    got = desk.front(80, is_process(a))
    more = b.tell({"register": [40, "/menu/1"], "on": 0}) + b.tell({"register": [1, "/menu/1"], "connections": 1})
    report(code == 0 and len(kept) == 10 and size > 64 * 1024 and owned == {"registrar": "owned"} and desk.table == kept and titles(got) == TOP
           and {"registered": {"name": ":1.9999", "menus": []}} in lines and more == ["refused"] * 2,
           "kept-over-a-restart", f"exit {code}, {size} bytes of {len(kept)}, the same {desk.table == kept}, {owned}, {got}, {more}")
    b.end()

    # At rest, with a window in front whose menu is known: no line, and no wakeup of any thread.
    desk.rest(1.5)

    def switches():
        count = 0
        for task in os.listdir(f"/proc/{desk.proc.pid}/task"):
            with open(f"/proc/{desk.proc.pid}/task/{task}/status") as f:
                count += sum(int(l.split()[1]) for l in f if "ctxt_switches" in l)
        return count

    before = switches()
    line = desk.next(5)
    woke = switches() - before
    report(line is None and woke == 0, "at-rest", f"{woke} wakeups in 5 s, {line}")

    # An app that is wrong in one way and the other, without end, has a line in the log for each.
    with open(log) as f:
        before = len(f.read().splitlines())
    for i in range(200):
        desk.front(81, is_process(a), [boxed.name, ":1.9999"][i % 2])
    with open(log) as f:
        more = len(f.read().splitlines()) - before
    report(more == 2, "a-line-for-each-reason", f"{more} lines for 200 changes")

    # The window goes, and the program with its input.
    desk.front(80, is_process(a), a.name)
    an_icons_menu()
    desk.say({"front": None})
    a.calls()
    desk.ask(80, press=5)
    calls = a.calls()
    report(calls == [], "nothing-in-front", calls)
    with open(log) as f:
        said = f.read()
    secret = [w for w in ("Secret", "File", "Recent", "Twin", "Other", "Delete", "/menu") if w in said]
    report("another program's" in said and "org.example.Boxed" in said and not secret, "the-log-says-why-and-no-title", f"{len(said)} bytes, of the apps' own: {secret}")

    # On another bus: a subscription that it refuses is made later, and the registrar is another program.
    narrow = Bus("narrow", {"max_match_rules_per_connection": 1})
    other, c = Program(narrow), App(MENU, narrow)
    got = other.front(1, is_process(c), c.name)
    c.tell({"menu": [item(1, "Unheard")], "isSaid": True})
    unheard = other.rest()
    narrow.limit({})
    os.kill(narrow.pid, signal.SIGHUP)
    then = other.top(1, 9)
    c.tell({"menu": [item(1, "Heard")], "isSaid": True})
    heard = other.top(1)
    report((titles(got), unheard, titles(then), titles(heard)) == (TOP, [], ["Unheard"], ["Heard"]), "a-subscription-that-is-late", f"{got}, {unheard}, {then}, {heard}")
    end = other.end()
    the_bus_says_nothing(narrow, c)
    a_name_that_is_late(narrow)
    # Both names are another program's.
    c.tell({"take": READER}), c.tell({"take": REGISTRAR})
    other, said = Program(narrow), ""
    for _ in range(50):
        with open(log) as f:
            said = f.read().splitlines()[-1]
        if READER in said:
            break
        time.sleep(0.1)
    report(end == 0 and READER in said, "anothers-reader", said)
    other.say({"own": True})
    got = other.until(lambda l: "registrar" in l)
    report(got == {"registrar": "taken"}, "anothers-registrar", got)
    # The bus ends, and so does the program: whoever started it starts it again.
    os.kill(narrow.pid, signal.SIGTERM)
    code = other.proc.wait(5)
    report(code == 1, "ends-with-the-bus", f"exit {code}")
    report(desk.end() == 0, "ends-with-its-input")
    os.kill(bus.pid, signal.SIGTERM)
finally:
    for app in list(apps):
        app.proc.kill()
print(f"menus: {failed} failed", flush=True)
sys.exit(1 if failed else 0)
