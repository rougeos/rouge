"""The setup with the keyboard alone (T2999): the program of app.tsx, real keys, under the test
session's compositor (sway) and under ours (desktop/compositor, headless, with its test input).

Every step prints who has the keyboard: ids, roles and the names of controls, never a value that
was typed and nothing of the recovery key. The checks are the PASS and FAIL lines; the exit status
is the number of failures.

    node kit/packages/cli/node/cli.mjs build --entry test/focus/app.tsx --css src/app.css \\
        --out dist/focus/app.mjs                                 # in apps/onboarding
    python3 apps/onboarding/test/focus/walk.py                        # in a headless session
"""
import json, os, socket, subprocess, sys, tempfile, time

HERE = os.path.dirname(os.path.abspath(__file__))
APP = os.path.abspath(os.path.join(HERE, "..", ".."))
REPO = os.path.abspath(os.path.join(APP, "..", ".."))
KIT = os.path.join(REPO, "kit")
sys.path.insert(0, os.path.join(KIT, "tests", "lib"))
sys.path.insert(0, os.path.join(KIT, "packages", "components", "test"))
from kitapp import App, Inspect, NODE, CLI, inspect_path  # noqa: E402
from checks import check, failures  # noqa: E402
import focus_at_start as host_of  # noqa: E402

BUNDLE = os.path.join(APP, "dist", "focus", "app.mjs")
ZONES = ["Africa/Cairo", "America/New_York", "Etc/UTC", "Europe/London", "Europe/Zurich"]
# evdev codes.
CODES = {"Escape": 1, "Tab": 15, "Return": 28, "space": 57, "shift": 42, "Down": 108, "Up": 103, "Left": 105, "Right": 106}
LETTERS = {c: code for row, first in (("qwertyuiop", 16), ("asdfghjkl", 30), ("zxcvbnm", 44))
           for code, c in enumerate(row, first)}


def wait(pred, timeout):
    return host_of.wait(pred, timeout)


class Ours(host_of.Ours):
    """Our compositor. It gives layer surfaces only to what it starts itself, as it starts the setup on an
    image (`--shell`)."""

    def __init__(self):
        self.work = tempfile.mkdtemp(prefix="setup-walk-", dir="/tmp")
        self.rt = os.path.join(self.work, "rt")
        os.mkdir(self.rt, 0o700)
        self.socket = "setup-walk"
        self.ctl = os.path.join(self.rt, self.socket + ".control")
        self.comp = None

    def start(self, env):
        env = dict(os.environ, **env, XDG_RUNTIME_DIR=self.rt, ROUGE_COMPOSITOR_TEST_INPUT="1")
        for k in ("WAYLAND_DISPLAY", "NOTIFY_SOCKET", "SWAYSOCK"):
            env.pop(k, None)
        self.log_path = os.path.join(self.rt, "compositor.log")
        self.app_log = os.path.join(self.work, "app.log")
        self.log = open(self.log_path, "w")
        self.comp = subprocess.Popen([host_of.COMPOSITOR, "--headless", "--size", "1280x800", "--scale", "1", "--renderer", "pixman",
                                      "--socket", self.socket, "--control", "--no-shell-folders",
                                      "--shell", f"env -C {APP} {NODE} {CLI} start --bundle {BUNDLE} >>{self.app_log} 2>&1"],
                                     cwd=KIT, env=env, stdout=self.log, stderr=subprocess.STDOUT)
        if not wait(lambda: os.path.exists(self.ctl), 20):
            raise RuntimeError("our compositor did not start")

    def stop(self):
        if self.comp:
            super().stop()
            self.comp = None


