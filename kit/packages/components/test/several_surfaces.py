"""Several shell surfaces of one program (T808, docs/shell-surfaces.md): test/app/severalSurfaces.tsx,
which mounts what a file tells it to, under the headless session's compositor (sway) beside an
ordinary window, and under our compositor.

- `five`: a background, a bar, a dock, a panel and an overlay of one program are shown, each at its
  size and place and on its level, with a window between them; a press on the overlay's square
  reaches the window under it (pointer="none"), one on the bar's button reaches the bar;
- `memory`: what the three further surfaces cost the program, in memory only it uses;
- `keys`: what is typed goes to the panel, which has the keyboard while it is shown, and is heard in
  no other surface; once it is gone, a press on the dock's field gives the dock the keyboard
  (keyboard="onPress");
- `others-stay`: one removed and another shown while the bar and the background stay: nothing of
  these is built again, and under our compositor they draw no frame. This one tells every surface
  its size again when one comes or goes, and each answers with a frame. The one removed comes back
  when it is mounted again;
- `same-name`: the bar's element goes and another of its name comes in one update: the surface is
  never hidden, and the window tiled under it never moves;
- `two-of-one-name`: the second is not shown, and one line says so;
- `replaced`: a surface's name changed, and its keyboard changed to and from `onPress`: another
  surface takes its place, what was typed in it is still there, and the new rule holds;
- `display`: a surface that names a display that is not there is on the main one, with a line; it
  goes to that display once it is there; the components in it are told that display's scale (2) and
  those in the bar are told theirs (1); the display gone, the app is told once (`onClose`) and the
  surface is hidden, and given no display's name it is on the main one. What is live in it is
  announced as it comes, a second after, and not again as it goes to the other display;
- `off-the-screen`: one that a window over the whole screen hides before that second is over never
  announces what it came with, and announces what is new once it is back;
- `menus`: a menu that closes in the dock as another opens in the panel, in one update, still fades
  in the dock (T760); one that closes as another opens in the dock itself goes at once;
- `gap`: the longest time between two frames of the bar's turning mark, at rest and while the
  panel redraws 600 boxes 20 times. Said; a bound is held where frames were enough to judge;
- `ours`: two, then five, then two surfaces under our compositor, by its own picture, and the
  frames of those that stay while another comes and goes; UNJUDGED
  without its binary (KIT_COMPOSITOR, or target/compositor/rouge-compositor).

Linux, in the headless session:

    python3 packages/components/test/several_surfaces.py     # after building test/app/severalSurfaces.tsx

Each check prints PASS or FAIL with what it saw; the exit status is the number of failures."""
import json, os, shutil, subprocess, sys, tempfile, time, types

HERE = os.path.dirname(os.path.abspath(__file__))
KIT = os.path.abspath(os.path.join(HERE, "..", "..", ".."))
sys.path.insert(0, os.path.join(KIT, "tests", "lib"))
sys.path.insert(0, HERE)
from atspi import Client, said as announced  # noqa: E402
from kitapp import App, CLI, Inspect, NODE, centre, find, pointer, window_rect  # noqa: E402
from checks import check, failures, not_judged  # noqa: E402
from driving import key, typed  # noqa: E402
import compositor  # noqa: E402
from pixels import pixel, png_rows  # noqa: E402
from compositor import COMPOSITOR, ask, wait_for  # noqa: E402
from sway import colour_at, log_tail, near_on_screen as near, output_size, sway, window, window_y_once_moved  # noqa: E402

BUNDLE = os.path.join(HERE, "app", "dist", "severalSurfaces.mjs")
GREEN, RED, OCHRE, GREY, BLUE = (0x20, 0xC0, 0x40), (0xC0, 0x20, 0x40), (0xC0, 0xA0, 0x20), (0xE0, 0xE0, 0xE0), (0x20, 0x40, 0xC0)
FIVE = ["background", "bar", "dock", "panel", "overlay"]
# The panel's top: 100 from the edge, under the space the bar reserves.
PANEL_Y = 128
# What three more surfaces may cost, and what may be added by as many as come and go after that.
MORE_MB, KEPT_MB = 15, 5
NAMES = 40


