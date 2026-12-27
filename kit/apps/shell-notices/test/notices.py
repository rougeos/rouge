#!/usr/bin/env python3
"""The desktop's own notices (T1781) in the desktop's one program, under our compositor:

- with nothing to say there is no banner surface at all;
- each notice comes when its cause happens: an app that ended by a fault (with Open Again, which
  starts it), changes that may be lost, little space and almost none, a battery about to run out;
- a banner is at the top end under the bar, as wide as the design's; a press beside it reaches the
  window under it, and the keyboard stays where it was; it leaves after its time, but a critical one;
- what a banner showed is in the column under the tiles, reached and cleared with the keyboard;
- nothing is shown while the screen is locked, and what came meanwhile is in the column after;
- Do Not Disturb holds back all but the critical, and is still on after the program ended.

The desktop is the launcher's check's (apps/shell-launcher/test/launcher.py). The services are the
system helper's own stand-ins, on buses of this check's: kit-system-fake-helper, -fake-units and
-fake-power (kit/system; taken from target/addon, or from cargo's release folder). The compositor's binary as for the painter's;
without one all of it is UNJUDGED, except on arm64 in the workflow, where a missing one is a FAIL.

    python3 apps/shell-notices/test/notices.py

Each check prints PASS or FAIL with what it saw; the exit status is the number of failures."""
import json, os, re, shutil, signal, subprocess, sys, tempfile, time

HERE = os.path.dirname(os.path.abspath(__file__))
KIT = os.path.abspath(os.path.join(HERE, "..", "..", ".."))
for folder in (("tests", "lib"), ("packages", "components", "test"), ("apps", "shell-launcher", "test")):
    sys.path.insert(0, os.path.join(KIT, *folder))
from checks import check, failures  # noqa: E402
from painter import COMPOSITOR, ask, near, pixel, png_rows, wait_for  # noqa: E402
from shell import window  # noqa: E402
from launcher import BUNDLE, Desktop, ask_ok  # noqa: E402

# Where the workflow's build job puts the stand-ins, beside the native module; else a checkout's own build.
FAKES = next((folder for folder in (os.path.join(KIT, "target", "addon"), os.path.join(KIT, "system", "target", "release"))
              if os.access(os.path.join(folder, "kit-system-fake-helper"), os.X_OK)), os.path.join(KIT, "system", "target", "release"))
SCREEN_WIDTH, BAR_HEIGHT, COLUMN, SURFACE, CARD = 1200, 28, 392, 384, 360
ESC, TAB, DOWN, DELETE, KEY_A, KEY_B = 1, 15, 108, 111, 30, 48
FILES = "org.example.Files"
START = "0123456789abcdef0123456789abcdef"


def walk(node):
    yield node
    for child in node.get("children") or []:
        yield from walk(child)


