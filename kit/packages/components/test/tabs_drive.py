"""A driven run of the tabs' design (T2814), with real input. It prints what it sees and saves
pictures to $KIT_JOB_FILES; it is not the component's checks. Linux only, in tests/lib/session.sh."""
import json, os, sys, time

HERE = os.path.dirname(os.path.abspath(__file__))
KIT = os.path.abspath(os.path.join(HERE, "..", "..", ".."))
sys.path.insert(0, os.path.join(KIT, "tests", "lib"))
from kitapp import App, find, centre, pointer, send_input  # noqa: E402
from driving import key  # noqa: E402
from PIL import Image, ImageDraw  # noqa: E402

OUT = os.environ.get("KIT_JOB_FILES") or os.path.join(KIT, "tests", "results", "tabs")
os.makedirs(OUT, exist_ok=True)
IDS = ["s1", "s2", "o1"] + [f"several-new-{i}" for i in range(1, 17)] + [f"one-new-{i}" for i in range(5, 14)] + [f"m{i}" for i in range(1, 13)] + [f"many-new-{i}" for i in range(8, 26)]
WATCH = ",".join([f"tabs-{i}-{p}" for i in IDS for p in ("place", "title", "separator")]
                 + ["tabs-raised", "tabs-new", "tabs-sessions", "tabs-split-right", "tabs-scroller"])

a = App(bundle=os.path.join(HERE, "app", "dist", "tabs.mjs"), size="940x420", env={"KIT_WATCH_DRAWN": WATCH})


def node(id):
    return find(a.tree(), id)


def settle(s=0.7):
    a.inspect.idle(5)
    time.sleep(s)


def where(id):
    """The middle of `id` on the display, where it is drawn: a scrolled tab's too."""
    b = node(id)["bounds"]
    got = a.inspect.call("drawn", ids=[id]) or {}
    d = (got.get(id) or {}).get("bounds")
    if d and abs(d[0] - b[0]) > 1:
        print(f"NOTE {id}: tree x {b[0]:.0f}, drawn x {d[0]:.0f}", flush=True)
    x, y = centre(a, id)
    return (x + d[0] - b[0], y) if d else (x, y)


def click(id, after=0.0):
    x, y = where(id)
    pointer("move", int(x), int(y))
    pointer("click")
    time.sleep(after)


def away():
    x, y = centre(a, "tabs-window")
    pointer("move", int(x), int(y) + 60)


def walk(n, out):
    if n.get("role") in ("tab", "tablist"):
        out.append(n)
    for c in n.get("children", []):
        walk(c, out)
    return out


def state(label):
    found = walk(a.tree(), [])
    seen = []
    for n in found:
        if n["role"] == "tab":
            b = n["bounds"]
            flags = [k for k in ("selected", "focused") if n.get(k) or (n.get("states") and k in n["states"])]
            seen.append(f"{n.get('id')}[{n.get('label')!r} x={b[0]:.0f} w={b[2]:.0f} {','.join(flags)}]")
    others = {}
    for i in ("tabs-sessions", "tabs-new", "tabs-split-right", "tabs-split-below", "tabs-window"):
        n = node(i)
        others[i] = n and [round(v) for v in n["bounds"]]
    print(f"STATE {label}: {len(seen)} tabs: {' '.join(seen)} | {others}", flush=True)


def shot(name, dark=None):
    for mode, is_dark in (("light", False), ("dark", True)):
        a.inspect.call("appearance", dark=is_dark)
        settle(0.3)
        a.inspect.call("snapshot", path=os.path.join(OUT, f"{name}.{mode}.png"), id="tabs-window")
    a.inspect.call("appearance", dark=False)
    settle(0.2)


def toolbar_of(path):
    im = Image.open(path).convert("RGB")
    scale = im.width / node("tabs-window")["bounds"][2]
    return im.crop((0, 0, im.width, int(46 * scale)))


def strip(name, act, count=12, every=0.45, speed=0.06):
    """The toolbar while `act`'s motion plays slowed down to `speed`. A closed tab goes by the app's own
    clock, half a second after it closes, so a close is slowed less."""
    a.inspect.call("motion_scale", scale=speed)
    act()
    rows, t0 = [], time.time()
    for i in range(count):
        p = os.path.join(OUT, f"_{name}-{i:02}.png")
        a.inspect.call("snapshot", path=p, id="tabs-window")
        rows.append((time.time() - t0, toolbar_of(p)))
        os.remove(p)
        time.sleep(every)
    a.inspect.call("motion_scale", scale=None)
    settle()
    w, h = rows[0][1].size
    sheet = Image.new("RGB", (w, (h + 6) * len(rows)), (255, 0, 255))
    for i, (_, im) in enumerate(rows):
        sheet.paste(im, (0, i * (h + 6)))
    sheet.save(os.path.join(OUT, f"strip-{name}.png"))
    print(f"STRIP {name}: {len(rows)} pictures at {[round(t * speed * 1000) for t, _ in rows]} ms of motion", flush=True)