class Told:
    """The file that says what the program mounts."""

    def __init__(self, work):
        self.path = os.path.join(work, "state.json")

    def say(self, *mounted, **more):
        with open(self.path + ".new", "w") as f:
            json.dump({"mounted": mounted, **more}, f)
        os.rename(self.path + ".new", self.path)


def surfaces(tree):
    """Each surface of the program: its name, its states and its size."""
    return {s["label"]: {"states": s.get("states") or [], "size": s["bounds"][2:]} for s in tree.get("children") or []}


def shown(a, *names, timeout=20):
    """The program's surfaces once these, and only these, are shown; or as they are at the end."""
    last = {}

    def are():
        nonlocal last
        try:
            last = surfaces(a.tree())
        except Exception as e:  # not serving yet
            last = {"error": str(e)}
            return False
        return set(last) == set(names) and all("shown" in s["states"] for s in last.values())

    return bool(wait_for(are, timeout, 0.03)), last


def said(a, *words):
    return [l for l in open(a.err_path, errors="replace").read().splitlines() if all(w in l for w in words)]


def keys_of(a, name):
    return [l.split(" key ")[1] for l in said(a, f"several: {name} key ")]


def pressed(app, id):
    return int((find(app.tree(), id) or {}).get("label", "pressed -1").split()[-1])


def press(x, y):
    pointer("move", int(x), int(y) + 1)
    pointer("move", int(x), int(y))
    time.sleep(0.2)
    pointer("click")
    time.sleep(0.3)


def value(a, id):
    return (find(a.tree(), id) or {}).get("value") or ""


def used_mb(pid):
    """What the process uses, a page that others use too divided among them."""
    time.sleep(1)
    with open(f"/proc/{pid}/smaps_rollup") as f:
        return sum(int(l.split()[1]) for l in f if l.startswith("Pss:")) / 1024


def memory(a, told):
    """Two surfaces, five, and two again, once each was drawn before; then surfaces that come and go,
    each under a name of its own. The program keeps most of the memory a closed one used, and the next
    one takes it. (A program of its own costs 140 MB.)"""
    readings = []
    for names in (FIVE, ["background", "bar"], FIVE, ["background", "bar"]):
        told.say(*names)
        shown(a, *names)
        readings.append(round(used_mb(a.p.pid), 1))
    _, two, five_, again = readings
    check("several.memory", five_ - two <= MORE_MB and again - two <= KEPT_MB, {"two": two, "five": five_, "two_again": again, "first_five": readings[0]})
    # Twice as many: what the first ones added once is told from what each one leaves.
    after = []
    for i in range(2 * NAMES):
        name = f"dock-{i}"
        told.say("background", "bar", "dock", dockName=name)
        if not shown(a, "background", "bar", name)[0]:
            check("several.memory.come-and-go", False, {"not shown": name})
            return
        if (i + 1) % NAMES == 0:
            told.say("background", "bar")
            shown(a, "background", "bar")
            after.append(round(used_mb(a.p.pid), 1))
    check("several.memory.come-and-go", after[-1] - again <= KEPT_MB, {"names": [NAMES, 2 * NAMES], "before": again, "after": after})