class Keys:
    def __init__(self, host):
        self.host = host

    def ours(self, **req):
        return host_of.ask(self.host.ctl, req)

    def state(self, name, state):
        """`press` or `release` of one key, alone."""
        if self.host.name == "ours":
            self.ours(cmd="test_key", code=CODES[name], state=state)
        else:
            # wtype lets go of what it holds when it ends: the key stays down for its sleep.
            if state == "press":
                self.held = subprocess.Popen(["wtype", "-P", name, "-s", "1200", "-p", name])
            else:
                self.held.wait(5)

    def key(self, name, shift=False):
        if self.host.name == "ours":
            if shift:
                self.ours(cmd="test_key", code=CODES["shift"], state="press")
            self.ours(cmd="test_key", code=CODES[name])
            if shift:
                self.ours(cmd="test_key", code=CODES["shift"], state="release")
        else:
            mods = (["-M", "shift"], ["-m", "shift"]) if shift else ([], [])
            subprocess.run(["wtype", *mods[0], "-k", name, *mods[1]], check=True, timeout=5)
        time.sleep(0.12)

    def text(self, text):
        if self.host.name == "ours":
            for c in text:
                self.ours(cmd="test_key", code=LETTERS[c])
                time.sleep(0.03)
        else:
            subprocess.run(["wtype", "-d", "30", text], check=True, timeout=10)
        time.sleep(0.2)

    def click(self, x, y):
        if self.host.name == "ours":
            self.ours(cmd="test_click", x=int(x), y=int(y))
        else:
            for command in (f"set {int(x)} {int(y)}", "press button1", "release button1"):
                subprocess.run(["swaymsg", "seat", "-", "cursor", *command.split()], check=True, capture_output=True, timeout=5)
        time.sleep(0.12)