class Notices:
    """The desktop with its services' stand-ins, and what makes each thing happen."""

    def __init__(self):
        self.stand = tempfile.mkdtemp(prefix="t1781-", dir="/tmp")
        for name in ("units", "space", "notices"):
            os.mkdir(os.path.join(self.stand, name))
        self.buses = []
        session, system = self.bus("session"), self.bus("system")
        self.fakes = {
            "units": self.fake("kit-system-fake-units", session, "fake-units: ready"),
            "power": self.fake("kit-system-fake-power", system, "fake-power: ready"),
        }
        self.power(Percentage=60, State=2, WarningLevel=1)
        self.space(free=50_000_000_000)
        env = {
            "DBUS_SESSION_BUS_ADDRESS": session, "DBUS_SYSTEM_BUS_ADDRESS": system,
            "KIT_SYSTEM_HELPER": os.path.join(FAKES, "kit-system-fake-helper"),
            "KIT_FAKE_UNITS": os.path.join(self.stand, "units"), "KIT_FAKE_SPACE": os.path.join(self.stand, "space"),
            "KIT_FAKE_SPACE_OWNER": str(os.getuid()), "KIT_FAKE_NOTICES": os.path.join(self.stand, "notices"),
        }
        self.files_command = None

        def prepare(desktop):
            command, self.started_files = desktop.marks(FILES)
            # In the image's folder, where the desktop has it already and which comes before the person's.
            desktop.install(FILES, "Files", command=command, image=True)

        self.put("notices", {"last_changes_lost": False})
        self.d = Desktop(BUNDLE, env, prepare=prepare)
        self.opened = []

    def bus(self, name):
        address = f"unix:path={os.path.join(self.stand, name)}"
        daemon = subprocess.run(["dbus-daemon", "--session", "--fork", "--print-pid=1", f"--address={address}"],
                                capture_output=True, text=True, check=True)
        self.buses.append(int(daemon.stdout.split()[0]))
        return address

    def fake(self, program, address, ready):
        p = subprocess.Popen([os.path.join(FAKES, program)], stdin=subprocess.PIPE, stdout=subprocess.PIPE, text=True,
                             env=dict(os.environ, DBUS_SESSION_BUS_ADDRESS=address, DBUS_SYSTEM_BUS_ADDRESS=address))
        assert p.stdout.readline().strip() == ready, program
        return p

    def tell(self, name, line, answer):
        p = self.fakes[name]
        p.stdin.write(json.dumps(line) + "\n")
        p.stdin.flush()
        while (said := p.stdout.readline().strip()) != answer:
            assert said, f"the stand-in {name} ended"

    def power(self, **display):
        """What the power service says of the machine as a whole (UPower's display device)."""
        self.tell("power", {"display": display}, "fake-power: set")

    def put(self, folder, what):
        path = os.path.join(self.stand, folder, f"{os.getuid()}.json")
        with open(path + ".new", "w") as f:
            json.dump(what, f)
        os.rename(path + ".new", path)

    def space(self, free):
        self.put("space", {"version": 1, "serial": 1, "taken": int(time.clock_gettime(time.CLOCK_BOOTTIME)), "view": "own",
                           "capacity": 100_000_000_000, "used": 1, "free": free, "shared": 0, "others": 0, "system": 0, "kept": 0})

    def quits(self, app, start):
        """The app runs, and ends by a fault."""
        unit = f"app-{app}@1.service"
        for active, sub, job, result, code, status in (("activating", "start", 7, "success", 0, 0),
                                                       ("active", "running", 0, "success", 0, 0),
                                                       ("failed", "failed", 0, "core-dump", 3, 11)):
            self.tell("units", {"unit": unit, "active": active, "sub": sub, "start": start, "job": job,
                                "result": result, "code": code, "status": status}, "fake-units: set")

    def nodes(self, pattern):
        """The tree's nodes whose whole id matches, in the tree's order."""
        return [n for n in walk(self.d.tree()) if re.fullmatch(pattern, str(n.get("id") or ""))]

    def banners(self, kind=r"\w+"):
        return self.nodes(rf"banner-{kind}-\d+")

    def listed(self, kind=r"\w+"):
        return self.nodes(rf"column-{kind}-\d+")

    def comes(self, kind, timeout=8):
        return next(iter(wait_for(lambda: self.banners(kind), timeout, 0.05) or []), None)

    def has_surface(self):
        return bool(self.nodes("banners"))

    def card_on_screen(self, node):
        """The card's rect on the screen: its surface is at the screen's end, under the bar."""
        x, y, w, h = node["bounds"]
        return round(SCREEN_WIDTH - SURFACE + x), round(BAR_HEIGHT + y), round(w), round(h)

    def click(self, x, y):
        ask_ok(self.d.ctl, {"cmd": "test_click", "x": x, "y": y})

    def press(self, node, surface):
        x, y, w, h = node["bounds"]
        self.click(round(SCREEN_WIDTH - surface + x + w / 2), round(BAR_HEIGHT + y + h / 2))

    def press_clock(self):
        x, y, w, h = self.d.node("menu-bar-clock")["bounds"]
        self.click(round(x + w / 2), round(y + h / 2))

    def open_column(self):
        self.press_clock()
        return bool(wait_for(lambda: self.d.node("control-center-notices"), 5, 0.05)) and not time.sleep(0.6)

    def close_column(self):
        self.d.key(ESC)
        return bool(wait_for(lambda: self.d.node("control-center") is None, 5, 0.05)) and not time.sleep(0.6)

    def focused_id(self):
        """The id of the column's element that has the focus. (The bar's clock keeps its own mark.)"""
        return next((n.get("id") for n in walk(self.d.tree())
                     if "focused" in (n.get("states") or []) and str(n.get("id") or "").startswith(("control-center", "column-"))), None)

    def keep(self, name):
        """A picture of the screen, where the job or the run collects files."""
        folder = os.environ.get("KIT_JOB_FILES") or os.path.join(KIT, "tests", "results", "notices")
        os.makedirs(folder, exist_ok=True)
        with open(os.path.join(folder, f"{name}.png"), "wb") as f:
            f.write(ask(self.d.ctl, {"cmd": "picture"})["png"])

    def windows(self):
        return [w for w in ask(self.d.ctl, {"cmd": "windows"})["windows"] if w["mapped"]]

    def title_bar_twice(self, x):
        """A double press at `x` on the window's title bar, which maximizes it or restores it; whether
        it did."""
        first = self.windows()[0]
        was = first["maximized"]
        for y in (first["y"] + 10, first["y"] - 10):
            for _ in range(2):
                self.click(x, y)
            if wait_for(lambda: self.windows()[0]["maximized"] != was, 1.5):
                return True
        return False

    def field(self):
        """The window's text field."""
        return next((node for node in walk(self.opened[0].inspect.tree()) if node.get("id") == "sh-field"), {})

    def stop(self):
        for w in self.opened:
            w.stop()
        self.d.stop("notices")
        for p in self.fakes.values():
            p.kill()
        for pid in self.buses:
            os.kill(pid, signal.SIGTERM)
        shutil.rmtree(self.stand, ignore_errors=True)