def recorded(act, wait=0.9):
    settle(0.3)
    a.inspect.call("lists", record=True)
    time.sleep(0.05)
    act()
    time.sleep(wait)
    a.inspect.idle(5)
    a.inspect.present()
    run = a.inspect.call("lists", record=False)
    return [(f["at"], f["nodes"]) for f in run.get("drawn") or []]


def report(label, frames):
    """Each frame's tab places; what is wrong between them; titles drawn outside their place."""
    t0 = frames[0][0] if frames else 0
    widths, faults, prev = [], [], None
    for t, f in frames:
        places = sorted(((k[5:-6], v["rect"]) for k, v in f.items() if k.endswith("-place")), key=lambda p: (p[1][0], p[1][2]))
        row = {k: round(r[2], 1) for k, r in places}
        widths.append([round(t - t0), row])
        seen = [p for p in places if p[1][2] > 0.5]
        for (k1, r1), (k2, r2) in zip(seen, seen[1:]):
            if abs(r1[0] + r1[2] - r2[0]) > 1.5:
                faults.append(["gap or overlap", round(t - t0), k1, k2, round(r2[0] - r1[0] - r1[2], 1)])
        for k, r in places:
            title = f.get(f"tabs-{k}-title")
            if title and r[2] > 0.5:
                b = title["rect"]
                if b[2] > 0.5 and (b[0] < r[0] - 0.5 or b[0] + b[2] > r[0] + r[2] + 0.5):
                    faults.append(["title past its tab (clipped by it)", round(t - t0), k, round(b[0] - r[0], 1), round(b[2], 1), round(r[2], 1)])
    for t, f in frames:
        for k, v in f.items():
            if k.endswith("-separator"):
                place = f.get(k[:-len("separator")] + "place")
                if place and place["rect"][2] > 0.5 and abs(v["rect"][0] - place["rect"][0]) > 1:
                    faults.append(["divider off its tab's edge", round(t - t0), k, round(v["rect"][0] - place["rect"][0], 1)])
    step = 0.0
    for (_, p), (_, q) in zip(widths, widths[1:]):
        for k in set(p) & set(q):
            step = max(step, abs(q[k] - p[k]))
    print(f"FRAMES {label}: {len(widths)} frames, largest width change between two {step:.1f} pt", flush=True)
    print(f"FRAMES {label} widths: {json.dumps(widths)}", flush=True)
    print(f"FRAMES {label} faults ({len(faults)}): {json.dumps(faults[:12])}", flush=True)
    raised = [[round(t - t0), [round(f["tabs-raised"]["rect"][0], 1), round(f["tabs-raised"]["rect"][2], 1)]] for t, f in frames if "tabs-raised" in f]
    print(f"FRAMES {label} raised [ms,[x,w]]: {json.dumps(raised)}", flush=True)


def menu_pick(label):
    click("tabs-sessions", 0.6)

    def walk_items(n):
        if n.get("label") == label and n.get("role") in ("menuitem", "menuitemcheckbox", "menuitemradio", "option"):
            return n
        for c in n.get("children", []):
            got = walk_items(c)
            if got:
                return got
    item = walk_items(a.tree())
    if not item:
        print("PROBLEM no menu item", label, flush=True)
        key("Escape")
        return
    click(item["id"])


def step(name, run):
    try:
        run()
    except Exception as e:  # say it and go on with the rest
        print(f"PROBLEM step {name}: {e!r}", flush=True)


def add_three():
    def act():
        for _ in range(3):
            click("tabs-new", 0.09)
    report("three adds quickly", recorded(act))
    away()
    state("after three adds")
    shot("several-5-tabs")


def one_add_one_close():
    report("one add", recorded(lambda: click("tabs-new")))
    state("after one add")

    def close_one():
        click("tabs-several-new-4-close")
    report("close the selected (last) one", recorded(close_one))
    state("after closing the selected one")
    report("close a middle one", recorded(lambda: click("tabs-several-new-1-close")))
    state("after closing a middle one")
    click("tabs-s2", 0.6)
    report("close the selected middle one", recorded(lambda: click("tabs-s2-close")))
    state("after closing the selected middle one")


def states():
    x, y = centre(a, "tabs-s1")
    pointer("move", int(x), int(y))
    settle(0.3)
    shot("state-hovered")
    send_input("down\n")
    time.sleep(0.4)
    a.inspect.call("snapshot", path=os.path.join(OUT, "state-pressed.light.png"), id="tabs-window")
    send_input("up\n")
    away()
    settle()


