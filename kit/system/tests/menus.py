"""rouge-menus against stand-in apps on a private bus (T741).

    python3 tests/menus.py TARGET_DIR

TARGET_DIR holds kit-system-fake-menus and kit-system-fake-menu-app (cargo's release folder). The
control groups of the apps' processes are a file (KIT_FAKE_GROUPS). Prints one PASS or FAIL line a
case, and exits non-zero on any FAIL.
"""
import json, os, queue, signal, subprocess, sys, tempfile, threading, time

target = sys.argv[1]
failed = 0
REGISTRAR = "com.canonical.AppMenu.Registrar"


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
address = f"unix:path={state}/bus"
daemon = subprocess.run(["dbus-daemon", "--session", "--fork", "--print-address=1", "--print-pid=1",
                         f"--address={address}"], capture_output=True, text=True, check=True)
bus_pid = int(daemon.stdout.split()[1])
groups = os.path.join(state, "groups")
open(groups, "w").close()
env = dict(os.environ, DBUS_SESSION_BUS_ADDRESS=address, XDG_RUNTIME_DIR=state, KIT_FAKE_GROUPS=groups, MALLOC_ARENA_MAX="2")
SLICE = f"/user.slice/user-{os.getuid()}.slice/user@{os.getuid()}.service/app.slice"
log = os.path.join(state, "log")
apps = []


class App(Lines):
    """A stand-in app. `calls` is what it was asked since the last look."""

    def __init__(self, menu):
        super().__init__([os.path.join(target, "kit-system-fake-menu-app")], env)
        _, self.name, pid = self.next().split()
        self.pid, self.heard = int(pid), []
        apps.append(self)
        self.tell({"menu": menu})

    def tell(self, message):
        """What it says of it, but for the calls it got meanwhile."""
        self.say(message)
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
    def __init__(self):
        with open(log, "a") as err:
            super().__init__([os.path.join(target, "kit-system-fake-menus")], env, err)
        self.first = self.next()

    def until(self, wanted, timeout=5.0):
        """The first line that `wanted` takes, or None."""
        end = time.monotonic() + timeout
        while (left := end - time.monotonic()) > 0 and (line := self.next(left)) is not None:
            line = json.loads(line)
            if wanted(line):
                return line
        return None

    def rest(self, quiet=0.4):
        lines = []
        while (line := self.next(quiet)) is not None:
            lines.append(json.loads(line))
        return lines

    def front(self, window, client, service=None, path="/menu/1"):
        """A window comes to the front: what is said of its top menus."""
        menus = {} if service is None else {"menus": {"service": service, "path": path}}
        self.say({"front": {"window": window, "client": client, "title": "t", **menus}})
        return self.until(lambda l: l.get("window") == window and "menu" not in l and "all" not in l)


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