class Setup:
    def __init__(self, host, mode="computer", zones=None):
        self.host, self.keys = host, Keys(host)
        self.work = tempfile.mkdtemp(prefix="setup-walk-")
        plan = self.plan = os.path.join(self.work, "plan.json")
        self.turn = 0
        self.tell(zones or {"kind": "listed", "zones": ZONES})
        env = {"KIT_SYSTEM_HELPER": os.path.join(KIT, "packages", "system", "src", "fakeSetupHelper.mjs"),
               "KIT_FAKE_COMPUTER_PLAN": plan, "KIT_APP_ID": "com.rougeos.Onboarding", "SETUP_WALK": mode,
               "SETUP_DISPLAY": "HEADLESS-1", "SETUP_WALLPAPERS": os.path.join(APP, "wallpapers"), "LANG": "en_US.UTF-8",
               }
        if host.name == "ours":
            insp = inspect_path(os.path.join(host.work, "inspect.sock"))
            host.start(dict(env, KIT_INSPECT=insp, KIT_SHELL="1", DO_NOT_TRACK="1", RUNE_CPU_FIRST="only"))
            self.a, self.inspect = None, Inspect(insp)
            if not wait(lambda: self.has_page(), 60):
                said = open(host.app_log, errors="replace").read() if os.path.exists(host.app_log) else "no output"
                raise RuntimeError("the setup drew no panel: " + said[-2500:])
        else:
            self.a = App(bundle=BUNDLE, size=None, painter="cpu", n=0, cwd=APP, env=dict(env, **host.env()))
            self.a.wait_first_frame(60)
            self.a.wait_sockets()
            self.inspect = self.a.inspect

    def tell(self, zones):
        """What the computer's stand-in says of time zones from now on."""
        with open(self.plan + ".new", "w") as f:
            json.dump({"turn": self.turn, "told": ["timeZones"], "timeZones": zones,
                       "name": {"inForce": "", "defaultName": "sample-pc", "kept": {"kind": "unanswered"}}}, f)
        os.replace(self.plan + ".new", self.plan)
        self.turn += 1

    def stop(self):
        if self.a:
            self.a.stop()

    def has_page(self):
        try:
            return any(str(n.get("id")).startswith("setup-page-") for n in self.nodes())
        except Exception:
            return False

    def alerts(self):
        return [n.get("label") for n in self.nodes() if n.get("role") == "alert"]

    def nodes(self):
        out, stack = [], [self.inspect.tree()]
        while stack:
            n = stack.pop()
            out.append(n)
            stack += n.get("children") or []
        return out

    def node(self, id):
        return next((n for n in self.nodes() if n.get("id") == id), None)

    def focused(self):
        """What has the keyboard: the innermost nodes with the state."""
        found = [n for n in self.nodes() if "focused" in (n.get("states") or [])]
        return [(n.get("id"), n.get("role"), n.get("label") if n.get("role") not in ("text", "paragraph") else None,
                 "disabled" if "disabled" in (n.get("states") or []) else "enabled") for n in found]

    def at(self):
        return [f[0] for f in self.focused()]

    def say(self, step):
        pages = [str(n.get("id"))[11:] for n in self.nodes() if str(n.get("id")).startswith("setup-page-") and "/" not in str(n.get("id"))]
        print(f"STEP {self.host.name} {step}: panel {pages}, keyboard at {self.focused()}", flush=True)

    def starts(self, name, step, want):
        """Where the keyboard is as a panel comes. `want`: an id, or None for nothing."""
        there = wait(lambda: (want in self.at()) if want else not self.at(), 3)
        check(f"setup-focus.{self.host.name}.starts.{step}", bool(there), {"panel": name, "want": want, "keyboard": self.focused()})

    def picture(self, name):
        """A panel as it comes, among the job's files. Only for panels that hold nothing secret."""
        folder = os.environ.get("KIT_JOB_FILES")
        if not folder:
            return
        self.inspect.idle(5, surface="setup")
        time.sleep(0.5)
        path = os.path.join(folder, f"{self.host.name}-{name}.png")
        if self.host.name == "sway":
            subprocess.run(["grim", path], check=True, timeout=10)
            return
        with socket.socket(socket.AF_UNIX, socket.SOCK_STREAM) as s:
            s.settimeout(10)
            s.connect(self.host.ctl)
            s.sendall(b'{"cmd":"picture"}\n')
            got = b""
            while b"\n" not in got:
                got += s.recv(65536)
            header, data = got.split(b"\n", 1)
            while len(data) < json.loads(header)["bytes"]:
                data += s.recv(65536)
        with open(path, "wb") as f:
            f.write(data)

    def page(self, name, then=0.9):
        """Waits for a panel, and past the half second in which nothing on it confirms."""
        came = wait(lambda: self.node(f"setup-page-{name}") is not None, 8)
        time.sleep(then)
        if not came:
            raise RuntimeError(f"no panel {name}: {[n.get('id') for n in self.nodes() if str(n.get('id')).startswith('setup-page-')]},"
                               f" alerts {self.alerts()}, keyboard at {self.focused()}")
        self.say(f"panel {name} came")

    def tab_order(self, step, limit=24):
        """What Tab reaches from here, once around."""
        seen = []
        for _ in range(limit):
            self.keys.key("Tab")
            at = self.at()
            if at and at[-1] in seen:
                break
            seen.append(at[-1] if at else None)
        print(f"ORDER {self.host.name} {step}: {seen}", flush=True)

    def tab_to(self, id, shift=False, limit=24):
        for _ in range(limit):
            if id in self.at():
                return
            self.keys.key("Tab", shift)
        raise RuntimeError(f"Tab does not reach {id}; keyboard at {self.focused()}")

    def value(self, id):
        return (self.node(id) or {}).get("value")

    def click(self, id):
        x, y, w, h = self.node(id)["bounds"]
        self.keys.click(x + w / 2, y + h / 2)

    # The way to Privacy, by Tab and Space or Return.
    def to_privacy(self):
        self.page("welcome")
        self.starts("welcome", "welcome", "setup-start")
        self.picture("welcome")
        self.tab_order("welcome")
        self.tab_to("setup-start")
        self.keys.key("space")
        self.page("language")
        self.starts("language", "language", "setup-language")
        self.picture("language")
        self.tab_order("language")
        wait(lambda: "disabled" not in ((self.node("setup-next") or {}).get("states") or []), 5)
        self.tab_to("setup-next")
        self.keys.key("space")
        self.page("network")
        self.starts("network", "network", "setup-network")
        self.picture("network")
        self.tab_order("network")
        self.tab_to("setup-next")
        self.keys.key("Return")
        self.page("zone")
        self.starts("zone", "zone", "setup-city")
        self.picture("zone")
        self.tab_order("zone")
        self.tab_to("setup-city")
        self.keys.text("utc")
        time.sleep(0.5)
        self.keys.key("Return")
        time.sleep(0.5)
        self.say("zone chosen")
        wait(lambda: "disabled" not in ((self.node("setup-next") or {}).get("states") or []), 5)
        self.tab_to("setup-next")
        self.keys.key("space")
        self.page("privacy")
        self.starts("privacy", "privacy", "setup-location")
        self.picture("privacy")
        # The Space that confirmed the panel before switched nothing here.
        switch = self.node("setup-location") or {}
        check(f"setup-focus.{self.host.name}.privacy.untouched", "checked" in (switch.get("states") or []),
              {"states": switch.get("states")})

    def arrives(self, name, typing):
        """On the account panel, Full name has the keyboard and takes what is typed. `typing`: letters that
        no earlier arrival typed. The name that is there from before is selected or kept, as for any field
        that gets the keyboard."""
        self.page("account", then=0.1)
        there = wait(lambda: "setup-full-name" in self.at(), 5)
        self.say(f"account after {name}")
        self.keys.text(typing)
        typed = wait(lambda: typing in (self.value("setup-full-name") or ""), 3)
        check(f"setup-focus.{self.host.name}.account.{name}", bool(there and typed),
              {"keyboard": self.focused(), "the field holds": self.value("setup-full-name")})
        time.sleep(0.7)

    def back_to_privacy(self):
        self.tab_to("setup-back", shift=True)
        self.keys.key("space")
        self.page("privacy")


