#!/usr/bin/env python3
"""An app that the person opened and that closed before it showed a window, in the desktop's one program
under our compositor (T2794), over a stand-in for the service manager (desktop/system/fake-units). Each
app here is a stand-in: what its start did is what the manager is told, and its windows are the
compositor's test client's. The person opens each from the launcher.

- With a status that is not 0, or a signal of a fault: a dialog in the middle with the app's name, no
  notice beside it, and the keyboard where it was. A sandboxed app's own units, listed after its start,
  are no copy that ran before it.
- Nothing for a status of 0 (and no mark), for a start that hands over to a copy that ran before, for one
  that somebody asked to end (Force Quit, a signal, a stop), for one that had a window (a fault is then
  the notice's), and for one that nobody asked for.
- One that the bus reaches and that closes before it is loaded is said by the dialog alone, not by the
  launcher as well; one that was never started is the launcher's to say.
- A press at once does nothing; "Try Again" asks the manager for a new start; "Close" closes and the mark
  goes; one dialog for an app, the newest, and two apps one after the other; nothing behind the lock;
  the key to what waits, Tab, Space and Escape.

The desktop is the launcher's check's (../desktop/apps/shell-launcher/test/launcher.py).

    python3 ../desktop/apps/shell-questions/test/start_fails.py

Each check prints PASS or FAIL with what it saw; the exit status is the number of failures. Pictures of
the dialog, light and dark, are left in tests/results/start-fails."""
import json, os, subprocess, sys, time, traceback

HERE = os.path.dirname(os.path.abspath(__file__))
KIT = os.path.abspath(os.path.join(HERE, "..", "..", "..", "..", "kit"))
for folder in (("tests", "lib"), ("packages", "components", "test"), ("..", "desktop", "apps", "shell-launcher", "test"), ("..", "desktop", "apps", "shell-switcher", "test"), ("..", "desktop", "apps", "shell-dock", "test")):
    sys.path.insert(0, os.path.join(KIT, *folder))
from checks import check, failures  # noqa: E402
from compositor import COMPOSITOR, ask, wait_for  # noqa: E402
from launcher import BUNDLE, Desktop, ask_ok  # noqa: E402
from switcher import Window  # noqa: E402
from dock import FAKE_UNITS, Manager  # noqa: E402

WIDTH, HEIGHT = 1200, 800
ENTER, SPACE, TAB, ESC = 28, 57, 15, 1
SENTENCE = "“{}” closed before showing a window."
APPS = {f"org.example.{name}": name for name in ("Alpha", "Bravo", "Charlie", "Delta", "Echo", "Foxtrot", "Golf", "Hotel", "India", "Juliet", "Kilo", "Lima", "Mike", "November", "Oscar")}
# One that the bus reaches: a stand-in owns its name (kit/packages/apps/test/standIn.py).
REACHED = "org.example.November"
RESULTS = os.path.join(KIT, "tests", "results", "start-fails")


def app(name):
    return f"org.example.{name}"