def checks(n):
    d = n.d
    ready = bool(wait_for(lambda: d.node("menu-bar-clock"), 30))
    # A maximized window under where the banners come, with the keyboard.
    n.opened.append(window(d.ours))
    wait_for(lambda: n.windows(), 10)
    is_maximized = n.title_bar_twice(n.windows()[0]["width"] // 2 + n.windows()[0]["x"])
    time.sleep(2)
    check("notices.no-surface-at-rest", ready and is_maximized and not n.has_surface() and not n.banners(),
          {"ready": ready, "windows": n.windows(), "surface": n.has_surface()})
    if not (ready and is_maximized):
        return
    had = d.focused()
    # Something typed in the window's field before there is a banner, and more while one stands.
    window_at = n.windows()[0]
    x, y, w, h = n.field()["bounds"]
    n.click(round(window_at["x"] + x + w / 2), round(window_at["y"] + y + h / 2))
    time.sleep(0.3)
    d.key(KEY_A)
    typed_before = wait_for(lambda: n.field().get("value") == "a", 3)

    n.quits(FILES, START)
    banner = n.comes("appQuit")
    time.sleep(0.6)
    rect = banner and n.card_on_screen(n.banners("appQuit")[0])
    check("notices.an-app-that-quit", bool(banner) and "Files quit unexpectedly" in json.dumps(banner),
          {"banner": banner})
    check("notices.the-banners-place", bool(rect) and rect[0] + rect[2] == SCREEN_WIDTH - 8 and rect[1] == BAR_HEIGHT + 8 and rect[2] == CARD,
          {"rect": rect})
    d.key(KEY_B)
    typed = wait_for(lambda: n.field().get("value") == "ab", 3)
    check("notices.the-keyboard-stays", bool(typed_before and typed) and d.focused() == had,
          {"field": n.field().get("value"), "focused": d.focused(), "was": had})
    n.keep("banner-app-quit")

    # A double press on the window's title bar, beside the card and inside the banners' surface:
    # it reaches the window, which is no longer maximized.
    if rect:
        x = rect[0] - 6
        reached = n.title_bar_twice(x)
        check("notices.a-press-beside-reaches-the-window-under", reached and bool(n.banners("appQuit")), {"at": x, "windows": n.windows()})
    gone = wait_for(lambda: not n.banners("appQuit"), 9, 0.2)
    surface_gone = wait_for(lambda: not n.has_surface(), 3, 0.1)
    check("notices.a-banner-leaves-after-its-time-and-its-surface-with-it", bool(gone and surface_gone), {"banner": not gone, "surface": not surface_gone})

    n.space(free=4_200_000_000)
    low = n.comes("spaceLow")
    check("notices.little-space", bool(low) and "4.2 GB is left" in json.dumps(low), {"banner": low})
    n.space(free=310_000_000)
    out = n.comes("spaceOut")
    check("notices.almost-no-space", bool(out) and "310 MB is left" in json.dumps(out) and bool(wait_for(lambda: not n.banners("spaceLow"), 3)), {"banner": out})
    n.power(Percentage=7, State=2, WarningLevel=4)
    battery = n.comes("battery")
    check("notices.a-battery-about-to-run-out", bool(battery) and "7% is left" in json.dumps(battery), {"banner": battery})
    time.sleep(8)
    check("notices.a-critical-banner-stays", bool(n.banners("spaceOut") and n.banners("battery")), {"banners": [b["id"] for b in n.banners()]})
    n.keep("banners-critical")
    n.power(State=1, WarningLevel=1)
    check("notices.power-takes-the-battery-notice-down", bool(wait_for(lambda: not n.banners("battery"), 5)), {"banners": [b["id"] for b in n.banners()]})
    n.space(free=50_000_000_000)
    check("notices.room-takes-the-space-notice-down", bool(wait_for(lambda: not n.banners() and not n.has_surface(), 5)), {"banners": [b["id"] for b in n.banners()]})

    said = json.dumps(d.node("menu-bar-clock"))
    check("notices.the-clock-says-there-is-something-new", "new notifications" in said, {"clock": said})
    is_open = n.open_column()
    time.sleep(0.5)
    rows = [r["id"] for r in n.listed()]
    check("notices.the-column-has-it-after-the-banner-left", is_open and len(n.listed("appQuit")) == 1 and len(rows) == 1, {"open": is_open, "rows": rows})
    n.keep("column")
    n.close_column()
    said = json.dumps(d.node("menu-bar-clock"))
    check("notices.seen-once-the-column-closed", "new notifications" not in said, {"clock": said})

    # Locked: it comes, is not shown, and is in the column after.
    ask_ok(d.ctl, {"cmd": "lock"})
    time.sleep(1)
    n.power(Percentage=6, State=2, WarningLevel=4)
    time.sleep(2)
    while_locked = [b["id"] for b in n.banners()]
    ask_ok(d.ctl, {"cmd": "unlock"})
    time.sleep(2)
    after = [b["id"] for b in n.banners()]
    said = json.dumps(d.node("menu-bar-clock"))
    check("notices.nothing-shows-while-locked", not while_locked and "new notifications" in said, {"locked": while_locked, "clock": said})
    check("notices.a-critical-banner-comes-after-the-unlock", len(after) == 1 and after[0].startswith("banner-battery-"), {"after": after})
    n.open_column()
    check("notices.what-came-while-locked-is-in-the-column", len(n.listed("battery")) == 1, {"rows": [r["id"] for r in n.listed()]})

    # The keyboard: Tab to the list, arrows among the notices, Delete clears one.
    walked = []
    for _ in range(8):
        d.key(TAB)
        time.sleep(0.2)
        walked.append(n.focused_id())
        if str(walked[-1]).startswith("column-"):
            break
    d.key(DOWN)
    time.sleep(0.2)
    moved = n.focused_id()
    check("notices.the-keyboard-reaches-them", str(walked[-1] if walked else "").startswith("column-") and str(moved).startswith("column-") and moved != walked[-1],
          {"walked": walked, "then": moved})
    was = len(n.listed())
    d.key(DELETE)
    time.sleep(1)
    check("notices.delete-clears-one", len(n.listed()) == was - 1, {"was": was, "rows": [r["id"] for r in n.listed()]})
    check("notices.escape-still-closes-the-column", n.close_column(), {"focused": n.focused_id()})

    # Do Not Disturb, and the program ended.
    n.power(State=1, WarningLevel=1)
    n.open_column()
    tile = d.node("control-center-do-not-disturb")
    if tile:
        n.press(tile, COLUMN)
    time.sleep(1)
    n.close_column()
    n.space(free=4_200_000_000)
    time.sleep(2)
    held = not n.banners() and not n.has_surface()
    n.space(free=310_000_000)
    critical = n.comes("spaceOut")
    check("notices.do-not-disturb-holds-back-all-but-the-critical", bool(tile) and held and bool(critical), {"held": held, "critical": critical and critical["id"]})

    n.open_column()
    before = sorted(r["id"] for r in n.listed())
    n.close_column()
    pid = d.pid()
    os.kill(pid, signal.SIGKILL)
    restarted = wait_for(lambda: d.pid() != pid and d.node("menu-bar-clock"), 30, 0.2)
    time.sleep(2)
    # Do Not Disturb holds a banner back here, so a notice told again shows as one not seen.
    said = json.dumps(d.node("menu-bar-clock"))
    check("notices.a-program-started-again-tells-nothing-twice", bool(restarted) and not n.banners() and "new notifications" not in said,
          {"restarted": bool(restarted), "banners": [b["id"] for b in n.banners()], "clock": said})
    n.open_column()
    after = sorted(r["id"] for r in n.listed())
    check("notices.the-rows-hold", after == before and len(after) > 0, {"before": before, "after": after})
    state = json.dumps(d.node("control-center-do-not-disturb"))
    check("notices.do-not-disturb-holds", "Do Not Disturb, On" in state, {"tile": state})

    # Open Again starts the app, and its notice goes.
    n.close_column()
    n.quits(FILES, START[::-1])
    time.sleep(1)
    n.open_column()
    # The test's manager starts nothing, so it leaves the bus: the app is then started by the desktop's
    # own process, as where a system has no user manager.
    n.tell("units", {"leaves": True}, "fake-units: set")
    card = next(iter(n.listed("appQuit")), None)
    if card:
        x, y, w, h = card["bounds"]
        ask_ok(d.ctl, {"cmd": "test_motion", "x": round(SCREEN_WIDTH - COLUMN + x + w / 2), "y": round(BAR_HEIGHT + y + h / 2)})
    action = next(iter(wait_for(lambda: n.nodes(r"column-appQuit-\d+-action-open"), 3, 0.05) or []), None)
    if action:
        n.press(action, COLUMN)
    started = wait_for(lambda: os.path.exists(n.started_files), 8)
    closed = wait_for(lambda: d.node("control-center") is None, 5)
    time.sleep(1)
    gone = closed and n.open_column() and not n.listed("appQuit")
    n.close_column()
    check("notices.open-again-starts-the-app", bool(action and "Open Again" in json.dumps(action) and started and gone),
          {"action": action, "started": bool(started), "closed": bool(closed), "gone": bool(gone),
           "said": [line for line in d.text().splitlines() if "[notices]" in line or "was not started" in line][-4:]})

    # What is said at a session's start.
    n.put("notices", {"last_changes_lost": True})
    pid = d.pid()
    os.kill(pid, signal.SIGKILL)
    wait_for(lambda: d.pid() != pid and d.node("menu-bar-clock"), 30, 0.2)
    lost = n.comes("changesLost")
    check("notices.changes-may-be-lost", bool(lost) and "Recent changes may be missing" in json.dumps(lost), {"banner": lost})

    log = d.text()
    check("notices.no-words-of-a-notice-in-the-log", not any(word in log for word in ("quit unexpectedly", "is left", "may be missing")), {"log": len(log)})


def main():
    needed = [os.path.join(FAKES, f"kit-system-fake-{name}") for name in ("helper", "units", "power")]
    if not os.path.exists(BUNDLE):
        check("notices.app", False, f"no bundle at {os.path.relpath(BUNDLE, KIT)} (behaviour.sh builds it)")
    elif not os.access(COMPOSITOR, os.X_OK):
        if os.path.exists(os.path.join(KIT, "target", "compositor", "required")):
            check("notices.compositor", False, f"no compositor at {os.path.relpath(COMPOSITOR, KIT)}, and this run must have one (arm64 in the workflow)")
        else:
            print(f"UNJUDGED notices: SKIPPED, no compositor at {os.path.relpath(COMPOSITOR, KIT)} (KIT_COMPOSITOR)", flush=True)
    elif not all(os.access(f, os.X_OK) for f in needed):
        check("notices.stand-ins", False, "not all built, in target/addon or system/target/release (the build job or behaviour.sh makes them)")
    else:
        n = Notices()
        try:
            checks(n)
        finally:
            if failures:
                print(n.d.text()[-3000:], flush=True)
                n.keep("at-the-end")
            n.stop()
    print(f"{len(failures)} failures", flush=True)
    return len(failures)


if __name__ == "__main__":
    sys.exit(main())