def computer(host):
    s = Setup(host)
    try:
        s.to_privacy()
        s.tab_order("privacy")
        # The case OS saw: Space on Continue, reached with Tab. Looked at while the key is down too.
        s.tab_to("setup-next")
        s.keys.state("space", "press")
        time.sleep(0.5)
        s.say("Space down on Continue")
        s.keys.state("space", "release")
        s.arrives("space", "ab")
        s.back_to_privacy()
        s.tab_to("setup-next")
        s.keys.key("Return")
        s.arrives("return", "cd")
        s.back_to_privacy()
        s.say("before a press by pointer, nothing was asked to move")
        s.click("setup-next")
        s.arrives("pointer", "ef")
        s.back_to_privacy()
        s.tab_to("setup-location")
        s.click("setup-next")
        s.arrives("pointer-from-a-switch", "gh")
        s.back_to_privacy()
        s.tab_to("setup-location")
        s.keys.key("space")
        s.tab_to("setup-place")
        s.click("setup-next")
        s.arrives("pointer-from-a-field", "ij")
        s.back_to_privacy()
        s.tab_to("setup-access")
        s.click("setup-next")
        s.arrives("pointer-from-the-bar", "kl")
        # Every later step of the account panel, and a redraw leaves the keyboard where it is.
        s.tab_order("account")
        s.tab_to("setup-password")
        s.keys.text("qwertyuiop")
        check(f"setup-focus.{host.name}.account.typing-keeps-the-field", "setup-password" in s.at(), s.focused())
        s.tab_to("setup-repeat")
        s.keys.text("qwertyuiop")
        s.tab_to("setup-next")
        s.keys.key("space")
        s.page("recovery")
        s.starts("recovery", "recovery", "setup-kept")
        s.tab_order("recovery")
        s.tab_to("setup-back")
        s.keys.key("space")
        time.sleep(1)
        s.say("recovery, Back: the question")
        s.keys.key("Escape")
        time.sleep(1)
        s.say("recovery, the question dismissed")
        s.tab_to("setup-kept")
        s.keys.key("space")
        s.tab_to("setup-next")
        s.keys.key("space")
        wait(lambda: s.node("setup-page-confirming") or s.node("setup-page-signing-in"), 8)
        time.sleep(1.5)
        s.say("confirming or signing in")
    finally:
        s.stop()