def five(a, w, told):
    told.say(*FIVE)
    ok, got = shown(a, *FIVE)
    ow, oh = output_size()
    panel = got.get("panel", {}).get("size") or [0, 0]
    sizes = {"background": [ow, oh], "bar": [ow, 28], "dock": [300, 60], "panel": [320, panel[1]], "overlay": [ow, oh]}
    check("several.five.shown", ok and all(got[n]["size"] == s for n, s in sizes.items()) and panel[1] > 28, {"surfaces": got})
    if not ok:
        return
    a.inspect.present()
    time.sleep(0.1)
    r = window_rect(w.p.pid)
    at = {
        "background": (colour_at(20, oh // 2), GREEN),
        "bar": (colour_at(ow - 20, 14), RED),
        "dock": (colour_at(ow // 2 - 146, oh - 12), OCHRE),
        "panel": (colour_at(ow // 2 - 156, PANEL_Y + 4), GREY),
        "overlay": (colour_at(ow // 2, oh // 2), BLUE),
        "window": (colour_at(r["x"] + r["width"] - 20, r["y"] + r["height"] - 20), (255, 255, 255)),
    }
    check("several.five.each-at-its-place", all(near(c, want) for c, want in at.values()), {"seen": {n: c for n, (c, _) in at.items()}, "window": r})

    # The square covers the window's button, and lets the press through.
    x, y = centre(w, "sh-press")
    covered = near(colour_at(int(x), int(y)), BLUE)
    before = pressed(w, "sh-press")
    press(x, y)
    under = pressed(w, "sh-press") - before
    b = find(a.tree(), "bar-press")["bounds"]
    press(b[0] + b[2] / 2, b[1] + b[3] / 2)
    check("several.five.each-its-own-pointer", covered and under == 1 and pressed(a, "bar-press") == 1,
          {"covered": covered, "window_presses": under, "bar_presses": pressed(a, "bar-press")})


def keys(a, told):
    # The field takes the letters; a shortcut it has no use for is told to the listeners.
    typed("abc")
    wait_for(lambda: value(a, "panel-field") == "abc", 5)
    key("ctrl+j")
    wait_for(lambda: keys_of(a, "panel"), 5)
    heard = {n: keys_of(a, n) for n in FIVE[:4]}
    check("several.keys.to-the-one-that-has-the-keyboard", value(a, "panel-field") == "abc" and heard == {"background": [], "bar": [], "dock": [], "panel": ["j"]},
          {"field": value(a, "panel-field"), "heard": heard})
    told.say("background", "bar", "dock")
    ok, got = shown(a, "background", "bar", "dock")
    ow, oh = output_size()
    press(ow // 2, oh - 8 - 30)
    typed("de")
    wait_for(lambda: value(a, "dock-field") == "de", 5)
    key("ctrl+l")
    wait_for(lambda: keys_of(a, "dock"), 5)
    heard = {n: keys_of(a, n) for n in FIVE[:4]}
    check("several.keys.on-a-press", ok and value(a, "dock-field") == "de" and heard == {"background": [], "bar": [], "dock": ["l"], "panel": ["j"]},
          {"surfaces": got, "field": value(a, "dock-field"), "heard": heard})


def frames_during(a, f):
    """The frames each surface drew while `f` ran, by the surface's name."""
    a.inspect.call("lists", record=True)
    f()
    out = {}
    for fr in a.inspect.call("lists", record=False).get("frames") or []:
        out.setdefault((fr.get("window") or "?").split(".")[-1], []).append(fr)
    return out


def dock_to_panel_and_back(a, told):
    """What each surface did meanwhile: its frames, and how often its view ran."""
    told.say("background", "bar", "dock")
    shown(a, "background", "bar", "dock")
    for n in ("background", "bar", "dock"):
        a.inspect.idle(5, surface=n)
    went = []

    def change():
        told.say("background", "bar", "panel")
        went.append(shown(a, "background", "bar", "panel")[0])
        told.say("background", "bar", "dock")
        went.append(shown(a, "background", "bar", "dock")[0])
        time.sleep(0.3)

    did = {n: {"frames": len(f), "views": sum(fr["views"] for fr in f)} for n, f in frames_during(a, change).items()}
    return went == [True, True] and all(did.get(n, {}).get("views", 0) > 0 for n in ("dock", "panel")), did


def others_stay(a, told):
    first = len(said(a, " dock: shown"))
    ok, did = dock_to_panel_and_back(a, told)
    check("several.others-stay", ok and all(did.get(n, {}).get("views", 0) == 0 for n in ("bar", "background")), did)
    again = len(said(a, " dock: shown")) - first
    ow, oh = output_size()
    check("several.comes-back", again == 1 and near(colour_at(ow // 2 - 146, oh - 12), OCHRE) and near(colour_at(ow // 2 - 156, PANEL_Y + 4), GREEN),
          {"shown_again": again, "dock": colour_at(ow // 2 - 146, oh - 12), "where_the_panel_was": colour_at(ow // 2 - 156, PANEL_Y + 4)})


def same_name(a, w, told):
    sway("[pid=%d]" % w.p.pid, "floating", "disable")
    try:
        start = window_y_once_moved(w, 28)["y"]
        b = find(a.tree(), "bar-press")["bounds"]
        press(b[0] + b[2] / 2, b[1] + b[3] / 2)
        counted = pressed(a, "bar-press")
        times = len(said(a, " bar: shown"))
        told.say("background", "bar", "dock", barKey=1)
        ys, bars = set(), set()
        end = time.time() + 1.5
        while time.time() < end:
            ys.add(window_rect(w.p.pid)["y"])
            bars.add(colour_at(400, 14))
        # The new element's own count: from none.
        fresh = wait_for(lambda: pressed(a, "bar-press") == 0, 5)
        check("several.same-name.never-leaves", start == 28 and counted > 0 and bool(fresh) and ys == {28} and all(near(c, RED) for c in bars) and len(said(a, " bar: shown")) == times,
              {"window_y": sorted(ys), "bar": sorted(bars), "count_before": counted, "count_after": pressed(a, "bar-press"), "shown": [times, len(said(a, " bar: shown"))]})
    finally:
        sway("[pid=%d]" % w.p.pid, "floating", "enable")


def two_of_one_name(a, told):
    told.say("background", "bar", "dock", "second", barKey=1)
    line = wait_for(lambda: said(a, "another one has this name"), 10) or []
    time.sleep(0.3)
    ow, oh = output_size()
    # The tree has both, and says which is on the screen.
    names = [[s["label"], "shown" in (s.get("states") or [])] for s in a.tree().get("children") or []]
    check("several.two-of-one-name", len(line) == 1 and "bar" in line[0] and names == [["background", True], ["bar", True], ["dock", True], ["bar", False]] and near(colour_at(ow // 2 - 146, oh - 12), OCHRE) and near(colour_at(400, 14), RED),
          {"line": line, "surfaces": names})
    told.say("background", "bar", "dock", barKey=1)
    shown(a, "background", "bar", "dock")


def replaced(a, told):
    ow, oh = output_size()
    middle = (ow // 2, oh - 8 - 30)
    press(*middle)
    typed("de")
    wait_for(lambda: value(a, "dock-field") == "de", 5)
    text = value(a, "dock-field")
    told.say("background", "bar", "dock", barKey=1, dockName="dock-two")
    ok, got = shown(a, "background", "bar", "dock-two")
    kept = value(a, "dock-field")
    press(*middle)
    typed("f")
    wait_for(lambda: value(a, "dock-field") != kept, 5)
    check("several.replaced.by-name", ok and text != "" and kept == text and len(value(a, "dock-field")) == len(text) + 1,
          {"surfaces": got, "before": text, "kept": kept, "typed_more": value(a, "dock-field")})

    text = value(a, "dock-field")
    told.say("background", "bar", "dock", barKey=1, dockName="dock-two", dockKeyboard="never")
    never, _ = shown(a, "background", "bar", "dock-two") if wait_for(lambda: len(said(a, " dock-two: shown")) == 2, 10) else (False, None)
    press(*middle)
    typed("g")
    time.sleep(0.3)
    held = value(a, "dock-field")
    told.say("background", "bar", "dock", barKey=1, dockName="dock-two", dockKeyboard="onPress")
    again = bool(wait_for(lambda: len(said(a, " dock-two: shown")) == 3, 10))
    press(*middle)
    typed("h")
    wait_for(lambda: value(a, "dock-field") != held, 5)
    after = value(a, "dock-field")
    check("several.replaced.by-keyboard", never and again and held == text and len(after) == len(text) + 1 and "h" in after,
          {"before": text, "never": held, "on_press": after, "shown": len(said(a, " dock-two: shown"))})


def display(a, w, told):
    session = lambda is_on: subprocess.run([os.path.join(KIT, "tests", "lib", "session.sh"), "assistive", "on" if is_on else "off"], check=is_on, capture_output=True, timeout=10)
    session(True)
    try:
        with Client(a.p.pid).events() as e:
            to_another_display(a, told, lambda: announced(e.lines))
            off_the_screen(a, w, told, lambda: announced(e.lines))
    finally:
        session(False)


def off_the_screen(a, w, told, words):
    """`words`: what an assistive client has been told so far."""
    whole = lambda is_on: sway("[pid=%d]" % w.p.pid, "fullscreen", "enable" if is_on else "disable")
    ow, oh = output_size()
    is_seen = lambda: near(colour_at(ow // 2 - 146, oh - 12), OCHRE)
    before = len(words())
    for _ in range(5):
        at = time.monotonic()
        told.say("background", "bar", "dock", barKey=1)
        shown(a, "background", "bar", "dock")
        whole(True)
        took = time.monotonic() - at
        if took < 0.8 and len(words()) == before:
            break
        # The second may have been over: another surface is tried.
        whole(False)
        told.say("background", "bar", barKey=1)
        shown(a, "background", "bar")
        time.sleep(1.5)
        before = len(words())
    else:
        not_judged("several.off-the-screen", "the surface was never hidden soon enough after its coming", {"the last time after s": round(took, 2)})
        return
    try:
        hidden = bool(wait_for(lambda: not is_seen(), 5))
        time.sleep(1.5)
        while_away = words()[before:]
    finally:
        whole(False)
    back = bool(wait_for(is_seen, 5))
    time.sleep(1.5)
    once_back = words()[before:]
    told.say("background", "bar", "dock", barKey=1, dockWords="The dock has news")
    wait_for(lambda: len(words()) > before + len(once_back), 5)
    check("several.off-the-screen.only-what-is-new", hidden and back and [while_away, once_back, words()[before:]] == [[], [], ["The dock has news"]],
          {"hidden": hidden, "after s": round(took, 2), "while away": while_away, "back": back, "once back": once_back, "then": words()[before:]})
    told.say("background", "bar", barKey=1)
    shown(a, "background", "bar")


def to_another_display(a, told, words):
    """`words`: what an assistive client has been told so far."""
    said_before = len(said(a, "there is no display"))
    outputs = lambda: [o["name"] for o in json.loads(sway("-t", "get_outputs", "-r"))]
    before = outputs()
    # A headless compositor numbers its displays: the next one's name is known.
    name = "HEADLESS-%d" % (max(int(o.split("-")[-1]) for o in before) + 1)
    told.say("background", "bar", "dock", barKey=1, dockDisplay=name)
    wait_for(words, 10)
    as_it_comes = words()
    lines = wait_for(lambda: said(a, "there is no display")[said_before:], 10) or []
    shown(a, "background", "bar", "dock")
    ow, oh = output_size()
    on_main = near(colour_at(ow // 2 - 146, oh - 12), OCHRE)
    try:
        # Where it is: with two and no place given, the compositor would move it.
        sway("output", before[0], "position", "0", "0")
        sway("create_output")
        made = wait_for(lambda: name in outputs(), 5)
        sway("output", name, "resolution", "1600x1200", "position", str(ow), "0", "scale", "2")
        scales = lambda n: [l.split(" scale ")[1] for l in said(a, f"several: {n} scale ")]
        told_two = wait_for(lambda: scales("dock")[-1:] == ["2"], 10)
        shown(a, "background", "bar", "dock")
        a.inspect.present()
        time.sleep(0.1)
        # 800 by 600 points, to the right of the main one.
        there = wait_for(lambda: near(colour_at(ow + 400 - 146, 600 - 12), OCHRE), 5)
        left = not near(colour_at(ow // 2 - 146, oh - 12), OCHRE)
        check("several.display.goes-to-the-one-it-names", len(lines) == 1 and on_main and bool(made) and bool(there) and left,
              {"line": lines, "on_the_main_one": on_main, "displays": outputs(), "there": bool(there), "left_the_main_one": left})
        check("several.display.each-its-own-scale", bool(told_two) and scales("bar")[-1] == "1" and scales("background")[-1] == "1",
              {n: scales(n) for n in ("dock", "bar", "background")})
        time.sleep(1.5)
        moved = words()
    finally:
        sway("output", name, "unplug")
    wait_for(lambda: said(a, "several: dock closed"), 10)
    time.sleep(0.3)
    got = surfaces(a.tree())
    told.say("background", "bar", "dock", barKey=1)
    again, _ = shown(a, "background", "bar", "dock")
    wait_for(lambda: len(words()) > len(moved), 5)
    check("several.display.its-words-once", [as_it_comes, moved, words()] == [["The dock is here"], ["The dock is here"], 2 * ["The dock is here"]],
          {"as it comes": as_it_comes, "on the other display too": moved, "shown again": words()})
    closed = len(said(a, "several: dock closed"))
    check("several.display.gone", closed == 1 and [n for n, s in got.items() if "shown" in s["states"]] == ["background", "bar"] and again and near(colour_at(ow // 2 - 146, oh - 12), OCHRE),
          {"closed": closed, "surfaces": got, "on_the_main_one_again": again})
    told.say("background", "bar", barKey=1)
    shown(a, "background", "bar")


def menus(a, told):
    pieces = ("background", "bar", "dock", "panel")

    def leaving(before, after):
        """In how many frames the dock's first menu is drawn leaving, when the state goes from one to the other."""
        told.say(*pieces, menus=before)
        shown(a, *pieces)
        there = bool(wait_for(lambda: find(a.tree(), "dock-menu-1"), 5))
        a.inspect.idle(5, surface="dock")
        a.inspect.call("lists", record=True)
        told.say(*pieces, menus=after)
        time.sleep(1.5)
        drawn = a.inspect.call("lists", record=False).get("drawn") or []
        opened = any(set(f["nodes"]) - {"dock-menu-1"} for f in drawn)
        return there and opened, [round(f["nodes"]["dock-menu-1"]["opacity"], 2) for f in drawn if f["nodes"].get("dock-menu-1", {}).get("exiting")]

    ok, inks = leaving({"dock": 1}, {"panel": 1})
    check("several.menus.one-opens-in-another-surface", ok and len(inks) > 5, {"both seen": ok, "ink as it leaves": inks[:20]})
    ok, inks = leaving({"dock": 1}, {"dock": 2})
    check("several.menus.one-opens-in-the-same", ok and len(inks) <= 1, {"both seen": ok, "ink as it leaves": inks[:20]})


def gap(a, told):
    """The bar's mark turns while the panel is updated."""
    mounted = ("background", "bar", "panel")
    told.say(*mounted, barKey=1, isSpinning=True, boxes=600)
    shown(a, *mounted)
    time.sleep(0.5)
    at = lambda frames: [fr["at"] for fr in frames]
    longest = lambda f: max((b - x for x, b in zip(f, f[1:])), default=None)

    def update():
        for i in range(20):
            told.say(*mounted, barKey=1, isSpinning=True, boxes=600, round=i + 1)
            time.sleep(0.1)

    rest = at(frames_during(a, lambda: time.sleep(2)).get("bar", []))
    drew = frames_during(a, update)
    busy = at(drew.get("bar", []))
    seen = {"at_rest": {"frames": len(rest), "longest_ms": longest(rest)}, "while_updating": {"frames": len(busy), "longest_ms": longest(busy), "panel_frames": len(drew.get("panel", []))}}
    if len(rest) < 60 or longest(rest) > 60:
        not_judged("several.gap", "the mark at rest missed frames here", seen)
    else:
        check("several.gap", len(drew.get("panel", [])) >= 15 and longest(busy) < longest(rest) + 100, seen)


def ours(work):
    """Two, five and two again under our compositor, which starts the program."""
    told = Told(work)
    told.say("background", "bar")
    insp = os.path.join(work, "inspect.sock")
    comp, log, log_path, ctl = compositor.start(1, work, "several", f"{NODE} {CLI} start --bundle {BUNDLE}",
                                             {"KIT_SHELL": "1", "KIT_SHELL_TRACE": "1", "KIT_INSPECT": insp, "SEVERAL_STATE": told.path})
    a = types.SimpleNamespace(inspect=Inspect(insp), tree=lambda: Inspect(insp).tree())
    (wide, high), rows = compositor.SIZE, lambda: png_rows(ask(ctl, {"cmd": "picture"})["png"])
    places = {"background": ((20, high // 3), GREEN), "bar": ((wide - 20, 14), RED), "dock": ((wide // 2 - 146, high - 12), OCHRE),
              "panel": ((wide // 2 - 156, PANEL_Y + 4), GREY), "overlay": ((wide // 2, high // 2 + 90), BLUE)}
    try:
        for step, names in (("two", ["background", "bar"]), ("five", FIVE), ("two-again", ["background", "bar"])):
            told.say(*names)
            ok, got = shown(a, *names, timeout=30)
            # "shown" is said before the frame that shows it (T1525).
            seen = {}

            def is_right():
                picture = rows()
                seen.update({n: pixel(picture, *at) for n, (at, _) in places.items()})
                return all(near(seen[n], want) == (n in names) for n, (_, want) in places.items())
            right = bool(wait_for(is_right, 5, 0.05))
            check(f"several.ours.{step}", ok and right, {"surfaces": got, "seen": seen} if ok and right else {"surfaces": got, "seen": seen, "log": open(log_path, errors="replace").read()[-1500:]})
        ok, did = dock_to_panel_and_back(a, told)
        check("several.ours.others-draw-nothing", ok and "bar" not in did and "background" not in did, did)
    except Exception as e:
        check("several.ours", False, {"error": repr(e)[:600], "log": open(log_path, errors="replace").read()[-1500:]})
    finally:
        compositor.stop(comp, log, log_path, "several-surfaces.log")


def main():
    # A short path: the sockets are in it.
    work = tempfile.mkdtemp(prefix="kit-sv-", dir="/tmp")
    told = Told(work)
    told.say("background", "bar")
    w = window()
    a = App(bundle=BUNDLE, painter="shipped", n=1, cwd=work, env={"KIT_SHELL": "1", "KIT_SHELL_TRACE": "1", "SEVERAL_STATE": told.path, "KIT_WATCH_DRAWN": "dock-menu-*,panel-menu-*"})
    try:
        a.wait_sockets(30)
        ok, got = shown(a, "background", "bar", timeout=30)
        check("several.two.shown", ok, {"surfaces": got})
        for name, f in (("memory", lambda: memory(a, told)), ("five", lambda: five(a, w, told)), ("keys", lambda: keys(a, told)), ("others-stay", lambda: others_stay(a, told)),
                        ("same-name", lambda: same_name(a, w, told)), ("two-of-one-name", lambda: two_of_one_name(a, told)), ("replaced", lambda: replaced(a, told)),
                        ("display", lambda: display(a, w, told)), ("menus", lambda: menus(a, told)), ("gap", lambda: gap(a, told))):
            try:
                f()
            except Exception as e:
                check(f"several.{name}", False, {"error": repr(e)[:800], "alive": a.p.poll() is None})
    finally:
        a.stop()
        w.stop()
        if failures:
            log_tail(a)
    if os.access(COMPOSITOR, os.X_OK):
        ours(work)
    elif os.path.exists(os.path.join(KIT, "target", "compositor", "required")):
        check("several.ours.compositor", False, f"no compositor at {os.path.relpath(COMPOSITOR, KIT)}, and this run must have one (arm64 in the workflow)")
    else:
        print(f"UNJUDGED several.ours: SKIPPED, no compositor at {os.path.relpath(COMPOSITOR, KIT)} (KIT_COMPOSITOR)", flush=True)
    shutil.rmtree(work, ignore_errors=True)
    print(f"{len(failures)} failures", flush=True)
    return len(failures)


if __name__ == "__main__":
    sys.exit(main())