def keyboard():
    click("tabs-s1", 0.6)
    away()
    key("Right")
    state("Right arrow")
    shot("state-keyboard-focus")
    key("Right")
    state("Right arrow again")
    key("Left")
    state("Left arrow")
    key("Tab")
    state("Tab leaves the list")
    n = node("tabs-new")
    print("STATE new button after Tab:", {k: n.get(k) for k in ("role", "label", "focused", "states")}, flush=True)
    key("shift+Tab")
    state("Shift-Tab back into the list")
    key("Delete")
    settle()
    state("Delete closes the focused tab")
    lists = [n for n in walk(a.tree(), []) if n["role"] == "tablist"]
    print("A11Y tablist:", [(n.get("label"), len(n.get("children", []))) for n in lists], flush=True)
    for n in walk(a.tree(), []):
        if n["role"] == "tab":
            print("A11Y tab node:", json.dumps({k: v for k, v in n.items() if k != "children"}), flush=True)
            break


def sessions():
    report("switch to one tab", recorded(lambda: menu_pick("One Tab")))
    away()
    state("one tab beside New")
    shot("one-tab")
    click("tabs-hide", 0.3)
    state("lone tab hidden")
    shot("one-tab-hidden")
    report("add from a hidden lone tab", recorded(lambda: click("tabs-new")))
    away()
    state("two after hidden")
    click("tabs-hide", 0.3)
    menu_pick("Long Names")
    settle()
    away()
    shot("long-names")
    click("tabs-inactive", 0.4)
    away()
    shot("inactive")
    click("tabs-inactive", 0.4)


def narrow():
    click("tabs-narrow", 0.8)
    shot("narrow-long-names")
    menu_pick("Many Tabs")
    settle()
    away()
    state("narrow, many tabs")
    shot("narrow-many")
    frames = recorded(lambda: click("tabs-new"))
    report("add while scrolled, narrow", frames)
    away()
    state("narrow, after an add")
    shot("narrow-many-added")
    report("add while at the end, narrow", recorded(lambda: click("tabs-new")))
    away()
    last = [n["id"] for n in walk(a.tree(), []) if n["role"] == "tab"][-1]
    click(last, 0.6)
    report("close the last one while at the end, narrow", recorded(lambda: click(last + "-close")))
    away()
    state("narrow, after closing the last")
    shot("narrow-many-closed")
    menu_pick("Several Tabs")
    settle()
    for _ in range(3):
        click("tabs-new", 0.5)
    away()
    state("narrow, several with adds")
    shot("narrow-scrolling")


def tab_ids():
    return [n["id"] for n in walk(a.tree(), []) if n["role"] == "tab"]


def in_view(label):
    """Where the selected tab is drawn against the scroll area: fully in it, and clear of the fade
    unless the row is at that end."""
    settle(0.3)
    tabs = [n for n in walk(a.tree(), []) if n["role"] == "tab"]
    chosen = [n for n in tabs if n.get("selected") or "selected" in (n.get("states") or [])]
    if not chosen:
        print(f"PROBLEM {label}: no selected tab", flush=True)
        return None
    sel = chosen[0]["id"]
    ids = [n["id"] for n in tabs]
    wanted = ["tabs-scroller", sel + "-place", ids[0] + "-place", ids[-1] + "-place"]
    got = a.inspect.call("drawn", ids=wanted)
    view, place, first, last = ((got.get(i) or {}).get("bounds") or node(i)["bounds"] for i in wanted)
    left, right = view[0] + 2, view[0] + view[2] - 2
    full = min(40, 0.12 * view[2])
    at_start, at_end = first[0] >= left - 1, last[0] + last[2] <= right + 1
    before, after = place[0] - view[0], view[0] + view[2] - place[0] - place[2]
    # The fade is measured from the scroll area's edges, 2 pt outside the tabs' room.
    bad = before < 1.4 or after < 1.4 or (not at_start and before < full - 0.6) or (not at_end and after < full - 0.6)
    print(f"{'PROBLEM' if bad else 'VIEW'} {label}: {sel} room before {before:.1f} after {after:.1f}, fade {full:.1f},"
          f" row at start {at_start} at end {at_end}", flush=True)
    return sel


def keyboard_narrow(suffix=""):
    """Many tabs in a narrow window: the arrows, and a selection the app makes, to both ends."""
    if node("tabs-window")["bounds"][2] > 600:
        click("tabs-narrow", 0.8)
    menu_pick("Many Tabs")
    settle()
    for _ in range(40):
        if in_view("to the first") == "tabs-m1":
            break
        click("tabs-previous", 0.15)
    click("tabs-m1", 0.6)
    away()
    shot("many-at-start" + suffix)
    steps = len(tab_ids()) - 1
    for i in range(steps):
        key("Right")
        in_view(f"Right {i + 1}")
        if i == 4:
            shot("many-middle" + suffix)
    shot("many-at-end" + suffix)
    for i in range(steps):
        key("Left")
        in_view(f"Left {i + 1}")
    # The app's own selection, as Control-Tab: from the first back to the last, then around.
    for button, times in (("tabs-previous", 7), ("tabs-next", steps + 3), ("tabs-previous", 4)):
        for i in range(times):
            click(button, 0.15)
            away()
            in_view(f"app {button[5:]} {i + 1}")
    shot("many-app-selected" + suffix)