def late_zones(host):
    """The zones come after their panel. Welcome is left by Return alone, so that no key has moved the
    keyboard when the panel after it comes: its picture says whether a ring is drawn then."""
    for moved in (False, True):
        # A run of our compositor is not used twice.
        one = type(host)() if moved else host
        s = Setup(one, zones={"kind": "unknown"})
        try:
            s.page("welcome")
            s.keys.key("Return")
            s.page("language")
            s.starts("language", "language-after-return", "setup-language")
            if not moved:
                s.picture("language-after-return")
            s.tab_to("setup-next")
            s.keys.key("Return")
            s.page("network")
            s.tab_to("setup-next")
            s.keys.key("Return")
            s.page("zone")
            name = "zones-late-moved" if moved else "zones-late"
            s.starts("zone", name + "-before", "setup-back")
            if moved:
                s.keys.key("Tab")
                time.sleep(0.5)
            before = s.at()
            # Seen once: Continue had the keyboard here, with no zones to go on with (T3089).
            button = s.node("setup-next") or {}
            s.tell({"kind": "listed", "zones": ZONES})
            if not wait(lambda: s.node("setup-city"), 8):
                raise RuntimeError("no search field")
            time.sleep(0.9)
            s.say(f"{name}: the zones came")
            want = before if moved else ["setup-city"]
            check(f"setup-focus.{host.name}.{name}", bool(want) and s.at() == want,
                  {"before": before, "continue": [button.get("label"), button.get("states")], "keyboard": s.focused()})
            if not moved:
                s.picture("zone-late")
        finally:
            s.stop()
            if one is not host:
                one.stop()


def wifi_password(host):
    s = Setup(host)
    try:
        s.page("welcome")
        s.tab_to("setup-start")
        s.keys.key("Return")
        s.page("language")
        s.tab_to("setup-next")
        s.keys.key("Return")
        s.page("network")
        s.tab_to("setup-network")
        s.keys.key("Up")
        s.keys.key("Return")
        time.sleep(1)
        s.say("network, a protected one chosen")
        s.keys.key("Escape")
        time.sleep(1)
        s.say("network, the password question dismissed")
        s.tab_to("setup-back", shift=True)
        s.keys.key("space")
        s.page("language")
        s.starts("language", "back-to-language", "setup-language")
        s.tab_to("setup-back", shift=True)
        s.keys.key("space")
        s.page("welcome")
        s.starts("welcome", "back-to-welcome", "setup-start")
    finally:
        s.stop()


def picked(s):
    """The names of the rows that are shown as chosen."""
    return [n.get("label") or n.get("name") for n in s.nodes() if "selected" in (n.get("states") or [])]


def to_zone(s):
    s.page("welcome")
    s.tab_to("setup-start")
    s.keys.key("Return")
    s.page("language")
    s.tab_to("setup-next")
    s.keys.key("Return")
    s.page("network")
    s.tab_to("setup-next")
    s.keys.key("Return")
    s.page("zone")


def choose_utc(s):
    """A zone that is chosen before the search, as the one that is in force is."""
    s.tab_to("setup-city")
    s.keys.text("utc")
    time.sleep(0.6)
    s.keys.key("Return")
    time.sleep(0.4)
    s.keys.key("Escape")
    time.sleep(0.4)
    s.say("UTC chosen, the search cleared")


def on(s, page):
    time.sleep(1.2)
    return s.node(f"setup-page-{page}") is not None


