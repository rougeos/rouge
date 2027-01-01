#!/usr/bin/env python3
"""The desktop's program starts the apps of the last session again (T426, T1806;
docs/proposals/restoring-apps.md, "Coming back"), under our compositor, which says which and when.
The rules by themselves are restoreStarts.test.mjs's.

The apps are desktop entries whose program is a script of this check's: it notes that it was started
(and with which token), says so to a stand-in for the person's service manager (the units' runs, on a
bus that only the system helper sees), and runs the components' test app as that app's window. One
session opens the apps and is signed out of; the next one, on the same record, is looked at.

- four apps come back, the one that had the keyboard first and alone, two at a time, each started
  once, with no token of a press, also with a press on the menu bar between; one that the person
  then quits is neither offered nor, after the next sign-out, started;
- one that is gone and one that ends at once are given up at once, not after the compositor's 60 s,
  with one line in the log, which names no app;
- one that runs with no window already is neither started nor given up;
- the program killed between an app's start and what it says of it: the next one starts nobody twice;
- with the setting off, nobody is started; the person's own file of it (reopen.json) is what the
  program tells the compositor, on and off, and with it off the question has no box;
- the box "Open Them Again When You Sign In" of the question before a sign-out, pressed in the menu
  bar against stand-ins of the login and the leave services: left ticked, the apps come back at the
  next sign-in; unticked, none does and none is offered. The leave service's socket is under /run,
  where only the base makes folders: these run a copy of the program that names one of their own;
- one that the person opens by hand while the list names it asks for its windows itself, and the
  program's call that comes afterwards is nothing to it: no window, none raised, no launch;
- with Shift held at the sign-in, one that runs is asked nothing, and what was open is offered in a
  notification: Open starts each that is still here, once; Not Now ends the offer.

The compositor's binary as for the painter's (painter.py); without one all of it is UNJUDGED, except
on arm64 in the workflow, where a missing one is a FAIL. kit-system-fake-units (desktop/system; from
target/addon or cargo's release folder) and the test app (packages/components/test/app/shell.tsx) are built before. Linux:

    python3 ../desktop/apps/shell/test/apps_again.py

Each check prints PASS or FAIL with what it saw; the exit status is the number of failures."""
import glob, json, os, re, select, shutil, signal, socket, struct, subprocess, sys, tempfile, threading, time

HERE = os.path.dirname(os.path.abspath(__file__))
KIT = os.path.abspath(os.path.join(HERE, "..", "..", "..", "..", "kit"))
for folder in (("tests", "lib"), ("packages", "components", "test"), ("..", "desktop", "apps", "shell-launcher", "test")):
    sys.path.insert(0, os.path.join(KIT, *folder))
from checks import check, failures  # noqa: E402
from compositor import COMPOSITOR, ask, wait_for  # noqa: E402
from shell import BUNDLE as TEST_APP  # noqa: E402
from launcher import BAR, BUNDLE, HELPER, Desktop, ask_ok  # noqa: E402
from login_stand_in import CALL, DESTINATION, ERROR, ERROR_NAME, MEMBER, REPLY_SERIAL, SENDER, SIGNATURE, RETURN, Login, padded, text  # noqa: E402
from kitapp import CLI, NODE  # noqa: E402

FAKE_UNITS = next((path for path in (os.path.join(KIT, folder, "kit-system-fake-units") for folder in (os.path.join("target", "addon"), os.path.join("system", "target", "release")))
                   if os.access(path, os.X_OK)), None)
A, B, C, D = (f"org.example.{n}" for n in ("Anna", "Ben", "Cleo", "Dora"))
GONE, QUITS = "org.example.Gone", "org.example.Quits"
# An app reached on the bus, that says which launches it hears (packages/components/test/app/restoreWindows.tsx).
RITA = "org.example.Rita"
RITA_BUNDLE = os.path.join(KIT, "packages", "components", "test", "app", "dist", "restoreWindows.mjs")
BACKGROUND = "/user.slice/user-1000.slice/user@1000.service/background.slice"