class Fails:
    def __init__(self):
        self.manager = Manager(FAKE_UNITS)
        self.windows, self.starts = [], 0

        def prepare(desktop):
            for id, name in APPS.items():
                # (In the person's folder, where the compositor's check of units looks too (`window`).)
                desktop.install(id, name)
            with open(os.path.join(desktop.apps, REACHED + ".desktop"), "a") as f:
                f.write("DBusActivatable=true\n")

        self.d = Desktop(BUNDLE, {"KIT_TEST_OWNER_UNCHECKED": "1"}, prepare=prepare, compositor_env={"DBUS_SESSION_BUS_ADDRESS": self.manager.address, "ROUGE_COMPOSITOR_TEST_LATE_MS": "10000"})
        self.up = bool(wait_for(lambda: self.d.node("menu-bar-clock"), 30)) and bool(self.d.is_ready())

    def start_id(self):
        self.starts += 1
        return f"{self.starts:032x}"

    def press(self, id):
        node = wait_for(lambda: self.d.node(id), 5)
        if not node:
            raise LookupError(f"no {id} to press")
        x, y, w, h = node["bounds"]
        ask_ok(self.d.ctl, {"cmd": "test_click", "x": round(x + w / 2), "y": round(y + h / 2)})

    def launch(self, name):
        """The person opens it from the launcher."""
        self.d.chord()
        assert wait_for(lambda: self.d.now()["open"], 8, 0.02), "no launcher"
        self.d.type(name.lower())
        assert wait_for(lambda: self.d.listed()[0][:1] == [app(name)], 8, 0.05), self.d.listed()
        self.d.key(ENTER)

    def ends_of(self, unit, start):
        self.unit(unit, start, "failed", "failed", result="exit-code", code=1, status=1)

    def words(self):
        """The launcher's own words of an app that did not open."""
        return "could not be opened" in self.tree()

    def open(self, name):
        """The person opens it from the launcher: the manager is asked for a start, and tells that it runs.
        The start's id."""
        self.launch(name)
        start = self.start_id()
        assert self.manager.runs(app(name), start), "no start was asked for"
        assert self.d.is_closed()
        time.sleep(0.4)
        return start

    def ends(self, name, start, result="exit-code", code=1, status=1, active="failed"):
        self.manager.tells(app(name), start, active, result, code, status)

    def unit(self, unit, start, active="active", sub="running", **more):
        self.manager.step({"unit": unit, "active": active, "sub": sub, "start": start, "job": 0, "result": "success", "code": 0, "status": 0, **more})

    def window(self, name):
        ask_ok(self.d.ctl, {"cmd": "test_units", "entries": self.d.apps, "group": f"/user.slice/user-1000.slice/user@1000.service/app.slice/app-{app(name)}@1.service"})
        opened = Window(self.d, app(name))
        self.windows.append(opened)
        return opened

    def asked_again(self, name):
        """Whether the manager was asked for a start of the app since the last that was answered."""
        time.sleep(0.5)
        os.set_blocking(self.manager.p.stdout.fileno(), False)
        while line := self.manager.p.stdout.readline():
            self.manager.called.append(line.strip())
        os.set_blocking(self.manager.p.stdout.fileno(), True)
        return any(f'"app-{app(name)}@' in line for line in self.manager.called)

    def surface(self):
        """The dialog. (Its surface is no node of the tree while the dialog is modal over it.)"""
        return self.d.node("start-failed")

    def said(self):
        return json.dumps(self.d.node("start-failed"), ensure_ascii=False).replace("\u2068", "").replace("\u2069", "")

    def of(self, name, timeout=8):
        """Whether the dialog of that app comes."""
        return bool(wait_for(lambda: SENTENCE.format(name) in self.said(), timeout, 0.05))

    def settled(self, name):
        came = self.of(name)
        time.sleep(0.8)
        return came

    def goes(self):
        return bool(wait_for(lambda: self.surface() is None, 5, 0.02))

    def quiet(self):
        """Nothing of it comes, in longer than anything that would bring it takes."""
        time.sleep(2.5)
        return self.surface() is None

    def tree(self):
        return json.dumps(self.d.tree(), ensure_ascii=False).replace("\u2068", "").replace("\u2069", "")

    def marked(self, name):
        return f"{name} could not open" in self.tree()

    def noticed(self, name):
        return f"{name} quit unexpectedly" in self.tree()

    def banner(self, name):
        """The notice's words, as the banner draws them (the dock's mark says the same of its icon)."""
        return "You can open it again." in self.tree() and self.noticed(name)

    def keep(self, name):
        os.makedirs(RESULTS, exist_ok=True)
        with open(os.path.join(RESULTS, f"{name}.png"), "wb") as f:
            f.write(ask(self.d.ctl, {"cmd": "picture"})["png"])

    def focused(self):
        return self.d.focused()

    def stop(self):
        for w in self.windows:
            w.close()
        self.d.stop("start-fails")
        self.manager.stop()