def zone_search(host):
    """Return in the time zone's search with nothing of its results chosen goes on with no other zone
    than the one searched for (T3089): from the field, and from the list."""
    name = f"setup-focus.{host.name}.zone-search"
    s = Setup(host)
    try:
        to_zone(s)
        choose_utc(s)
        s.keys.text("new")
        time.sleep(1)
        s.say("two results, none chosen")
        s.keys.key("Return")
        stayed = on(s, "zone")
        check(f"{name}.field", stayed and not picked(s), {"on the zone panel": stayed, "chosen": picked(s)})
        if not stayed:
            return
        s.tab_to("setup-zone")
        s.keys.key("Return")
        stayed = on(s, "zone")
        check(f"{name}.list-first", stayed and len(picked(s)) == 1, {"on the zone panel": stayed, "chosen": picked(s)})
        if not stayed:
            return
        s.keys.key("Return")
        came = on(s, "privacy")
        check(f"{name}.list-second", came, {"keyboard": s.focused()})
        if not came:
            return
        # The same page again, for a search with no city and then with one (T3187).
        s.tab_to("setup-back", shift=True)
        s.keys.key("space")
        s.page("zone")
        s.tab_to("setup-city")
        s.keys.text("qq")
        time.sleep(1)
        s.keys.key("Return")
        stayed = on(s, "zone")
        check(f"{name}.none", stayed, {"on the zone panel": stayed, "keyboard": s.focused()})
        if not stayed:
            return
        s.keys.key("Escape")
        s.keys.text("zurich")
        time.sleep(1)
        s.say("one result")
        # Held long enough to repeat: one press chooses and does not also go on.
        s.keys.state("Return", "press")
        time.sleep(1.5)
        s.keys.state("Return", "release")
        stayed = on(s, "zone")
        check(f"{name}.one-first", stayed and "Zürich" in str(picked(s)), {"on the zone panel": stayed, "chosen": picked(s)})
        if not stayed:
            return
        s.keys.key("Return")
        check(f"{name}.one-second", on(s, "privacy"), {"keyboard": s.focused()})
    finally:
        s.stop()


def place_search(host):
    """The same in Privacy, where Continue is off while a name is typed and no place is chosen."""
    name = f"setup-focus.{host.name}.place-search"
    s = Setup(host)
    try:
        to_zone(s)
        choose_utc(s)
        wait(lambda: "disabled" not in ((s.node("setup-next") or {}).get("states") or []), 5)
        s.tab_to("setup-next")
        s.keys.key("space")
        s.page("privacy")
        s.tab_to("setup-location")
        s.keys.key("space")
        s.tab_to("setup-place")
        s.keys.text("new")
        time.sleep(1)
        s.keys.key("Return")
        stayed = on(s, "privacy")
        check(f"{name}.field", stayed and s.node("setup-place-matches") is not None, {"on Privacy": stayed})
        if not stayed:
            return
        s.tab_to("setup-place-matches")
        s.keys.key("Return")
        stayed = on(s, "privacy")
        check(f"{name}.list", stayed and str(s.value("setup-place")).startswith("New York"),
              {"on Privacy": stayed, "the field holds": s.value("setup-place")})
    finally:
        s.stop()


def personal(host):
    s = Setup(host, "personal")
    try:
        s.page("personal", then=1.5)
        s.starts("personal", "personal", None)
        s.tab_order("personal")
    finally:
        s.stop()


def main():
    hosts = [host_of.Sway]
    if os.access(host_of.COMPOSITOR, os.X_OK):
        hosts.append(Ours)
    else:
        print("UNJUDGED setup-focus.ours: no compositor binary", flush=True)
    for make in hosts:
        for walk in (computer, late_zones, wifi_password, zone_search, place_search, *((personal,) if make is host_of.Sway else ())):
            host = make()
            try:
                walk(host)
            except Exception as e:
                check(f"setup-focus.{host.name}.{walk.__name__}", False, {"error": str(e)[:1200]})
            finally:
                host.stop()
    return len(failures)


if __name__ == "__main__":
    sys.exit(main())