# An app's program. What it is to do is in the file of its name under "behave": "exit" (it ends at
# once, by a fault), "hold S" (its window comes S seconds later), "stop" (it stops the desktop's
# program, which the check lets go on or kills; once).
APP = """import fcntl, json, os, signal, socket, subprocess, sys, time
work, id = os.path.dirname(os.path.abspath(__file__)), sys.argv[1]
given = json.load(open(os.path.join(work, "given.json")))
sys.path[:0] = given["path"]
from compositor import ask, wait_for


def tell(**what):
    with open(os.path.join(work, "events"), "a") as f:
        f.write(json.dumps({"app": id, "at": time.monotonic(), "pid": os.getpid(), **what}) + "\\n")


try:
    how = open(os.path.join(work, "behave", id)).read().split()
except OSError:
    how = []
tell(what="began", token=os.environ.get("XDG_ACTIVATION_TOKEN", ""))
if how[:1] == ["stop"]:
    os.remove(os.path.join(work, "behave", id))
    pid_file = os.path.join(work, "program.pid")
    wait_for(lambda: os.path.exists(pid_file), 15, 0.02)
    os.kill(int(open(pid_file).read()), signal.SIGSTOP)
    tell(what="runs")
else:
    tell(what="runs")
if how[:1] == ["exit"]:
    time.sleep(0.3)
    tell(what="ended", fault=True)
    sys.exit(1)
if how[:1] == ["hold"]:
    time.sleep(float(how[1]))
ctl = given["ctl"]
with open(os.path.join(work, "units.lock"), "w") as lock:
    # The compositor takes an app's id from its unit as it connects; the check says which unit that is.
    fcntl.flock(lock, fcntl.LOCK_EX)
    ask(ctl, {"cmd": "test_units", "entries": given["entries"], "group": f"/user.slice/user-1000.slice/user@1000.service/app.slice/app-{id}-1.scope"})
    # One app has a folder of its own, with its declaration, what it keeps and what it says.
    own = given["own"].get(id)
    app = subprocess.Popen([given["node"], given["cli"], "start", "--bundle", own["bundle"] if own else given["bundle"]],
                           cwd=own["folder"] if own else os.path.dirname(given["bundle"]),
                           env=dict(given["env"], KIT_APP_ID=id, **(own["env"] if own else {})),
                           stderr=open(os.path.join(own["folder"], "said"), "a") if own else None)
    tell(what="process", process=app.pid)
    is_shown = wait_for(lambda: any(w["app_id"] == id and w["mapped"] for w in ask(ctl, {"cmd": "windows"})["windows"]), 40, 0.05)
    tell(what="shown" if is_shown else "never-shown")
    ask(ctl, {"cmd": "test_units", "entries": given["entries"], "group": given["background"]})
app.wait()
tell(what="ended", fault=False)
"""