def the_dialog():
    q = Fails()
    try:
        behind = q.window("Alpha")
        mine = wait_for(q.focused, 10)

        start = q.open("Bravo")
        q.ends("Bravo", start)
        came = q.settled("Bravo")
        card = (q.d.node("start-failed") or {}).get("bounds") or [0, 0, 0, 0]
        x, y, w, h = card
        check("start-fails.a-status-that-is-not-0-is-said", q.up and came and 0 < w < WIDTH and abs(x + w / 2 - WIDTH / 2) <= 1 and abs(y + h / 2 - HEIGHT / 2) <= 30,
              {"card": q.said()})
        heard = q.said()
        check("start-fails.heard", "This App Couldn’t Open" in heard and SENTENCE.format("Bravo") in heard and "An app couldn’t open." in q.tree(), {"card": heard})
        check("start-fails.no-notice-beside-it", came and not q.banner("Bravo"), {"noticed": q.noticed("Bravo")})
        # (Nobody has it for a few seconds after a press that opens an app, T455: then it is given back.)
        had = wait_for(lambda: q.focused() == mine and mine, 8, 0.1)
        q.d.key(ESC)
        time.sleep(0.5)
        check("start-fails.takes-no-keyboard", had == mine and q.surface() is not None, {"was": mine, "focused": had})
        q.keep("light")
        q.d.app.call("appearance", dark=True)
        time.sleep(1.5)
        q.keep("dark")
        q.d.app.call("appearance", dark=False)
        time.sleep(0.5)
        q.press("start-failed-cancel")
        gone = q.goes()
        unmarked = bool(wait_for(lambda: not q.marked("Bravo"), 5))
        check("start-fails.ok-closes-and-the-mark-goes", gone and unmarked, {"gone": gone, "unmarked": unmarked})

        start = q.open("Charlie")
        q.ends("Charlie", start, "core-dump", 3, 11)
        came = q.of("Charlie")
        check("start-fails.a-fault-is-said", came, {"card": q.said()})
        q.press("start-failed-confirm")
        time.sleep(0.2)
        check("start-fails.a-press-at-once-does-nothing", came and q.surface() is not None and not q.asked_again("Charlie"), {"called": q.manager.called})
        check("start-fails.a-fault-before-a-window-has-no-notice", came and not q.banner("Charlie"), {})
        time.sleep(0.8)
        q.press("start-failed-confirm")
        again = q.start_id()
        asked = q.manager.runs(app("Charlie"), again)
        gone = q.goes()
        check("start-fails.try-again-opens-it", asked and gone, {"asked": q.manager.called, "gone": gone})
        # It fails again and again: one dialog, the newest.
        q.ends("Charlie", again)
        came = q.settled("Charlie")
        q.press("start-failed-cancel")
        check("start-fails.again-and-again-is-one-dialog", came and q.goes() and q.quiet(), {"card": q.said()})

        # One that the bus reaches and that closes before it is loaded: the launch is answered that it did
        # not start, before the manager says how it ended. It is said once, by the dialog.
        go = q.d.at("closes")
        env = dict(os.environ, DBUS_SESSION_BUS_ADDRESS=q.manager.address)
        app_on_bus = subprocess.Popen(["python3", os.path.join(KIT, "packages", "apps", "test", "standIn.py"), "closing", REACHED, go], env=env, stdout=subprocess.PIPE, text=True)
        try:
            assert app_on_bus.stdout.readline().strip() == "ready"
            q.launch("November")
            assert app_on_bus.stdout.readline().strip() == "asked", "not asked"
            start = q.start_id()
            q.unit(f"app-{REACHED}.service", start)
            time.sleep(0.5)
            open(go, "w").close()
            time.sleep(0.5)
            q.ends_of(f"app-{REACHED}.service", start)
            came = q.settled("November")
            time.sleep(2)
            check("start-fails.said-once-by-the-dialog", came and not q.words() and not q.d.now()["open"], {"came": came, "words": q.words(), "launcher": q.d.now()["open"]})
            q.press("start-failed-cancel")
            q.goes()
        finally:
            app_on_bus.kill()
            app_on_bus.wait()

        # One that was never started: the manager would not. The launcher says so, and no dialog comes.
        q.manager.step({"refuses": "StartTransientUnit"})
        q.launch("Oscar")
        said = bool(wait_for(lambda: q.words(), 8, 0.1))
        check("start-fails.never-started-is-the-launchers-to-say", said and q.surface() is None, {"words": q.words(), "card": q.said()})
        q.manager.step({"refuses": None})
        q.d.key(ESC)
        assert q.d.is_closed()

        start = q.open("Delta")
        q.ends("Delta", start, "success", 1, 0, "inactive")
        quiet = q.quiet()
        check("start-fails.a-status-of-0-says-nothing", quiet and not q.marked("Delta"), {"quiet": quiet, "marked": q.marked("Delta")})

        # A sandbox's own units, listed after the app's start and there when it ends.
        start = q.open("Echo")
        for number in (1, 2):
            q.unit(f"app-flatpak-{app('Echo')}-{number}.scope", q.start_id())
        time.sleep(0.5)
        q.ends("Echo", start)
        came = q.settled("Echo")
        check("start-fails.its-own-sandbox-is-no-other-copy", came, {"card": q.said()})
        q.press("start-failed-cancel")
        q.goes()

        # A copy that runs already, with no window: the new start hands over to it.
        q.unit(f"app-{app('Foxtrot')}@old.service", q.start_id())
        time.sleep(0.5)
        start = q.open("Foxtrot")
        q.ends("Foxtrot", start)
        check("start-fails.handed-to-a-running-copy", q.quiet(), {"card": q.said()})

        # Force Quit and a stop: the manager says that the unit was asked to stop.
        start = q.open("Golf")
        q.unit(f"app-{app('Golf')}@1.service", start, "deactivating", "stop-sigterm", job=7)
        time.sleep(0.3)
        q.ends("Golf", start)
        quiet = q.quiet()
        # A signal that is somebody's word, or a normal end: TERM and KILL.
        start = q.open("Hotel")
        q.ends("Hotel", start, "signal", 2, 15)
        hotel = q.quiet()
        start = q.open("Hotel")
        q.ends("Hotel", start, "signal", 2, 9)
        check("start-fails.ended-by-somebody-says-nothing", quiet and hotel and q.quiet(), {"card": q.said()})

        start = q.open("India")
        window = q.window("India")
        time.sleep(1)
        window.close()
        time.sleep(3)
        q.ends("India", start)
        check("start-fails.after-a-window-says-nothing", q.quiet(), {"card": q.said()})
        start = q.open("Juliet")
        window = q.window("Juliet")
        time.sleep(1)
        window.close()
        time.sleep(3)
        q.ends("Juliet", start, "core-dump", 3, 11)
        noticed = bool(wait_for(lambda: q.banner("Juliet"), 8, 0.1))
        check("start-fails.a-fault-after-a-window-is-the-notices", noticed and q.surface() is None, {"noticed": noticed, "card": q.said()})

        # Nobody pressed for it.
        start = q.start_id()
        q.unit(f"app-{app('Kilo')}@1.service", start)
        time.sleep(0.5)
        q.ends("Kilo", start)
        check("start-fails.one-that-nobody-asked-for-says-nothing", q.quiet(), {"card": q.said()})

        # Behind the lock.
        start = q.open("Lima")
        ask_ok(q.d.ctl, {"cmd": "lock"})
        q.ends("Lima", start)
        time.sleep(2)
        unseen = q.surface() is None
        ask_ok(q.d.ctl, {"cmd": "unlock"})
        came = q.of("Lima")
        check("start-fails.not-over-the-lock", unseen and came, {"unseen": unseen, "came": came})

        # A second app fails while the first is still there.
        second = q.open("Mike")
        q.ends("Mike", second)
        time.sleep(1)
        first = SENTENCE.format("Lima") in q.said()
        time.sleep(0.5)
        q.d.to_what_waits()
        time.sleep(0.5)
        q.d.key(ESC)
        then = q.of("Mike")
        check("start-fails.two-apps-one-after-the-other", first and then, {"first": first, "then": then, "card": q.said()})
        time.sleep(0.8)
        # The keyboard alone: the key to what waits, Tab to "Try Again", Space.
        q.d.to_what_waits()
        time.sleep(0.5)
        q.d.key(TAB)
        time.sleep(0.2)
        q.d.key(SPACE)
        again = q.start_id()
        asked = q.manager.runs(app("Mike"), again)
        check("start-fails.the-keyboard-alone", asked and q.goes(), {"asked": q.manager.called, "card": q.said()})
    finally:
        q.stop()


def main():
    if not os.path.exists(BUNDLE):
        check("start-fails.app", False, f"no bundle at {os.path.relpath(BUNDLE, KIT)} (behaviour.sh builds it)")
    elif FAKE_UNITS is None:
        check("start-fails.manager", False, "no stand-in for the service manager (kit-system-fake-units) beside the system helper")
    elif not os.access(COMPOSITOR, os.X_OK):
        if os.path.exists(os.path.join(KIT, "target", "compositor", "required")):
            check("start-fails.compositor", False, f"no compositor at {os.path.relpath(COMPOSITOR, KIT)}, and this run must have one (arm64 in the workflow)")
        else:
            print(f"UNJUDGED start-fails: SKIPPED, no compositor at {os.path.relpath(COMPOSITOR, KIT)} (KIT_COMPOSITOR)", flush=True)
    else:
        try:
            the_dialog()
        except Exception as e:  # noqa: BLE001
            lines = [f.lineno for f in traceback.extract_tb(e.__traceback__) if f.filename == __file__]
            check("start-fails.ran-to-its-end", False, {"error": repr(e), "lines": lines})
    print(f"{len(failures)} failures", flush=True)
    return len(failures)


if __name__ == "__main__":
    sys.exit(main())