try:
    desk = Program()
    report(desk.first == '{"protocol":1}', "the-protocol-first", desk.first)
    a, b = App(MENU), App([item(1, "Other", [item(5, "Delete everything")])])

    # Whose menu it is. Nothing of another program's is ever read or called.
    got = desk.front(12, is_process(a), a.name)
    calls = a.calls()
    report(titles(got) == ["File", "Recent"] and "items" not in got["items"][0] and calls == ["GetLayout 0 1"], "a-windows-own", f"{got}, {calls}")
    b.calls()
    got = desk.front(13, is_process(a), b.name)
    for ask in ({"open": 1}, {"all": True}, {"press": 5}):
        desk.say({"window": 13, **ask})
    calls = b.calls()
    report(state_of(got) == "none" and calls == [], "another-programs", f"{got}, it was called {calls}")
    took = b.tell({"take": "org.example.Other"}), a.tell({"take": "org.example.Mine"})
    got = desk.front(14, is_process(a), "org.example.Other")
    desk.say({"window": 14, "press": 5})
    calls = b.calls()
    report(took == (["took"], ["took"]) and state_of(got) == "none" and calls == [], "another-programs-by-its-name", f"{got}, it was called {calls}")
    got = desk.front(15, is_process(a), "org.example.Mine")
    report(titles(got) == ["File", "Recent"], "its-own-by-its-name", got)
    # The name goes to another program while the window is in front: the menu stays the app's own.
    a.calls(), b.calls()
    took = b.tell({"take": "org.example.Mine"})
    desk.say({"window": 15, "press": 5})
    calls = a.calls(), b.calls()
    report(took == ["took"] and calls == (["Event 5 clicked"], []), "a-name-is-looked-up-once", calls)
    got = [state_of(desk.front(16 + i, client, name)) for i, (client, name) in enumerate((
        (is_process(a), "org.example.Nobody"), (is_process(a), ":1.9999"), (is_process(a), "org.freedesktop.DBus"), (None, a.name), ({}, a.name)))]
    report(got == ["none"] * 5, "nobodys", got)

    # In a sandbox the connection is the proxy's, in the instance's own control group.
    boxed, twin, bare = App(MENU), App([item(1, "Twin")]), App([item(1, "Bare")])
    put_in(77, boxed), put_in(78, twin), put_in(79, bare, facts=False)
    got = desk.front(30, sandbox(77), boxed.name)
    report(titles(got) == ["File", "Recent"], "a-sandboxed-apps-own", got)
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
        desk.say({"window": 31 + i, "press": 1})
        calls = app.calls()
        report(state_of(got) == "none" and calls == [], case, f"{got}, it was called {calls}")

    # A press: once, and of the window in front only.
    desk.front(50, is_process(a), a.name)
    a.calls()
    desk.say({"window": 12, "press": 5})
    desk.say({"window": 50, "press": 6})
    calls = a.calls()
    report(calls == ["Event 6 clicked"], "a-press", calls)

    # A menu opens, changes while it is open, and closes.
    desk.rest(0.1)
    desk.say({"window": 50, "open": 2})
    got = desk.until(lambda l: l.get("menu") == 2)
    calls = a.calls()
    report(titles(got) == ["SecretOne", "More"] and calls == ["AboutToShow 2", "GetLayout 2 1", "Event 2 opened"], "a-menu-opens", f"{got}, {calls}")
    desk.say({"window": 50, "open": 1})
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
    desk.say({"window": 50, "close": 1})
    desk.say({"window": 50, "close": 2})
    calls = a.calls()
    report(calls == ["Event 1 closed", "Event 2 closed"], "a-menu-closes", calls)
    # Only the app's own signals count.
    b.tell({"signals": 3})
    twin.tell({"signals": 3})
    calls = a.calls()
    report(calls == [], "anothers-signals", calls)

    # The whole menu, for the launcher: a menu that is filled as it opens is there too.
    a.tell({"menu": MENU, "isSaid": True})
    desk.rest(), a.calls()
    desk.say({"window": 50, "all": True})
    got = desk.until(lambda l: "all" in l)
    calls = a.calls()
    more = next((i for i in got["items"][1].get("items", []) if i["title"] == "More"), {})
    report(titles(got) == ["File", "Recent"] and [i["title"] for i in more.get("items", [])] == ["Deep"]
           and sorted(c for c in calls if c.startswith("About")) == ["AboutToShow 1", "AboutToShow 2", "AboutToShow 8"]
           and not any(c.startswith("Event") for c in calls), "the-whole-menu", f"{got}, {calls}")

    # An app that says a lot, all the time, and too much.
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
    got = desk.until(lambda l: l.get("window") == 50, 4)
    report(state_of(got) == "none", "too-long-an-answer", str(got)[:200])
    a.tell({"menu": [item(i, "x") for i in range(2500)], "isSaid": True})
    got = desk.until(lambda l: l.get("window") == 50, 4)
    report(len(titles(got)) == 2000, "too-many-items", len(titles(got)))
    a.tell({"menu": MENU})

    # An app that does not answer, and another beside it.
    os.kill(twin.pid, signal.SIGSTOP)
    desk.rest(0.1)
    at = time.monotonic()
    got = desk.front(60, sandbox(78), twin.name)
    took = time.monotonic() - at
    report(state_of(got) == "silent" and 0.8 < took < 2.5, "a-silent-app", f"{got}, {took:.2f} s")
    desk.say({"window": 60, "all": True})
    at = time.monotonic()
    got = desk.front(61, is_process(a), a.name)
    took = time.monotonic() - at
    report(titles(got) == ["File", "Recent"] and took < 0.5, "holds-up-nobody", f"{got}, {took:.2f} s")
    os.kill(twin.pid, signal.SIGCONT)

    # The registrar.
    got = a.tell({"register": [1, "/menu/1"]})
    report(got == ["refused"], "no-registrar-before-it-is-wanted", got)
    desk.say({"own": True, "registered": []})
    got = desk.until(lambda l: "registrar" in l), b.tell({"take": REGISTRAR})
    report(got == ({"registrar": "owned"}, ["refused"]), "the-name-is-kept", got)
    got = desk.front(70, is_process(a))
    report(state_of(got) == "none", "a-window-that-names-no-menu", got)
    a.tell({"register": [1, "/menu/1"]})
    got = desk.until(lambda l: l.get("window") == 70)
    report(titles(got) == ["File", "Recent"], "a-registered-menu", got)
    got = [b.tell({"unregister": 1}), b.tell({"ask": "GetMenus"}), b.tell({"ask": "GetMenuForWindow"}), a.tell({"ask": "GetMenus"})]
    after = desk.rest()
    report(got == [["done"], ["refused"], ["refused"], ["refused"]] and after == [], "nobody-reads-or-touches-anothers", f"{got}, {after}")
    got = desk.front(71, is_process(b))
    report(state_of(got) == "none", "another-programs-registered-menu", got)
    boxed.tell({"register": [1, "/menu/1"]})
    got = desk.front(72, sandbox(77)), desk.front(73, sandbox(78))
    report(titles(got[0]) == ["File", "Recent"] and state_of(got[1]) == "none", "a-sandboxed-apps-registered-menu", got)
    desk.front(74, is_process(a))
    a.tell({"register": [2, "/menu/2"]})
    got = desk.until(lambda l: l.get("window") == 74)
    a.tell({"unregister": 2})
    back = desk.until(lambda l: l.get("window") == 74)
    report(state_of(got) == "none" and titles(back) == ["File", "Recent"], "several-of-one-program", f"{got}, {back}")

    # A program after this one is given what this one kept, and nothing it says is believed unseen.
    boxed.tell({"register": [4, "/menu/2"]})
    kept = desk.until(lambda l: "registered" in l)["registered"]
    code = desk.end()
    desk = Program()
    desk.say({"own": True, "registered": kept + [{"name": ":1.9999", "window": 1, "path": "/menu/1"}, {"name": 5}, None]})
    told = desk.until(lambda l: "registered" in l)
    got = desk.front(80, is_process(a))
    key = lambda e: (e["name"], e["window"])
    report(code == 0 and len(kept) == 3 and sorted(told["registered"], key=key) == sorted(kept, key=key) and titles(got) == ["File", "Recent"],
           "kept-over-a-restart", f"exit {code}, {kept}, {told}, {got}")

    # A program that registers without end keeps nobody out, and the shell hears of it now and then.
    desk.rest()
    start = time.monotonic()
    b.tell({"registers": 1000, "isPaced": True})
    b.tell({"registers": 3000})
    boxed.tell({"unregister": 4})
    told = desk.rest()
    took = time.monotonic() - start
    names = {(e["name"], e["window"]) for e in told[-1]["registered"]} if told else set()
    report(names == {(a.name, 1), (b.name, 1), (boxed.name, 1)} and len(told) <= 20 * took + 2 and took < 5, "a-flood-of-registrations", f"{len(told)} lines in {took:.2f} s, at the end {names}")
    boxed.tell({"register": [4, "/menu/2"]})
    b.tell({"unregister": 1})
    # An app's connection goes, and its window is still there.
    c = App([item(1, "Gone soon")])
    got = desk.front(90, is_process(c), c.name)
    c.end()
    after = desk.until(lambda l: l.get("window") == 90)
    report(titles(got) == ["Gone soon"] and state_of(after) == "none", "a-menu-that-goes", f"{got}, {after}")
    desk.front(80, is_process(a))

    # What one app may register.
    for window in range(100, 140):
        b.tell({"register": [window, "/menu/1"]})
    b.tell({"register": [1, "/menu/1"], "connections": 6})
    b.tell({"register": [200, "/" + "x" * 300]})
    told = desk.rest()[-1]["registered"]
    by = {}
    for entry in told:
        by.setdefault(entry["name"], []).append(entry["window"])
    mine = by.pop(b.name)
    others = [n for n in by if n not in (a.name, boxed.name)]
    report(len(mine) == 32 and 200 not in mine and len(others) == 3, "what-one-app-may-register", f"{len(mine)} of 41, {len(others)} connections more of 6")
    b.end()
    told = desk.until(lambda l: "registered" in l and {e["name"] for e in l["registered"]} == {a.name, boxed.name})
    report(told is not None, "gone-with-its-app", told)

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
        desk.say({"front": {"window": 81, "client": is_process(a), "menus": {"service": [boxed.name, ":1.9999"][i % 2], "path": "/menu/1"}}})
    desk.rest()
    with open(log) as f:
        more = len(f.read().splitlines()) - before
    report(more <= 2, "a-line-for-each-reason", f"{more} lines for 200 changes")

    # The window goes, and the program with its input.
    desk.say({"front": None})
    a.calls()
    desk.say({"window": 80, "press": 5})
    calls = a.calls()
    report(calls == [], "nothing-in-front", calls)
    with open(log) as f:
        said = f.read()
    secret = [w for w in ("Secret", "File", "Recent", "Twin", "Other", "Delete", "/menu") if w in said]
    report("another program's" in said and "org.example.Boxed" in said and not secret, "the-log-says-why-and-no-title", f"{len(said)} bytes, of the apps' own: {secret}")
    # The bus ends, and so does the program: whoever started it starts it again.
    os.kill(bus_pid, signal.SIGTERM)
    code = desk.proc.wait(5)
    report(code == 1, "ends-with-the-bus", f"exit {code}")
finally:
    for app in list(apps):
        app.proc.kill()
print(f"menus: {failed} failed", flush=True)
sys.exit(1 if failed else 0)
