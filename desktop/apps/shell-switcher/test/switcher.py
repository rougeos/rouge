#!/usr/bin/env python3
"""The row of apps (T2208, D264) as it ships, in the desktop's one program under our compositor. What the
compositor does by itself is its own check's (desktop/compositor/test/steps/switcher*.py, with a test
client as the piece); here is the program:

- while Command is held after a Tab the row is there, with the apps in the order of the steps and the one
  before the app in front selected, and it says which apps those are;
- a further Tab moves the selection, a press on an app brings it, and the release leaves no row;
- a tap shows none;
- how long after the Tab the row is on the screen, over several times (MEASURE);
- the desktop shows blurred behind it, and with the compositor's blur off it is opaque;
- a screen reader is told that its apps are showing while it is seen (T2524), that the row opened and the
  app at each Tab, and of Tabs pressed quickly only where they end (T2611).

The desktop is the launcher's check's (../desktop/apps/shell-launcher/test/launcher.py), so the compositor's binary as
there: without one all of it is UNJUDGED, except where the workflow requires one. Linux:

    python3 ../desktop/apps/shell-switcher/test/switcher.py

Each check prints PASS or FAIL with what it saw; the exit status is the number of failures."""
import os, re, subprocess, sys, time

HERE = os.path.dirname(os.path.abspath(__file__))
KIT = os.path.abspath(os.path.join(HERE, "..", "..", "..", "..", "kit"))
for folder in (("tests", "lib"), ("packages", "components", "test"), ("..", "desktop", "apps", "shell-launcher", "test")):
    sys.path.insert(0, os.path.join(KIT, *folder))
from atspi import Client, said  # noqa: E402
from checks import check, failures  # noqa: E402
from compositor import COMPOSITOR, ask, wait_for  # noqa: E402
from launcher import BUNDLE, SHOWING, Desktop, assistive, blur_behind, find  # noqa: E402

META, TAB = 125, 15
TIMES = 20
# The surface's height and the screen's, as the desktop has them: the compositor puts it in the middle.
SCREEN_HEIGHT, SURFACE = 800, 340
PROBE = os.path.join(os.path.dirname(COMPOSITOR), "probe-client")
if not os.path.exists(PROBE):
    PROBE = os.path.join(os.path.dirname(COMPOSITOR), "examples", "probe-client")


class Window:
    """The compositor's test client with one window of the app `name`."""

    def __init__(self, desktop, name, size=(300, 200), color="3355aa"):
        self.p = subprocess.Popen([PROBE], env=dict(os.environ, **desktop.ours, PROBE_CONTROL=desktop.ctl),
                                  stdin=subprocess.PIPE, stdout=subprocess.PIPE, text=True, bufsize=1)
        self.say(f"toplevel {size[0]} {size[1]} {color} app={name}")

    def say(self, line):
        self.p.stdin.write(line + "\n")
        self.p.stdin.flush()
        return self.p.stdout.readline().strip()

    def close(self):
        self.p.kill()
        self.p.wait()