def strips():
    for dark in (False, True):
        a.inspect.call("appearance", dark=dark)
        strips_in(".dark" if dark else ".light")
    a.inspect.call("appearance", dark=False)


def strips_in(mode):
    menu_pick("One Tab")
    settle()
    away()

    def add():
        click("tabs-new")
        away()
    strip("add" + mode, add)
    strip("add-to-two" + mode, add)
    ids = [n["id"] for n in walk(a.tree(), []) if n["role"] == "tab"]

    def close():
        click(ids[1] + "-close")
        away()
    # At full speed, so that the whole motion and the tab's removal after it are in the pictures.
    strip("close" + mode, close, count=16, every=0.0, speed=1.0)
    click("tabs-narrow", 0.8)

    def add_scrolled():
        click("tabs-new")
        away()
    for _ in range(3):
        click("tabs-new", 0.7)
    strip("add-narrow-scrolled" + mode, add_scrolled)

    def close_scrolled():
        last = [n["id"] for n in walk(a.tree(), []) if n["role"] == "tab"][-1]
        click(last + "-close")
        away()
    strip("close-narrow-scrolled" + mode, close_scrolled, count=16, every=0.0, speed=1.0)
    click("tabs-narrow", 0.8)


def close_then_add():
    """In a narrow scrolled row, close the last tab and ask for one 100 ms later."""
    if node("tabs-window")["bounds"][2] > 600:
        click("tabs-narrow", 0.8)
    menu_pick("Many Tabs")
    settle()
    for _ in range(3):
        click("tabs-new", 0.7)
    for label, wait in (("100 ms", 0.1), ("250 ms", 0.25)):
        last = tab_ids()[-1]
        click(last, 0.6)
        view = a.inspect.call("drawn", ids=["tabs-scroller"])["tabs-scroller"]["bounds"]

        def act():
            click(last + "-close", wait)
            click("tabs-new")
        frames = recorded(act, 1.2)
        seen, jumps = [], []
        for t, f in frames:
            here = {k[5:-6]: (round(v["rect"][0]), round(v["rect"][2])) for k, v in f.items()
                    if k.endswith("-place") and v["rect"][2] > 0.5 and v["rect"][0] < view[0] + view[2]
                    and v["rect"][0] + v["rect"][2] > view[0]}
            seen.append((round(t - frames[0][0]), here))
        for (_, p), (t, q) in zip(seen, seen[1:]):
            for k in set(p) & set(q):
                if abs(q[k][0] - p[k][0]) > 30:
                    jumps.append([t, k, p[k][0], q[k][0]])
        print(f"QUICK {label}: {len(seen)} frames, moves over 30 pt between two: {json.dumps(jumps[:20])}", flush=True)
        print(f"QUICK {label} in sight [ms, id: (x, w)]: {json.dumps(seen)}", flush=True)
        settle()
        in_view(f"after close then add {label}")

    def act():
        last = tab_ids()[-1]
        click(last + "-close", 0.1)
        click("tabs-new")
        away()
    click(tab_ids()[-1], 0.6)
    strip("quick-close-add", act, count=16, every=0.0, speed=1.0)


def reduced():
    click("tabs-reduced", 0.5)
    report("add with reduced motion", recorded(lambda: click("tabs-new")))
    state("reduced, after add")
    last = [n["id"] for n in walk(a.tree(), []) if n["role"] == "tab"][-1]
    report("close with reduced motion", recorded(lambda: click(last + "-close")))
    click("tabs-reduced", 0.3)


try:
    a.wait_first_frame()
    a.wait_sockets()
    settle(1)
    state("at start")
    shot("start")
    if os.environ.get("TABS_ONLY_QUICK"):
        ONLY = (("close then add", close_then_add),)
    else:
        ONLY = None
    steps = ONLY or ((("keyboard narrow", lambda: keyboard_narrow("-1x")),) if os.environ.get("TABS_ONLY_VIEW") else (("add three", add_three), ("add and close", one_add_one_close), ("states", states),
                      ("keyboard", keyboard), ("sessions", sessions), ("strips", strips),
                      ("reduced", reduced), ("narrow", narrow), ("keyboard narrow", keyboard_narrow), ("close then add", close_then_add)))
    for name, run in steps:
        step(name, run)
finally:
    a.stop()
    errors = [l for l in open(a.err_path) if "rror" in l or "warn" in l.lower()]
    print("APP LOG problems:", "".join(errors[:30]), flush=True)