class Person:
    """One person's machine: the record, the installed apps, and the sessions one after another.
    `has_work`: the login service says a program of theirs has work under way."""

    def __init__(self, has_work=False):
        self.stand = tempfile.mkdtemp(prefix="t1806-", dir="/tmp")
        for name in ("state", "behave", "bin", "creds", "home"):
            os.mkdir(os.path.join(self.stand, name), 0o700)
        self.at = lambda *p: os.path.join(self.stand, *p)
        with open(self.at("app.py"), "w") as f:
            f.write(APP)
        # (What the session ready tells the person's service manager goes nowhere.)
        with open(self.at("bin", "systemctl"), "w") as f:
            f.write("#!/bin/sh\nexit 0\n")
        os.chmod(self.at("bin", "systemctl"), 0o755)
        self.buses = []
        self.apps_bus, self.units_bus = self.bus("apps"), self.bus("units")
        self.work = Work(self.stand, "login") if has_work else None
        login = f"DBUS_SYSTEM_BUS_ADDRESS='{self.work.address}' " if self.work else ""
        with open(self.at("helper"), "w") as f:
            f.write(f"#!/bin/sh\n{login}DBUS_SESSION_BUS_ADDRESS='{self.units_bus}' exec '{HELPER}' \"$@\"\n")
        os.chmod(self.at("helper"), 0o755)
        self.units = subprocess.Popen([FAKE_UNITS], stdin=subprocess.PIPE, stdout=subprocess.PIPE, text=True,
                                      env=dict(os.environ, DBUS_SESSION_BUS_ADDRESS=self.units_bus))
        assert self.units.stdout.readline().strip() == "fake-units: ready"
        self.note = socket.socket(socket.AF_UNIX, socket.SOCK_DGRAM)
        self.note.bind(self.at("notify"))
        self.d, self.events, self.starts = None, [], 0
        self.bundle = BUNDLE
        self.lock, self.telling = threading.Lock(), threading.Lock()
        self.is_over = False
        self.pump = threading.Thread(target=self.follow, daemon=True)
        open(self.at("events"), "w").close()
        # The framework keeps an app's session in its data folder, which counts only at <id>/data.
        os.makedirs(self.at("rita", RITA, "data"))
        with open(self.at("rita", "package.json"), "w") as f:
            json.dump({"name": "rita", "private": True, "kit": {"id": RITA, "titleBar": "hidden", "size": [320, 220]}}, f)
        self.pump.start()

    def bus(self, name):
        address = f"unix:path={self.at(name + '.bus')}"
        daemon = subprocess.run(["dbus-daemon", "--session", "--fork", "--print-pid=1", f"--address={address}"], capture_output=True, text=True, check=True)
        self.buses.append(int(daemon.stdout.split()[0]))
        return address

    def follow(self):
        """What the apps' scripts say, and what of it the service manager's stand-in is told."""
        with open(self.at("events")) as f:
            line = ""
            while not self.is_over:
                line += f.readline()
                if not line.endswith("\n"):
                    time.sleep(0.01)
                    continue
                said, line = json.loads(line), ""
                if said["what"] in ("runs", "ended"):
                    self.unit(said["app"], said["pid"], said["what"], said.get("fault"))
                    if said["what"] == "runs":
                        open(self.at("seen-" + said["app"]), "w").close()
                with self.lock:
                    self.events.append(said)

    def unit(self, app, pid, what, fault):
        unit, start = f"app-{app}@{pid}.service", f"{pid:032x}"
        if what == "runs":
            steps = [{"unit": unit, "active": "active", "sub": "running", "start": start, "job": 0, "result": "success", "code": 0, "status": 0}]
        elif fault:
            steps = [{"unit": unit, "active": "failed", "sub": "failed", "start": start, "job": 0, "result": "exit-code", "code": 1, "status": 1}]
        else:
            steps = [{"removed": unit}]
        with self.telling:
            self.tell_units(steps)

    def tell_units(self, steps):
        for step in steps:
            self.units.stdin.write(json.dumps(step) + "\n")
            self.units.stdin.flush()
            while (answer := self.units.stdout.readline().strip()) != "fake-units: set":
                assert answer, "the service manager's stand-in ended"

    def seen(self, what, app=None):
        with self.lock:
            return [e for e in self.events if e["what"] == what and app in (None, e["app"])]

    def behaves(self, app, how):
        with open(self.at("behave", app), "w") as f:
            f.write(how)

    def install(self, desktop, app):
        desktop.install(app, app.split(".")[-1], command=f"/usr/bin/env python3 {self.at('app.py')} {app}")
        if app == RITA:
            with open(os.path.join(desktop.apps, app + ".desktop"), "a") as f:
                f.write("DBusActivatable=true\n")

    def launches(self):
        """The launches that the app with the folder of its own has heard."""
        try:
            with open(self.at("rita", "launches")) as f:
                return [json.loads(l)["kind"] for l in f if l.endswith("\n")]
        except OSError:
            return []

    def rita_said(self):
        try:
            with open(self.at("rita", "said"), errors="replace") as f:
                return f.read()
        except OSError:
            return ""

    def sign_in(self, installed, is_shift_held=False, settings=None):
        """A session: the compositor in a person's session, with the desktop's program. `settings`:
        what Settings has written of opening apps again."""
        self.starts += 1
        with self.lock:
            self.events.clear()
        for name in os.listdir(self.stand):
            if name.startswith("seen-"):
                os.remove(self.at(name))
        env = {"DBUS_SESSION_BUS_ADDRESS": self.apps_bus, "KIT_SYSTEM_HELPER": self.at("helper")}
        session = {"STATE_DIRECTORY": self.at("state"), "NOTIFY_SOCKET": self.at("notify"), "CREDENTIALS_DIRECTORY": self.at("creds"),
                   "DBUS_SYSTEM_BUS_ADDRESS": f"unix:path={self.at('no-system-bus')}", "ROUGE_COMPOSITOR_TEST_PLACES_MS": "50",
                   "PATH": self.at("bin") + ":" + os.environ["PATH"]}

        if os.path.exists(self.at("creds", "permit")):
            os.remove(self.at("creds", "permit"))
        if is_shift_held:
            session["ROUGE_COMPOSITOR_TEST_SHIFT"] = "1"
            with open(self.at("creds", "permit"), "w") as f:
                f.write(str(time.clock_gettime_ns(time.CLOCK_BOOTTIME) // 1000 + 15_000_000))
        for name in ("launches", "said"):
            if os.path.exists(self.at("rita", name)):
                os.remove(self.at("rita", name))

        def prepare(desktop):
            for app in installed:
                self.install(desktop, app)
            # What the apps' scripts need is there before the program that starts them.
            given = {"path": [os.path.join(KIT, "packages", "components", "test"), os.path.join(KIT, "tests", "lib")],
                     "ctl": desktop.at("desktop.control"), "entries": desktop.apps, "node": os.path.realpath(NODE), "cli": CLI,
                     "bundle": TEST_APP, "background": BACKGROUND,
                     "env": {"PATH": os.environ["PATH"], "HOME": self.at("home"), "XDG_RUNTIME_DIR": desktop.work, "WAYLAND_DISPLAY": "desktop",
                             "DBUS_SESSION_BUS_ADDRESS": self.apps_bus, "SHELL_TEST_MODE": "window", "RUNE_CPU_FIRST": "only",
                             "KIT_ADDON": os.environ.get("KIT_ADDON") or os.path.join(KIT, "target", "addon", "kit_node_host.node"),
                             "KIT_SYSTEM_HELPER": "/nonexistent"},
                     "own": {RITA: {"bundle": RITA_BUNDLE, "folder": self.at("rita"),
                                    "env": {"RESTORE_OUT": self.at("rita", "launches"), "RESTORE_ROWS": '["a"]', "RESTORE_OPEN": '["a"]', "RESTORE_ANOTHER": "1",
                                            "XDG_DATA_HOME": self.at("rita", RITA, "data"), "KIT_TRACE_WINDOW": "1"}}}}
            with open(self.at("given.json"), "w") as f:
                json.dump(given, f)
            if settings is not None:
                os.makedirs(desktop.at("home", "config", "desktop"), exist_ok=True)
                with open(desktop.at("home", "config", "desktop", "reopen.json"), "w") as f:
                    json.dump(settings, f)

        self.d = Desktop(self.bundle, env, prepare=prepare, compositor_env=session)
        return self.d

    def program(self):
        """The desktop's program's number, written for the app that is to kill it."""
        pid = wait_for(self.d.pid, 15, 0.02)
        with open(self.at("program.pid.new"), "w") as f:
            f.write(str(pid))
        os.rename(self.at("program.pid.new"), self.at("program.pid"))
        return pid

    def open_apps(self, apps, are_in_sight=True):
        """The person opens these, the last one in front. Each is waited for until its window has been
        in sight, since only such a one comes back; but for one that opens wholly behind another."""
        for app in apps:
            subprocess.Popen(["/usr/bin/env", "python3", self.at("app.py"), app], start_new_session=True)
            assert wait_for(lambda: self.seen("shown", app), 60, 0.05), (app, self.events, self.d.text()[-2000:])
            if are_in_sight:
                assert wait_for(lambda: self.window(app)["seen"], 10, 0.05), (app, self.window(app))

    def window(self, app):
        return next(w for w in ask(self.d.ctl, {"cmd": "windows"})["windows"] if w["app_id"] == app and w["mapped"])

    def bring_forward(self, app):
        """The person clicks the edge of its window, if another has the keyboard."""
        w = self.window(app)
        if not w["focused"]:
            ask_ok(self.d.ctl, {"cmd": "test_click", "x": w["x"] + 4, "y": w["y"] + w["height"] / 2})
        assert wait_for(lambda: self.window(app)["focused"], 5, 0.02), (app, w)

    def restore(self):
        return ask(self.d.ctl, {"cmd": "test_places"})["restore"]

    def open_ids(self):
        return sorted(w["app_id"] for w in ask(self.d.ctl, {"cmd": "windows"})["windows"] if w["mapped"])

    def stacked(self):
        """The apps as the compositor will bring them back: the one with the keyboard, then the others
        from the front to the back."""
        windows = [w for w in ask(self.d.ctl, {"cmd": "windows"})["windows"] if w["mapped"]][::-1]
        windows.sort(key=lambda w: not w["focused"])
        return [w["app_id"] for w in windows]

    def began(self):
        return [e["app"] for e in self.seen("began")]

    def comes_back(self, apps, timeout=60):
        """Whether all of these come to have a window, and nobody is waited for any more."""
        return bool(wait_for(lambda: self.open_ids() == sorted(apps) and not self.restore()["coming"] and not self.restore()["told"]["start"], timeout, 0.1))

    def sign_out(self):
        """As the account service does it: the compositor is told first, then everything ends."""
        assert wait_for(lambda: not ask(self.d.ctl, {"cmd": "test_places"})["due"], 10, 0.05)
        with socket.socket(socket.AF_UNIX, socket.SOCK_STREAM) as s:
            s.connect(os.path.join(self.d.work, "rouge-compositor", "session"))
            s.settimeout(5)
            s.sendall(b'{"method":"com.rougeos.Session.Ending","parameters":{}}\0')
            assert s.recv(4096)
        self.end(f"session-{self.starts}")

    def end(self, name):
        if self.d is None:
            return
        processes = [e["process"] for e in self.seen("process")]
        self.d.stop(f"apps-again-{self.stand[-6:]}-{name}")
        self.d = None
        # The apps end with their display; one that does not is ended.
        wait_for(lambda: not any(os.path.exists(f"/proc/{p}") for p in processes), 10, 0.1)
        for p in processes:
            if os.path.exists(f"/proc/{p}"):
                os.kill(p, signal.SIGKILL)
        for name in ("notify",):
            while select.select([self.note], [], [], 0)[0]:
                self.note.recv(4096)

    def over(self):
        self.end("over")
        self.is_over = True
        self.pump.join(5)
        self.units.kill()
        if self.work:
            self.work.stop()
        for pid in self.buses:
            os.kill(pid, signal.SIGTERM)
        shutil.rmtree(self.stand, ignore_errors=True)


def came_back(person):
    apps = [A, B, C, D]
    person.sign_in(apps)
    person.open_apps([D, C, B, A])
    first, second, third, fourth = expected = person.stacked()
    person.sign_out()
    # The first is slow to show, and so are the two after it: the fourth is started after the press
    # below, however long the bar takes to be there.
    for app in (first, second, third):
        person.behaves(app, "hold 2")
    d = person.sign_in(apps)
    wait_for(lambda: person.seen("began"), 30, 0.02)
    # A press on the bar while the first app is coming: what is started after it takes no token of it.
    is_drawn = wait_for(lambda: d.node("menu-bar-clock"), 10, 0.02)
    ask_ok(d.ctl, {"cmd": "test_click", "x": BAR[0], "y": BAR[1]})
    pressed = time.monotonic()
    is_back = person.comes_back(apps)
    began = person.seen("began")
    order = [e["app"] for e in began]
    check("again.all-come-back", is_back and sorted(order) == sorted(apps), {"windows": person.open_ids(), "started": order, "restore": person.restore()})
    check("again.the-front-one-first-then-two-at-a-time",
          len(expected) == 4 and order[:1] == [first] and set(order[1:3]) == {second, third} and order[3:] == [fourth],
          {"started": order, "expected": expected})
    after = [e["app"] for e in began if e["at"] > pressed]
    check("again.no-token-of-a-press", is_drawn and fourth in after and not any(e["token"] for e in began),
          {"started after the press": after, "tokens": {e["app"]: e["token"] for e in began}})

    # The person quits one, seconds after the sign-in: it did not break, and is not offered.
    os.kill(next(e["process"] for e in person.seen("process", D)), signal.SIGTERM)
    wait_for(lambda: D not in person.open_ids() and person.seen("ended", D), 10, 0.05)
    time.sleep(1)
    after_quit = person.restore()
    check("again.one-that-was-quit-is-not-offered", after_quit["told"]["offer"] == [] and after_quit["coming"] == [] and person.open_ids() == [A, B, C],
          {"restore": after_quit, "windows": person.open_ids()})
    person.sign_out()
    person.sign_in(apps)
    is_back = person.comes_back([A, B, C])
    time.sleep(2)
    check("again.one-that-was-quit-stays-shut", is_back and sorted(person.began()) == [A, B, C] and person.restore()["told"]["offer"] == [],
          {"started": person.began(), "restore": person.restore()})


def given_up(person):
    apps = [A, B, GONE, QUITS]
    person.sign_in(apps)
    person.open_apps([QUITS, GONE, B, A])
    person.sign_out()
    person.behaves(QUITS, "exit")
    d = person.sign_in([A, B, QUITS])
    signed_in = time.monotonic()
    is_over = bool(wait_for(lambda: person.open_ids() == [A, B] and not person.restore()["coming"], 30, 0.1))
    took = time.monotonic() - signed_in
    lines = [l for l in d.text().splitlines() if "[restore]" in l]
    check("again.gone-and-ended-are-given-up-at-once", is_over and sorted(person.began()) == sorted([A, B, QUITS]) and person.restore()["told"]["offer"] == [],
          {"seconds": round(took, 1), "started": person.began(), "windows": person.open_ids(), "restore": person.restore()})
    check("again.one-line-that-names-no-app", len(lines) == 1 and "appMissing" in lines[0] and "org.example" not in lines[0], {"lines": lines})


def killed(person):
    """The program ends between an app's start and what it says of it. A program says so within
    milliseconds of the start, so here that start is the check's own, while the program stands still:
    the app runs, shows nothing yet, and nobody has said that it started."""
    apps = [B, A]
    person.sign_in(apps)
    person.open_apps([B, A])
    order = person.stacked()
    person.sign_out()
    person.behaves(B, "stop")
    person.behaves(A, "hold 12")
    d = person.sign_in(apps)
    first = person.program()
    is_named = bool(wait_for(lambda: A in person.restore()["told"]["start"] and person.open_ids() == [B], 40, 0.05))
    subprocess.Popen(["/usr/bin/env", "python3", person.at("app.py"), A], start_new_session=True)
    is_running = bool(wait_for(lambda: os.path.exists(person.at("seen-" + A)), 20, 0.05))
    os.kill(first, signal.SIGKILL)
    is_back = person.comes_back(apps)
    time.sleep(2)
    again = d.pid()
    check("again.a-program-killed-between-starts-none-twice",
          order == [B, A] and is_named and is_running and is_back and sorted(person.began()) == sorted(apps) and again != first,
          {"order": order, "named": is_named, "started": person.began(), "program": [first, again], "restore": person.restore()})


def windowless(person):
    """As Files on the image: it runs from the sign-in on, with no window, before the compositor names
    it. Here its unit is all there is of it, so it never asks for its window."""
    apps = [A, B, C]
    person.sign_in(apps)
    person.open_apps([C, B, A])
    first, idle, last = expected = person.stacked()
    person.sign_out()
    person.unit(idle, 999999, "runs", False)
    person.sign_in(apps)
    is_back = bool(wait_for(lambda: person.open_ids() == sorted([first, last]), 30, 0.1))
    time.sleep(2)
    restore = person.restore()
    waiting = sorted({e["app"] for e in restore["coming"]})
    check("again.one-that-runs-is-not-started-nor-given-up",
          len(expected) == 3 and is_back and sorted(person.began()) == sorted([first, last]) and waiting == [idle] and restore["told"]["start"] == [],
          {"started": person.began(), "runs already": idle, "windows": person.open_ids(), "restore": restore})


def setting_off(person):
    apps = [A, B]
    person.sign_in(apps)
    person.open_apps([B, A])
    person.sign_out()
    record = person.at("state", "windows.json")
    with open(record) as f:
        kept = json.load(f)
    had = len(kept["entries"])
    kept["is_on"] = False
    with open(record, "w") as f:
        json.dump(kept, f)
    d = person.sign_in(apps, settings={"isReopeningApps": False})
    wait_for(lambda: d.node("menu-bar-clock"), 20, 0.05)
    time.sleep(5)
    check("again.setting-off-starts-nobody", had == 2 and person.began() == [] and person.open_ids() == [] and person.restore()["told"]["on"] is False,
          {"entries before": had, "started": person.began(), "restore": person.restore()})


def opened_by_hand(person):
    """The person, or the session, starts an app while the list still names it: it has its windows by
    its own asking, and the program's call comes to it afterwards."""
    apps = [B, RITA]
    person.sign_in(apps)
    # Ben has the keyboard at the end, and is started first: the one that stops the program, so that
    # Rita is named to it only afterwards. (Rita before Ben: her small window would open wholly behind
    # his, and one that nobody has seen does not come back.)
    person.open_apps([RITA, B])
    person.bring_forward(B)
    order = person.stacked()
    person.sign_out()
    person.behaves(B, "stop")
    d = person.sign_in(apps)
    program = person.program()
    # Named to the program, which does not run: what the compositor said waits for it.
    is_named = bool(wait_for(lambda: RITA in [e for e in person.restore()["told"]["start"]] and person.open_ids() == [B], 40, 0.05))
    named = person.restore()
    try:
        person.open_apps([RITA], are_in_sight=False)
        is_given = bool(wait_for(lambda: not person.restore()["coming"], 15, 0.05))
        time.sleep(1)
        stacked, heard = person.stacked(), person.launches()
    finally:
        os.kill(program, signal.SIGCONT)
    is_called = bool(wait_for(lambda: "launch:without-press" in person.rita_said() or len(person.launches()) > len(heard), 20, 0.05))
    time.sleep(2)
    windows = person.open_ids()
    check("again.one-opened-by-hand-has-one-window-each",
          order == [B, RITA] and is_named and is_given and windows == sorted([B, RITA]) and person.began() == [B, RITA],
          {"order": order, "named": is_named, "then": named["told"], "windows": windows, "started": person.began(),
           "lines": [l[-200:] for l in d.text().splitlines() if "[restore]" in l][-3:]})
    asking = [w["app_id"] for w in ask(d.ctl, {"cmd": "windows"})["windows"] if w["attention"]]
    check("again.a-call-after-it-has-its-windows-is-nothing",
          is_given and heard == ["restore"] and is_called and person.launches() == ["restore"] and person.stacked() == stacked and asking == [],
          {"called": is_called, "launches": person.launches(), "before": stacked, "after": person.stacked(), "asking": asking,
           "program": d.pid() == program})


def nodes(d, pattern):
    """The tree's nodes whose whole id matches."""
    def walk(node):
        yield node
        for child in node.get("children") or []:
            yield from walk(child)
    return [n for n in walk(d.tree()) if re.fullmatch(pattern, str(n.get("id") or ""))]


def press_on_the_banner(d, answer):
    """A press on one of the offer's two answers, which show under the pointer. Whether it was there."""
    def centre(node):
        # The banners' surface is at the screen's end, under the bar.
        x, y, w, h = node["bounds"]
        return round(1200 - 384 + x + w / 2), round(28 + y + h / 2)
    banner = next(iter(wait_for(lambda: nodes(d, r"banner-appsLeft-\d+"), 15, 0.05) or []), None)
    if not banner:
        return False
    time.sleep(0.6)
    x, y = centre(nodes(d, r"banner-appsLeft-\d+")[0])
    ask_ok(d.ctl, {"cmd": "test_motion", "x": x, "y": y})
    action = next(iter(wait_for(lambda: nodes(d, rf"banner-appsLeft-\d+-action-{answer}"), 3, 0.05) or []), None)
    if not action:
        return False
    time.sleep(0.3)
    x, y = centre(nodes(d, rf"banner-appsLeft-\d+-action-{answer}")[0])
    ask_ok(d.ctl, {"cmd": "test_click", "x": x, "y": y})
    return True


def offered(person, apps):
    """A session that did not start them again (Shift held), with what was open offered."""
    person.sign_in(apps)
    person.open_apps(apps[::-1])
    person.sign_out()
    d = person.sign_in(apps, is_shift_held=True)
    wait_for(lambda: d.node("menu-bar-clock"), 20, 0.05)
    return d


class Work(Login):
    """The login service's list of lines, with one of the person's that says a program of theirs, no
    app, has work under way: the question before a sign-out asks about it."""

    def serve(self):
        while (m := self.read()) is not None:
            kind, fields, serial, _ = m
            if kind != CALL:
                continue
            to = [(REPLY_SERIAL, "u", serial), (DESTINATION, "s", fields[SENDER])]
            if fields.get(MEMBER) != "ListInhibitors":
                self.send(ERROR, to + [(ERROR_NAME, "s", "org.freedesktop.DBus.Error.UnknownMethod"), (SIGNATURE, "g", "s")], text("no"))
                continue
            one = b""
            for word in ("shutdown", "a program", "Copying", "block"):
                one = padded(one, 4) + text(word)
            one = padded(one, 4) + struct.pack("<II", os.getuid(), 1)
            # The array's length, then its structs, each at a multiple of 8.
            self.send(RETURN, to + [(SIGNATURE, "g", "a(ssssuu)")], padded(struct.pack("<I", len(one)), 8) + one)


class Leave:
    """The base's leave service (os/services/leave): it lets whoever asks prepare, and says "begun" to
    a sign-out, which it then never ends."""

    SOCKET = b"/run/rouge-leave/socket"

    def __init__(self, person):
        """At a socket in the person's stand, which a copy of the program is made to name."""
        self.calls, self.held = [], []
        path = person.at("leave.sock")
        with open(BUNDLE, "rb") as f:
            built = f.read()
        if built.count(self.SOCKET) != 1:
            raise RuntimeError(f"the program names the leave service's socket {built.count(self.SOCKET)} times")
        person.bundle = os.path.join(os.path.dirname(BUNDLE), "app.leave.mjs")
        with open(person.bundle, "wb") as f:
            f.write(built.replace(self.SOCKET, path.encode()))
        self.copy = person.bundle
        self.sock = socket.socket(socket.AF_UNIX, socket.SOCK_STREAM)
        self.sock.bind(path)
        self.sock.listen()
        threading.Thread(target=self.serve, daemon=True).start()

    def serve(self):
        while True:
            try:
                line, _ = self.sock.accept()
            except OSError:
                return
            self.held.append(line)
            threading.Thread(target=self.answer, args=(line,), daemon=True).start()

    def answer(self, line):
        said = b""
        while True:
            try:
                chunk = line.recv(4096)
            except OSError:
                return
            if not chunk:
                return
            said += chunk
            while b"\0" in said:
                call, said = said.split(b"\0", 1)
                method = json.loads(call)["method"].rsplit(".", 1)[1]
                self.calls.append(method)
                state = "ready" if method == "Prepare" else "begun"
                line.sendall(json.dumps({"parameters": {"state": state}, **({"continues": True} if state == "begun" else {})}).encode() + b"\0")

    def over(self):
        self.sock.close()
        for line in self.held:
            line.close()
        os.remove(self.copy)


def click_node(d, node):
    x, y, w, h = node["bounds"]
    ask_ok(d.ctl, {"cmd": "test_click", "x": round(x + w / 2), "y": round(y + h / 2)})


def asked_to_sign_out(d):
    """The person chooses Sign Out in the system menu. The question, or None."""
    def walk(node):
        yield node
        for child in node.get("children") or []:
            yield from walk(child)

    def row():
        menu = d.node("menu-bar-system-menu")
        rows = [n for n in walk(menu or {}) if n.get("role") == "menuitem"]
        # (With the ellipsis, once the work under way is known.)
        return next((n for n in rows if str(n.get("label")).startswith("Sign Out") and str(n.get("label")).endswith("\u2026")), None)

    mark = wait_for(lambda: d.node("menu-bar-system"), 20, 0.05)
    if not mark:
        return None
    for _ in range(5):
        if not d.node("menu-bar-system-menu"):
            click_node(d, mark)
        if chosen := wait_for(row, 4, 0.1):
            time.sleep(0.3)
            click_node(d, row() or chosen)
            break
        click_node(d, mark)
        time.sleep(0.5)
    question = wait_for(lambda: d.node("session-question"), 10, 0.05)
    time.sleep(0.8)
    return d.node("session-question") if question else None


def box(person, leave, is_ticked):
    """A sign-out from the question, with the box left or unticked, and the next sign-in."""
    apps = [A, B]
    d = person.sign_in(apps)
    person.open_apps([B, A])
    question = asked_to_sign_out(d)
    drawn = d.node("session-question-reopen")
    if drawn and not is_ticked:
        click_node(d, drawn)
        time.sleep(0.5)
    name = "ticked" if is_ticked else "unticked"
    press = d.node("session-question-alternate")
    if press:
        click_node(d, press)
    # The apps that are asked to close may stay: the person says it again, from the bar.
    sent = lambda: "SignOut" in leave.calls
    wait_for(sent, 8, 0.1)
    check(f"again.box-{name}-sends-the-sign-out", bool(question and drawn and press and sent()),
          {"question": bool(question), "box": bool(drawn), "called": leave.calls, "restore": person.restore(), "windows": person.open_ids()})
    time.sleep(1)
    person.end(f"box-{name}")
    leave.calls.clear()
    person.sign_in(apps)
    if is_ticked:
        is_back = person.comes_back(apps)
        check("again.box-ticked-brings-them-back", is_back and sorted(person.began()) == apps, {"started": person.began(), "restore": person.restore()})
    else:
        wait_for(lambda: person.d.node("menu-bar-clock"), 20, 0.05)
        time.sleep(5)
        restore = person.restore()
        check("again.box-unticked-leaves-them-closed",
              person.began() == [] and person.open_ids() == [] and restore["coming"] == [] and restore["told"]["offer"] == [] and restore["told"]["on"] is True,
              {"started": person.began(), "restore": restore})


def box_ticked(person, leave):
    box(person, leave, True)


def box_unticked(person, leave):
    box(person, leave, False)


def setting_by_the_person(person, leave):
    """The file that Settings writes, changed while the session runs."""
    apps = [A, B]
    d = person.sign_in(apps)
    person.open_apps([B, A])
    is_first_on = person.restore()["told"]["on"]

    def choose(is_on):
        folder = d.at("home", "config", "desktop")
        os.makedirs(folder, exist_ok=True)
        with open(os.path.join(folder, ".reopen.new"), "w") as f:
            json.dump({"isReopeningApps": is_on}, f)
        os.rename(os.path.join(folder, ".reopen.new"), os.path.join(folder, "reopen.json"))
        return bool(wait_for(lambda: person.restore()["told"]["on"] is is_on, 15, 0.05))

    is_off = choose(False)
    question = asked_to_sign_out(d)
    check("again.setting-off-takes-the-box", is_first_on is True and is_off and bool(question) and d.node("session-question-reopen") is None,
          {"on at first": is_first_on, "told off": is_off, "question": bool(question)})
    person.sign_out()
    # The person's folder is the same at the next sign-in, and the file in it.
    person.sign_in(apps, settings={"isReopeningApps": False})
    wait_for(lambda: person.d.node("menu-bar-clock"), 20, 0.05)
    time.sleep(5)
    check("again.setting-off-by-the-person-starts-nobody", person.began() == [] and person.open_ids() == [] and person.restore()["told"]["on"] is False,
          {"started": person.began(), "restore": person.restore()})
    d = person.d
    is_on = choose(True)
    check("again.setting-on-again-is-told", is_on, person.restore())


def named_on_disk(person, d):
    """The files of the desktop's program that hold the offer's notice."""
    found = []
    for path in glob.glob(d.at("home", "**", "notices.db*"), recursive=True):
        with open(path, "rb") as f:
            if b"appsLeft" in f.read():
                found.append(os.path.basename(path))
    return found


def offer_opened(person):
    d = offered(person, [A, B, C])
    # One of the three is removed before the notice is answered.
    os.remove(os.path.join(d.apps, C + ".desktop"))
    counted = lambda: "2 of the 3 apps" in json.dumps(nodes(d, r"banner-appsLeft-\d+"))
    is_counted = bool(wait_for(counted, 20, 0.1))
    had = person.began()
    said, on_disk = d.text(), named_on_disk(person, d)
    pressed = press_on_the_banner(d, "open")
    # Twice: the second press finds no notice.
    action = nodes(d, r"banner-appsLeft-\d+-action-open")
    if action:
        x, y, w, h = action[0]["bounds"]
        ask_ok(d.ctl, {"cmd": "test_click", "x": round(1200 - 384 + x + w / 2), "y": round(28 + y + h / 2)})
    is_back = person.comes_back([A, B])
    time.sleep(2)
    check("again.the-offer-counts-what-is-still-here", is_counted and had == [] and on_disk == [],
          {"counted": is_counted, "started before": had, "on disk": on_disk})
    check("again.open-starts-each-of-the-rest-once",
          pressed and is_back and sorted(person.began()) == [A, B] and person.restore()["told"]["offer"] == [] and not nodes(d, r"banner-appsLeft-\d+"),
          {"pressed": pressed, "started": person.began(), "windows": person.open_ids(), "restore": person.restore()})
    check("again.the-offer-names-no-app-in-the-log", not any(app in line for line in said.splitlines() if "notice" in line.lower() for app in (A, B, C)),
          {"lines": [l[-160:] for l in said.splitlines() if "notice" in l.lower()][-3:]})


def offer_refused(person):
    d = offered(person, [A, B])
    pressed = press_on_the_banner(d, "dismiss")
    is_gone = bool(wait_for(lambda: person.restore()["told"]["offer"] == [], 10, 0.1))
    time.sleep(2)
    check("again.not-now-ends-the-offer", pressed and is_gone and person.began() == [] and person.open_ids() == [] and person.restore()["coming"] == [],
          {"pressed": pressed, "started": person.began(), "restore": person.restore()})


def shift_held(person):
    apps = [B, RITA]
    person.sign_in(apps)
    person.open_apps([RITA, B])
    person.sign_out()
    person.sign_in(apps, is_shift_held=True)
    person.open_apps([RITA])
    time.sleep(3)
    told = person.restore()["told"]
    check("again.with-shift-one-that-runs-is-asked-nothing",
          person.launches() == ["activate"] and "launch:without-press" not in person.rita_said() and person.began() == [RITA]
          and told["start"] == [] and B in told["offer"],
          {"launches": person.launches(), "started": person.began(), "told": told})


def main():
    if not os.access(COMPOSITOR, os.X_OK):
        is_required = os.environ.get("GITHUB_ACTIONS") and os.uname().machine == "aarch64"
        print(f"{'FAIL' if is_required else 'UNJUDGED'} again: no compositor at {COMPOSITOR}", flush=True)
        return 1 if is_required else 0
    if FAKE_UNITS is None:
        check("again.stand-in", False, "no kit-system-fake-units in target/addon or ../desktop/system/target/release (the build job or behaviour.sh makes it)")
        return 1
    for name, scenario in (("came-back", came_back), ("given-up", given_up), ("killed", killed), ("windowless", windowless), ("setting-off", setting_off),
                           ("opened-by-hand", opened_by_hand), ("shift-held", shift_held),
                           ("offer-opened", offer_opened), ("offer-refused", offer_refused)):
        ran(name, scenario, Person())
    for name, scenario in (("box-ticked", box_ticked), ("box-unticked", box_unticked), ("setting-by-the-person", setting_by_the_person)):
        person = Person(has_work=True)
        try:
            leave = Leave(person)
        except Exception as e:  # noqa: BLE001
            check(f"again.{name}-ran", False, {"error": repr(e)[:500]})
            person.over()
            continue
        try:
            ran(name, lambda p: scenario(p, leave), person)
        finally:
            leave.over()
    return len(failures)


def ran(name, scenario, person):
    try:
        scenario(person)
    except Exception as e:  # noqa: BLE001 (the other scenarios still say what they see)
        check(f"again.{name}-ran", False, {"error": repr(e)[:1500], "log": person.d.text()[-3000:] if person.d else None})
    finally:
        person.over()


if __name__ == "__main__":
    sys.exit(main())