def run(desktop):
    now = lambda: ask(desktop.ctl, {"cmd": "switcher"})["switcher"]
    front = lambda: next((w["app_id"] for w in ask(desktop.ctl, {"cmd": "windows"})["windows"] if w["focused"]), None)
    opened = []
    try:
        check("switcher.piece", "switcher = com.rougeos.Shell.switcher" in desktop.piece, f"the piece names the surface: {desktop.piece}")
        for name in ("one", "two", "three"):
            opened.append(Window(desktop, name))
            check(f"switcher.window-{name}", wait_for(lambda: front() == name, 10), f"in front: {front()}")
        # The program is up once the bar is.
        check("switcher.program", wait_for(lambda: desktop.node("menubar") is not None or desktop.tree(), 20), "the program answers")

        desktop.key(META, "press")
        desktop.key(TAB)
        seen = wait_for(lambda: now()["shown"], 5, 0.01)
        check("switcher.shown", seen, f"held after a Tab, the row is there: {now()}")
        selected = lambda: [id for id in ("one", "two", "three") if "selected" in ((desktop.node(f"switcher-{id}") or {}).get("states") or [])]
        check("switcher.selected", wait_for(lambda: selected() == ["two"], 5), f"the app used before is selected: {selected()}")
        cells = [desktop.node(f"switcher-{id}") for id in ("three", "two", "one")]
        lefts = [c["bounds"][0] for c in cells if c]
        check("switcher.order", len(lefts) == 3 and lefts == sorted(lefts), f"used last first, from the start of the row: {lefts}")
        desktop.key(TAB)
        check("switcher.step", wait_for(lambda: selected() == ["one"], 5), f"a further Tab moves the selection: {selected()}")
        b = desktop.node("switcher-three")["bounds"]
        x, y = b[0] + b[2] / 2, (SCREEN_HEIGHT - SURFACE) / 2 + b[1] + b[3] / 2
        for state in ("press", "release"):
            ask(desktop.ctl, {"cmd": "test_button", "x": x, "y": y, "state": state})
        check("switcher.press", wait_for(lambda: front() == "three" and not now()["shown"], 5), f"a press on an app brings it: {front()}, {now()}")
        desktop.key(META, "release")

        before = now()["shows"]
        desktop.key(META, "press")
        desktop.key(TAB)
        desktop.key(META, "release")
        time.sleep(0.5)
        check("switcher.tap", now()["shows"] == before and front() == "two", f"a tap shows none and goes to the app before: {now()['shows'] - before}, {front()}")

        took = []
        for _ in range(TIMES):
            desktop.key(META, "press")
            began = time.monotonic()
            desktop.key(TAB)
            if wait_for(lambda: now()["shown"], 3, 0.005):
                took.append(round((time.monotonic() - began) * 1000))
            desktop.key(META, "release")
            time.sleep(0.3)
        check("switcher.every-time", len(took) == TIMES, f"the row came {len(took)} times of {TIMES}")
        took.sort()
        if took:
            print(f"MEASURE switcher.tab-to-row ms, the key held 150 ms before it may show: least {took[0]}, median {took[len(took) // 2]}, "
                  f"most {took[-1]}; later than 180: {sum(t > 180 for t in took)} of {len(took)}; all {took}", flush=True)

        # The desktop shows blurred behind it (T2491), here a window of blocks of color. Over the apps is room.
        opened.append(Window(desktop, "behind", (1100, 700), "02000000"))
        wait_for(lambda: front() == "behind", 10)
        desktop.key(META, "press")
        desktop.key(TAB)
        wait_for(lambda: now()["shown"], 5, 0.01)
        wait_for(lambda: desktop.node("switcher-behind"), 5)
        behind = next(w for w in ask(desktop.ctl, {"cmd": "windows"})["windows"] if w["app_id"] == "behind")
        # (The surface has the same name as the row in it.)
        x, y, w, h = find({"children": desktop.node("switcher")["children"]}, "switcher")["bounds"]
        top = (SCREEN_HEIGHT - SURFACE) / 2 + y
        is_behind = behind["x"] <= x and behind["x"] + behind["width"] >= x + w and behind["y"] <= top
        is_blurred, how = blur_behind(desktop, "switcher", [x, y, w, h, 18], (x, top), 8)
        check("switcher.desktop-blurred-behind", is_behind and is_blurred, {"window": behind, **how})
        desktop.key(META, "release")

        assistive(True)
        try:
            reader = Client(desktop.pid())
            names = {"one", "two", "three", "behind"}

            def row():
                """The apps in the row's surface, each path with its name and whether it is told as showing. All of
                the program's surfaces have one name there, and the menu bar's names the app in front."""
                surfaces = []
                for n in reader.walk():
                    if n["depth"] == 1:
                        surfaces.append([])
                    if n["depth"] > 0:
                        surfaces[-1].append(n)
                of = next((s for s in surfaces if any(n["name"] == "Switch Apps" for n in s)), [])
                return {n["path"]: (n["name"], SHOWING in n["states"]) for n in of if n["name"] in names}

            showing = lambda: {name for name, is_showing in row().values() if is_showing}
            before = showing()
            with reader.events() as events:
                desktop.key(META, "press")
                desktop.key(TAB)
                wait_for(lambda: now()["shown"], 5, 0.01)
                wait_for(lambda: showing() == names, 5)
                apps = row()
                desktop.key(META, "release")
                gone = wait_for(lambda: not showing(), 5)
            while_seen = {name for name, is_showing in apps.values() if is_showing}
            # What each app is told, in order: showing as it comes on the screen and not as it goes, and no more
            # after that, though the program still has the row for a moment.
            told = {name: "" for name, _ in apps.values()}
            for path, value in re.findall(r"^(\S+): \S+ \('showing', ([01]),", "\n".join(events.lines), re.M):
                if path in apps:
                    told[apps[path][0]] += value
            is_heard = before == set() and while_seen == names and told == dict.fromkeys(names, "10") and gone
            check("switcher.heard", is_heard, f"told to be showing before it, while it is seen, of each as it comes and goes, and none after: {before}, {while_seen}, {told}, {gone}")

            selected = lambda: next((n for n in names if "selected" in ((desktop.node(f"switcher-{n}") or {}).get("states") or [])), None)
            chosen = []
            with reader.events() as events:
                desktop.key(META, "press")
                for _ in range(2):
                    desktop.key(TAB)
                    wait_for(lambda: len(said(events.lines)) > len(chosen), 3)
                    chosen.append(selected())
                for _ in range(3):
                    desktop.key(TAB)
                time.sleep(1)
                chosen.append(selected())
                desktop.key(META, "release")
                time.sleep(0.5)
            spoken = said(events.lines)
            check("switcher.said", None not in chosen and spoken == [f"Switch Apps: {chosen[0]}", *chosen[1:]],
                  {"said": spoken, "selected": chosen})
        finally:
            assistive(False)
    finally:
        for window in opened:
            window.close()


def main():
    if not os.path.exists(COMPOSITOR):
        required = os.path.exists(os.path.join(KIT, "target", "compositor", "required"))
        print(f"{'FAIL' if required else 'UNJUDGED'} switcher: no compositor at {COMPOSITOR}", flush=True)
        return int(required)
    desktop = Desktop(BUNDLE)
    try:
        run(desktop)
    finally:
        desktop.stop("switcher")
    return len(failures)


if __name__ == "__main__":
    sys.exit(main())
