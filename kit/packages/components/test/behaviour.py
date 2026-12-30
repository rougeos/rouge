#!/usr/bin/env python3
"""Behaviour and accessibility of the components, with real pointer and keyboard input in a
headless session, read back through our inspect interface (test/app/main.tsx is the app).

    packages/components/test/behaviour.sh     # builds the app, starts a session, runs this

Each check prints PASS or FAIL with what it saw; the exit status is the number of failures.
"""
import json, math, os, re, subprocess, sys, tempfile, time
from PIL import Image

HERE = os.path.dirname(os.path.abspath(__file__))
KIT = os.path.abspath(os.path.join(HERE, "..", "..", ".."))
sys.path.insert(0, os.path.join(KIT, "tests", "lib"))
from kitapp import App, find, centre, pointer, window_rect, send_input  # noqa: E402
from checks import failures, check, not_judged  # noqa: E402,F401
from driving import key, typed, click, wait_for, modclick, chord  # noqa: E402,F401
from reading import out, node, walk, focused, bounds, in_view, MENU_ROW, item_rows, text_in  # noqa: E402,F401
import interrupted  # noqa: E402
import rings  # noqa: E402
import focusring  # noqa: E402
import chevron  # noqa: E402
import spacepress  # noqa: E402
import toolbar_title  # noqa: E402

def inside(a, root, ids):
    r = find(a.tree(), root)
    sub = {n.get("id") for n in walk(r)} if r else set()
    return bool(ids) and all(i in sub for i in ids)


def overlays(a):
    """Menus, selects, the context menu, the tooltip and the dialog (docs/overlays.md)."""
    # Menu: a press opens it; the trigger reports expanded and the popup is a menu.
    check("a11y.menu-trigger-collapsed", "collapsed" in node(a, "menu").get("states", []), node(a, "menu").get("states"))
    had = focused(a)
    click(a, "menu")
    m = node(a, "menu-menu")
    check("menu.opens", m.get("role") == "menu" and "expanded" in node(a, "menu").get("states", []), [m.get("role"), node(a, "menu").get("states")])
    check("a11y.menu-items", [n.get("role") for n in walk(m) if n.get("role") == "menuitem"].__len__() == 5
          and "disabled" in node(a, "menu-menu-off").get("states", []), [node(a, "menu-menu-new").get("role"), node(a, "menu-menu-off").get("states")])
    tb, mb = bounds(a, "menu"), bounds(a, "menu-menu")
    check("menu.below-trigger", tb and mb and abs(mb[1] - (tb[1] + tb[3] + 2)) < 0.6 and abs(mb[0] - tb[0]) < 0.6, [tb, mb])
    # Arrows move the highlight and skip the disabled item; Return chooses.
    key("Down")
    key("Down")
    key("Return")
    check("menu.arrows-skip-disabled-and-return", out(a, "menu") == "rename" and not find(a.tree(), "menu-menu"), out(a, "menu"))
    # To the text area that had it, not to the menu's button: a press there takes it from no field (T1094).
    check("menu.focus-returns", had != [] and focused(a) == had, [had, focused(a)])
    # Type-ahead.
    click(a, "menu")
    typed("du")
    key("Return")
    check("menu.type-ahead", out(a, "menu") == "duplicate", out(a, "menu"))
    # The pointer highlights; a press on an item chooses it.
    click(a, "menu")
    x, y = centre(a, "menu-menu-delete")
    pointer("move", int(x), int(y))
    time.sleep(0.25)
    # The highlight follows the pointer: Return now chooses the item under it.
    key("Return")
    check("menu.pointer-highlights", out(a, "menu") == "delete", out(a, "menu"))
    click(a, "menu")
    click(a, "menu-menu-new")
    check("menu.click-chooses", out(a, "menu") == "new", out(a, "menu"))
    # Escape, Tab and a press outside close it; the outside press does not reach what is below.
    click(a, "menu")
    key("Escape")
    check("menu.escape-closes", not find(a.tree(), "menu-menu") and out(a, "cancels") == "1", [bool(find(a.tree(), "menu-menu")), out(a, "cancels")])
    click(a, "menu")
    key("Tab")
    check("menu.tab-closes", not find(a.tree(), "menu-menu"), bool(find(a.tree(), "menu-menu")))
    bx, by = centre(a, "btn")  # read first: the content below a modal overlay leaves the tree
    before = out(a, "presses")
    click(a, "menu")
    pointer("move", int(bx), int(by))
    pointer("click")
    time.sleep(0.25)
    check("menu.outside-press-closes", not find(a.tree(), "menu-menu") and out(a, "presses") == before, [bool(find(a.tree(), "menu-menu")), before, out(a, "presses")])

    # Select: opens over its trigger with the chosen item highlighted, its row on the trigger; a
    # press chooses.
    click(a, "sel")
    l = node(a, "sel-list")
    tb, lb, rb = bounds(a, "sel"), l.get("bounds"), bounds(a, "sel-list-medium")
    check("select.opens-over", l.get("role") == "listbox" and tb and lb and rb and abs((rb[1] + rb[3] / 2) - (tb[1] + tb[3] / 2)) < 0.6
          and lb[2] >= tb[2] - 0.5, [tb, lb, rb])
    check("a11y.select-option-selected", "selected" in node(a, "sel-list-medium").get("states", []) and node(a, "sel-list-small").get("role") == "option",
          [node(a, "sel-list-medium").get("states"), node(a, "sel-list-small").get("role")])
    click(a, "sel-list-large")
    check("select.click-chooses", out(a, "sel") == "large" and not find(a.tree(), "sel-list"), out(a, "sel"))
    # The keyboard: Space opens, arrows move from the chosen item, Return chooses.
    a.action("sel", "focus")
    key("space")
    key("Up")
    key("Return")
    check("select.keyboard", out(a, "sel") == "medium", out(a, "sel"))
    check("select.focus-returns", "sel" in focused(a), focused(a))
    # A small select: the chosen row lies over the trigger, its centre on the trigger's centre,
    # and its rows are the trigger's height. The session is at scale 1, where the list's hairline
    # edge is a whole point, not the half point the placement counts: within that half point
    # here, exact at scale 2.
    click(a, "selo")
    tb, rb, lb = bounds(a, "selo"), bounds(a, "selo-list-medium"), bounds(a, "selo-list")
    check("select.over-centres-chosen", tb and rb and abs((rb[1] + rb[3] / 2) - (tb[1] + tb[3] / 2)) < 0.6 and abs(rb[3] - tb[3]) < 0.1, [tb, rb, lb])
    key("Down")
    key("Return")
    check("select.over-chooses", out(a, "selo") == "large", out(a, "selo"))

    # Context menu: a secondary press opens it at the pointer.
    x, y = centre(a, "ctx")
    ob = bounds(a, "ctx")
    pointer("move", int(x), int(y))
    pointer("rclick")
    time.sleep(0.3)
    cb = bounds(a, "ctx-menu")
    # The pointer in window points: the area's centre, as the pointer was placed (whole pixels).
    wx, wy = ob[0] + ob[2] / 2, ob[1] + ob[3] / 2
    check("context.opens-at-pointer", cb is not None and abs(cb[0] - wx) < 1.5 and abs(cb[1] - wy) < 1.5, [wx, wy, cb])
    key("Down")
    key("Return")
    check("context.chooses", out(a, "ctx") == "cut" and not find(a.tree(), "ctx-menu"), out(a, "ctx"))

    # Tooltip: shown after the pointer rests, gone when it leaves.
    x, y = centre(a, "tip-btn")
    pointer("move", int(x), int(y))
    time.sleep(0.3)
    early = bool(find(a.tree(), "tip-tip"))
    time.sleep(0.8)
    t = node(a, "tip-tip")
    tb, bb = t.get("bounds"), bounds(a, "tip")
    check("tooltip.after-delay", not early and t.get("role") == "tooltip" and t.get("label") == "Help" and tb and bb and abs(tb[1] + tb[3] + 2 - bb[1]) < 0.6,
          [early, t.get("role"), tb, bb])
    pointer("move", 10, 10)
    time.sleep(0.25)
    check("tooltip.leaves", not find(a.tree(), "tip-tip"), bool(find(a.tree(), "tip-tip")))

    # Dialog: focus moves in and stays in; Return confirms, Escape cancels; focus comes back;
    # what is behind cannot be pressed.
    bx, by = centre(a, "btn")
    before = out(a, "presses")
    click(a, "dlg-open")
    d = node(a, "dlg")
    check("dialog.opens", d.get("role") == "dialog" and d.get("label") == "Rename", [d.get("role"), d.get("label")])
    check("dialog.focus-inside", inside(a, "dlg", focused(a)), focused(a))
    stops = []
    for _ in range(4):
        key("Tab")
        stops += focused(a)
    check("dialog.tab-stays-inside", inside(a, "dlg", stops), stops)
    pointer("move", int(bx), int(by))
    pointer("click")
    time.sleep(0.25)
    still = bool(find(a.tree(), "dlg"))
    key("Return")
    check("dialog.behind-inert", out(a, "presses") == before and still, [before, out(a, "presses"), still])
    check("dialog.return-confirms", out(a, "dlg") == "confirm" and not find(a.tree(), "dlg"), out(a, "dlg"))
    check("dialog.focus-returns", "dlg-open" in focused(a), focused(a))
    click(a, "dlg-open")
    key("Escape")
    check("dialog.escape-cancels", out(a, "dlg") == "cancel" and not find(a.tree(), "dlg") and out(a, "cancels") == "1", [out(a, "dlg"), out(a, "cancels")])


def caret_checks(a):
    """The text caret (kit/docs/caret.md), read from pictures of a focused field over time: its
    width, its round ends and full-line height, solid while typing, and the cycle after the last
    key, opacity with fades in held steps. Each picture is compared with what the cycle allows
    in the window it was taken in, so a slow machine loosens the check instead of failing it."""
    import caret as C
    k = C.tokens()
    shots = os.path.join(KIT, "tests", "results", "caret")
    os.makedirs(shots, exist_ok=True)
    for old in os.listdir(shots):
        if old.startswith("field-"):
            os.remove(os.path.join(shots, old))
    count = [0]

    def shot(keep=True):
        # The pictures taken while typing are kept (tests/results/caret); the cycle's are read
        # and removed, about a thousand of them, and their opacities kept in samples.json.
        count[0] += 1
        p = os.path.join(shots, f"field-{count[0]:04}.png")
        t0 = time.monotonic()
        a.inspect.call("snapshot", path=p, id="field")
        t1, rows = time.monotonic(), C.read_png(p)[2]
        if not keep:
            os.remove(p)
        return t0, t1, rows

    def send(text):
        t0 = time.monotonic()
        subprocess.run([os.path.join(KIT, "tests", "lib", "input.sh"), "type", text], check=True, timeout=10)
        return t0, time.monotonic()

    # Seconds allowed around each picture; the regular field's line box (scale.ts `line`).
    slack = 0.1
    line = float(re.search(r"regular: \{[^}]*\bline: ([\d.]+)", open(os.path.join(KIT, "packages", "components", "src", "scale.ts")).read()).group(1))
    # The caret's height: (`font`) Inter's ascender and descender at 13 pt, each rounded to a
    # whole point (13 + 3; its place against the baseline is caret_height.py's); else a share of
    # the line box, or (`1.21em`) of the 13 pt text, never more.
    if k["extent"] == "font":
        tall = round(0.96875 * 13) + round(0.2412 * 13)
    else:
        tall = min(line, 13 * k["extent-em"]) if "extent-em" in k else line * k["extent"]
    click(a, "field")
    key("End")
    # Typing: solid in every picture taken less than fade-in + on after a key. The last key is a
    # space, so no glyph shares the caret's columns afterwards.
    typing, ink, bg, cols, last = [], None, None, [], None
    keys = list("caret ")
    for ch in keys:
        ks, ke = send(ch)
        time.sleep(0.12)
        t0, t1, rows = shot()
        bg = rows[len(rows) // 2][len(rows[0]) - 12]
        found = C.find_caret(rows, bg, int(tall) - 3, int(tall) + 3)
        if found:
            cols, last = found, rows
            mid = (C.column_span(rows, cols[0], bg)[0] + C.column_span(rows, cols[0], bg)[1]) // 2
            ink = ink or max((rows[mid][x] for x in cols), key=lambda p: max(abs(p[i] - bg[i]) for i in range(3)))
        typing.append((round(t1 - ks, 3), bool(found)))
    early = [s for s in typing if s[0] < k["fade-in"] + k["on"] - slack]
    check("caret.solid-while-typing", early and all(found for _, found in early), typing)
    if not cols or ink is None:
        check("caret.found", False, "no caret in the field's picture")
        return
    # The shape, from the last picture taken while typing (solid then).
    rows = last
    span = C.column_span(rows, cols[0], bg)
    mid = (span[0] + span[1]) // 2
    around = range(max(cols[0] - 2, 0), min(cols[-1] + 3, len(rows[0])))
    width = sum(C.coverage(rows[mid][x], bg, ink) for x in around)
    check("caret.width", abs(width - k["width"]) <= 0.3, {"columns": cols, "drawn width": round(width, 2), "token": k["width"]})
    height = span[1] - span[0] + 1
    check("caret.height", abs(height - tall) <= 1.5, {"height": height, "expected": round(tall, 2), "line": line})
    ends = [sum(C.coverage(rows[y][x], bg, ink) for x in around) for y in span]
    check("caret.round-ends", all(e < width - 0.15 for e in ends), {"ends": [round(e, 2) for e in ends], "middle": round(width, 2)})
    # The cycle after the last key, sampled for three seconds.
    samples, wrong, between = [], [], 0
    ys = range(span[0] + 3, span[1] - 2)
    while time.monotonic() - ke < 3.0:
        t0, t1, rows = shot(keep=False)
        seen = sum(C.coverage(rows[y][x], bg, ink) for y in ys for x in around) / (len(ys) * width)
        lo, hi = t0 - ke - slack, t1 - ks + slack
        allowed = C.possible(lo, hi, k)
        samples.append((round(t0 - ke, 3), round(seen, 2)))
        if min(abs(seen - v) for v in allowed) > 0.08:
            wrong.append({"at": round(t0 - ke, 3), "seen": round(seen, 2), "allowed": sorted(allowed)})
        if 0.15 < seen < 0.85:
            between += 1
    with open(os.path.join(shots, "samples.json"), "w") as f:
        json.dump({"after_last_key": samples}, f)
    # Where the opacity changed, for reading the cycle as drawn.
    changes = [s for i, s in enumerate(samples) if i == 0 or abs(s[1] - samples[i - 1][1]) > 0.1]
    check("caret.follows-cycle", samples and not wrong, wrong[:3] or changes[:14])
    check("caret.fades", between >= 1, {"pictures": len(samples), "between": between})
    hidden = [s for s in samples if s[1] < 0.05]
    check("caret.hides", bool(hidden), hidden[:3])
    # What the blink costs with nothing else happening: one frame for each change of opacity, the
    # steps of the two fades, and none for a wake that would draw the same frame again (T520).
    # Five whole cycles, so that a frame more or less at either end does not count.
    period = k["on"] + k["fade-out"] + k["off"] + k["fade-in"]
    f0, t0 = a.inspect.frames(), time.monotonic()
    time.sleep(5 * period)
    f1, t1 = a.inspect.frames(), time.monotonic()
    drawn = (f1 - f0) * period / (t1 - t0)
    check("caret.frames-a-cycle", abs(drawn - 2 * k["fade-steps"]) <= 0.5,
          {"a cycle": round(drawn, 2), "frames": f1 - f0, "seconds": round(t1 - t0, 3)})


def slider_checks(a):
    # "slider": 0 to 100 in steps of 1, 218 pt wide with an 18 pt knob, so 200 pt of travel and
    # 2 pt a step; it starts at 50. "ticks": 0 to 4, five ticks, the knob stops only at them.
    kn = node(a, "slider-knob")
    check("slider.a11y", kn.get("role") == "slider" and kn.get("label") == "Volume" and kn.get("value") == "50%",
          [kn.get("role"), kn.get("label"), kn.get("value")])
    o = window_rect(a.p.pid)
    kb = kn["bounds"]
    start = o["x"] + kb[0] - 0.5 * 200          # the slider's start edge (value 50, half the travel)
    cy = int(o["y"] + kb[1] + kb[3] / 2)
    at = lambda v: int(round(start + 9 + v * 2))  # the pointer over value v
    # A press on the track moves the knob there at once.
    pointer("move", at(80), cy)
    pointer("click")
    time.sleep(0.3)
    check("slider.track-press-jumps", out(a, "slider") == "80", out(a, "slider"))
    # A press on the knob, off its centre, grabs it there: no jump, then it follows.
    pointer("move", at(80) + 4, cy)
    pointer("down")
    time.sleep(0.2)
    check("slider.knob-grab-no-jump", out(a, "slider") == "80", out(a, "slider"))
    pointer("move", at(60) + 4, cy)
    time.sleep(0.2)
    check("slider.drag-follows", out(a, "slider") == "60", out(a, "slider"))
    pointer("move", at(60) + 4, cy + 80)   # leaving the control vertically keeps the drag
    time.sleep(0.2)
    ends = out(a, "slider-end")
    pointer("up")
    time.sleep(0.3)
    check("slider.release-ends", out(a, "slider") == "60" and out(a, "slider-end") == str(int(ends) + 1), [out(a, "slider"), ends, out(a, "slider-end")])
    # Escape during a drag gives the value back.
    pointer("move", at(60), cy)
    pointer("down")
    pointer("move", at(20), cy)
    time.sleep(0.2)
    moved = out(a, "slider")
    key("Escape")
    pointer("up")
    time.sleep(0.3)
    check("slider.escape-restores", moved == "20" and out(a, "slider") == "60", [moved, out(a, "slider")])
    # Keyboard: arrows one step, Page keys ten, Home and End to the ends.
    a.action("slider-knob", "focus")
    time.sleep(0.2)
    seen = []
    for k, want in (("Right", "61"), ("Left", "60"), ("Up", "61"), ("Down", "60"), ("Page_Up", "70"), ("Page_Down", "60"), ("End", "100"), ("Right", "100"), ("Home", "0"), ("Left", "0")):
        key(k)
        seen.append((k, out(a, "slider"), want))
    check("slider.keys", all(s == w for _, s, w in seen), seen)
    check("slider.a11y-value-follows", node(a, "slider-knob").get("value") == "0%", node(a, "slider-knob").get("value"))
    # Ticks only: a key moves one tick; the pointer snaps to the nearest tick.
    a.action("ticks-knob", "focus")
    time.sleep(0.2)
    key("Right")
    r1 = out(a, "ticks")
    key("Page_Up")
    r2 = out(a, "ticks")
    tb = node(a, "ticks-knob")["bounds"]
    tstart = o["x"] + tb[0] - 1.0 * 200       # now at 4 of 4: the whole travel
    pointer("move", int(tstart + 9 + 0.3 * 200), cy)   # 30% of the way: nearest tick is 1 (25%)
    pointer("click")
    time.sleep(0.3)
    check("slider.ticks", r1 == "3" and r2 == "4" and out(a, "ticks") == "1", [r1, r2, out(a, "ticks")])
    # Disabled: no focus, no change, reported disabled.
    d = node(a, "slider-off-knob")
    click(a, "slider-off-knob")
    check("slider.disabled", "disabled" in (d.get("states") or []) and "slider-off-knob" not in focused(a), [d.get("states"), focused(a)])


def follow_slider_checks(a):
    """A slider's knob is a Draggable (T135, docs/drags.md). Its app answering each change 40 ms
    late: in every frame the knob is where the pointer was when the frame began, and the fill ends
    at the knob's center in the same frame; the release ends where the app put it, with no frame
    going back; Escape gives the value and the place back; a press on the track has the knob and
    the fill at the pointer before the app has answered it."""
    o = window_rect(a.p.pid)
    root, kb = bounds(a, "fs"), bounds(a, "fs-knob")
    # 0 to 100, 218 pt wide, an 18 pt knob: 200 pt of travel, 2 pt a unit; it starts at 50.
    x0, y0 = int(o["x"] + kb[0] + kb[2] / 2), int(o["y"] + kb[1] + kb[3] / 2)

    def raw(*c):
        send_input(" ".join(str(x) for x in c) + "\n")

    def frames():
        return [(f["at"], f["nodes"]["fs-knob"]["rect"], (f["nodes"].get("fs-fill") or {}).get("rect"))
                for f in a.inspect.call("lists", record=False).get("drawn", []) if "fs-knob" in f.get("nodes", {})]
    pointer("move", x0, y0)
    raw("down")
    time.sleep(0.15)
    a.inspect.call("lists", record=True)
    for i in range(1, 21):
        raw("move", x0 + 3 * i, y0)
        time.sleep(1 / 60)
    time.sleep(0.15)
    fr = frames()
    rec = a.inspect.call("drags")
    moves = [m for m in rec.get("inputs", []) if m.get("phase") == "move"][-20:]
    handled = [(m["input"] + m["ui"], 3 * (k + 1)) for k, m in enumerate(moves)]
    behind, apart = [], []
    for at, k, f in fr:
        due = [t for (w, t) in handled if w < at - 5]
        if due and k[0] - kb[0] < due[-1] - 0.01:
            behind.append([round(k[0] - kb[0], 1), due[-1]])
        # The fill runs from the knob's center at value 0 (root + 9) to the knob's center.
        if f and abs((f[0] + f[2]) - (k[0] + k[2] / 2)) > 0.51:
            apart.append([round(f[0] + f[2], 1), round(k[0] + k[2] / 2, 1)])
    check("follow-slider.first-frame", len(moves) == 20 and len(fr) > 5 and not behind, [len(moves), len(fr), behind[:6]])
    check("follow-slider.knob-and-fill", len(fr) > 5 and not apart, [len(fr), apart[:6]])
    a.inspect.call("lists", record=True)
    ends = out(a, "fs-end")
    raw("up")
    time.sleep(0.5)
    fr = frames()
    xs = [k[0] for _, k, _ in fr]
    back = [(p, q) for p, q in zip(xs, xs[1:]) if q < p - 0.01]
    kb2 = bounds(a, "fs-knob")
    check("follow-slider.release", out(a, "fs") == "80" and out(a, "fs-end") == str(int(ends) + 1) and abs(kb2[0] - (kb[0] + 60)) < 0.51 and not back,
          [out(a, "fs"), ends, out(a, "fs-end"), kb[0], kb2[0], back[:4]])
    # Escape gives the value back, and the knob to its place.
    x1 = int(o["x"] + kb2[0] + kb2[2] / 2)
    pointer("move", x1, y0)
    raw("down")
    for i in range(1, 11):
        raw("move", x1 - 6 * i, y0)
        time.sleep(1 / 60)
    time.sleep(0.3)
    moved = out(a, "fs")
    key("Escape")
    raw("up")
    time.sleep(0.5)
    kb3 = bounds(a, "fs-knob")
    check("follow-slider.cancel", moved == "50" and out(a, "fs") == "80" and abs(kb3[0] - kb2[0]) < 0.51, [moved, out(a, "fs"), kb2[0], kb3[0]])
    # A press on the track, 100 pt before the knob: every frame begun after the press was handled
    # has the knob centered on the pointer and the fill ending there, those drawn before the app's
    # answer (40 ms and more later) included.
    pointer("move", x1 - 100, y0)
    a.inspect.call("lists", record=True)
    raw("down")
    time.sleep(0.4)
    fr = frames()
    press = [m for m in a.inspect.call("drags").get("inputs", []) if m.get("phase") == "down"][-1]
    pressed = press["input"] + press["ui"]
    raw("up")
    time.sleep(0.3)
    want = kb3[0] - 100
    due = [(at, k, f) for at, k, f in fr if at - 5 > pressed]
    off = [[round(at - pressed, 1), round(k[0] - want, 2), f and round(f[0] + f[2] - k[0] - k[2] / 2, 2)] for at, k, f in due
           if abs(k[0] - want) > 0.51 or not f or abs((f[0] + f[2]) - (k[0] + k[2] / 2)) > 0.51]
    early = [at for at, _, _ in fr if pressed < at < pressed + 40]
    check("follow-slider.press-on-track", bool(early) and not off and out(a, "fs") == "30",
          {"frames": len(fr), "before the answer": len(early), "off": off[:6], "value": out(a, "fs")})
    # The knob's center at value 0 (the root, which the tree does not hold, plus 9): at the start it
    # stood at 50, 100 pt on.
    glide_slider_checks(a, frames, raw, o, kb[0] + kb[2] / 2 - 100)


def glide_slider_checks(a, frames, raw, o, zero):
    """A value changed by the app (here by the knob's keys, which the app answers as it does a
    volume key) glides there on the motion of a changed state (T2763): in every frame the fill ends
    at the knob's center, a run of changes never turns back and ends on the last one, reduced motion
    lands at once, a drag given back jumps, and a press while it glides takes the knob at once."""
    a.action("fs-knob", "focus")
    time.sleep(0.4)

    def recorded(act, wait=0.6):
        a.inspect.call("lists", record=True)
        act()
        time.sleep(wait)
        fr = frames()
        centers = [round(k[0] + k[2] / 2, 2) for _, k, _ in fr]
        apart = [[round(f[0] + f[2], 2), round(k[0] + k[2] / 2, 2)] for _, k, f in fr
                 if not f or abs((f[0] + f[2]) - (k[0] + k[2] / 2)) > 0.51]
        return centers, apart

    def between(xs, end):
        """The places drawn on the way, neither where it was nor where it ends."""
        return sorted({x for x in xs if abs(x - xs[0]) > 0.5 and abs(x - end) > 0.5})

    def at_value(v):
        kb = bounds(a, "fs-knob")
        return abs(kb[0] + kb[2] / 2 - (zero + 2 * v)) < 0.51

    # 30 to 40, 20 pt of travel.
    xs, apart = recorded(lambda: key("Page_Up"))
    end = bounds(a, "fs-knob")[0] + 9
    said = [out(a, "fs"), node(a, "fs-knob").get("value")]
    # A jump draws the two ends and nothing between, however many frames there are.
    check("follow-slider.glide", len(between(xs, end)) >= 2 and xs == sorted(xs) and abs(xs[-1] - end) < 0.51 and at_value(40) and said == ["40", "40%"],
          {"said": said, "centers": xs})
    check("follow-slider.glide-fill", not apart, apart[:6])

    # A held key: 15 steps of 1, one every 30 ms.
    def held():
        for _ in range(15):
            key("Right")
            time.sleep(0.03)
    xs, apart = recorded(held)
    end = bounds(a, "fs-knob")[0] + 9
    check("follow-slider.glide-many", len(xs) > 4 and xs == sorted(xs) and abs(xs[-1] - end) < 0.51 and at_value(55) and out(a, "fs") == "55" and not apart,
          {"value": out(a, "fs"), "centers": xs, "apart": apart[:6]})

    a.inspect.call("reduced_motion", on=True)
    time.sleep(0.2)
    xs, apart = recorded(lambda: key("Page_Down"))
    end = bounds(a, "fs-knob")[0] + 9
    check("follow-slider.glide-reduced", not between(xs, end) and at_value(45) and not apart, {"centers": xs, "apart": apart[:6]})
    a.inspect.call("reduced_motion", on=None)
    time.sleep(0.2)

    # Held at 45, dragged 60 pt on, then Escape: it is given back with no glide.
    kb = bounds(a, "fs-knob")
    x, y = int(o["x"] + kb[0] + kb[2] / 2), int(o["y"] + kb[1] + kb[3] / 2)
    pointer("move", x, y)
    raw("down")
    raw("move", x + 60, y)
    time.sleep(0.4)

    def cancel():
        key("Escape")
        raw("up")
    xs, apart = recorded(cancel)
    end = bounds(a, "fs-knob")[0] + 9
    check("follow-slider.cancel-jumps", not between(xs, end) and at_value(45) and not apart, {"centers": xs, "apart": apart[:6]})

    # A press on the track 60 pt before the knob's place, while it glides from 45 to 55: from the
    # press on, the knob is at the pointer.
    pointer("move", x - 60, y)
    a.inspect.call("lists", record=True)
    key("Page_Up")
    time.sleep(0.06)
    raw("down")
    time.sleep(0.4)
    fr = frames()
    press = [m for m in a.inspect.call("drags").get("inputs", []) if m.get("phase") == "down"][-1]
    pressed = press["input"] + press["ui"]
    # It was on its way when the press came.
    gliding = [round(k[0] + k[2] / 2, 2) for at, k, _ in fr
               if at <= pressed and zero + 90.5 < k[0] + k[2] / 2 < zero + 109.5]
    want = x - 60 - o["x"] - 9
    off = [[round(at - pressed, 1), round(k[0] - want, 2)] for at, k, f in fr
           if at - 5 > pressed and (abs(k[0] - want) > 0.51 or not f or abs((f[0] + f[2]) - (k[0] + k[2] / 2)) > 0.51)]
    check("follow-slider.press-mid-glide", bool(gliding) and not off and out(a, "fs") == "15",
          {"on the way": gliding[:4], "off": off[:6], "value": out(a, "fs"),
           "frames": [[round(at - pressed, 1), round(k[0] + k[2] / 2 - zero, 1)] for at, k, _ in fr][:12]})
    raw("up")
    time.sleep(0.3)


def submenu_checks(a):
    """Submenus: the open delay, closing on another item, the safe triangle, the keys, the edge."""
    o = window_rect(a.p.pid)
    sub = "arr-menu-align-menu"
    def at(id):
        b = bounds(a, id)
        return (o["x"] + b[0], o["y"] + b[1], b[2], b[3]) if b else None
    def present():
        return bool(find(a.tree(), sub))
    click(a, "arr")
    check("submenu.a11y", node(a, "arr-menu-align").get("role") == "menuitem" and "collapsed" in json.dumps(node(a, "arr-menu-align").get("states", [])),
          [node(a, "arr-menu-align").get("role"), node(a, "arr-menu-align").get("states")])
    # The pointer onto Align: the submenu opens 200 ms later, not before.
    x, y, w, h = at("arr-menu-align")
    pointer("move", int(x + 30), int(y + h / 2))
    time.sleep(0.08)
    early = present()
    time.sleep(0.35)
    check("submenu.opens-after-delay", not early and present() and "expanded" in node(a, "arr-menu-align").get("states", []), [early, present()])
    # Its first row lines up with its item; it lies SUBMENU_GAP from the menu's end edge (over it).
    mb, sb, ab, fb = bounds(a, "arr-menu"), bounds(a, sub), bounds(a, "arr-menu-align"), bounds(a, "arr-menu-align-menu-start")
    check("submenu.placement", mb and sb and ab and fb and abs(sb[0] - (mb[0] + mb[2] + SUBMENU_GAP)) < 0.6 and abs(fb[1] - ab[1]) < 0.6, [mb, sb, ab, fb])
    # Straight down to Distribute (away from the submenu): Align's closes at once.
    dx, dy, dw, dh = at("arr-menu-distribute")
    pointer("move", int(x + 30), int(dy + dh / 2))
    time.sleep(0.12)
    check("submenu.other-item-closes", not present(), present())
    time.sleep(0.35)
    check("submenu.other-opens", bool(find(a.tree(), "arr-menu-distribute-menu")), bool(find(a.tree(), "arr-menu-distribute-menu")))
    # Back on Align, then diagonally toward its lower items across Distribute: it stays open,
    # and a press in it chooses.
    pointer("move", int(x + w - 30), int(y + h / 2))
    time.sleep(0.45)
    sx, sy, sw, sh = at(sub)
    tx, ty = sx + 30, sy + sh - 20
    ax, ay = x + w - 30, y + h / 2
    for i in range(1, 11):
        f = i / 10
        pointer("move", int(ax + (tx - ax) * f), int(ay + (ty - ay) * f))
        time.sleep(0.02)
    time.sleep(0.1)
    stayed = present()
    pointer("click")
    time.sleep(0.25)
    check("submenu.safe-triangle", stayed and out(a, "arr") == "bottom", [stayed, out(a, "arr")])
    # Stopping inside the triangle over Distribute: Distribute takes over after 450 ms.
    click(a, "arr")
    pointer("move", int(x + w - 30), int(y + h / 2))
    time.sleep(0.45)
    sx, sy, sw, sh = at(sub)
    mx, my = ax + 12, dy + dh / 2
    for i in range(1, 5):
        f = i / 4
        pointer("move", int(ax + (mx - ax) * f), int(ay + (my - ay) * f))
        time.sleep(0.02)
    time.sleep(0.2)
    held = present()
    time.sleep(0.5)
    check("submenu.grace-then-closes", held and not present(), [held, present()])
    # Away from the submenu (down and toward the start) across Distribute: closes at once.
    pointer("move", int(x + w - 30), int(y + h / 2))
    time.sleep(0.45)
    opened = present()
    for i in range(1, 5):
        f = i / 4
        pointer("move", int(ax - 40 * f), int(ay + (dy + dh / 2 - ay) * f))
        time.sleep(0.02)
    time.sleep(0.1)
    check("submenu.away-closes", opened and not present(), [opened, present()])
    key("Escape")
    # Keys: Down to Align opens it after the delay; Right goes in at its first item; Down,
    # Return chooses; Left gives the keys back; type-ahead inside; Escape closes every level.
    click(a, "arr")
    pointer("move", 5, 5)
    key("Down")
    key("Down")
    time.sleep(0.3)
    k_open = present()
    key("Right")
    key("Down")
    key("Return")
    check("submenu.keys-in-and-choose", k_open and out(a, "arr") == "center" and not find(a.tree(), "arr-menu"), [k_open, out(a, "arr")])
    click(a, "arr")
    pointer("move", 5, 5)
    key("Down")
    key("Down")
    key("Right")
    key("Left")
    gone = not present()
    key("Down")
    key("Down")
    key("Return")
    check("submenu.left-gives-keys-back", gone and out(a, "arr") == "group", [gone, out(a, "arr")])
    click(a, "arr")
    pointer("move", 5, 5)
    key("Down")
    key("Down")
    key("Right")
    typed("e")
    key("Return")
    check("submenu.type-ahead", out(a, "arr") == "end", out(a, "arr"))
    click(a, "arr")
    pointer("move", 5, 5)
    key("Down")
    key("Down")
    key("Right")
    key("Escape")
    check("submenu.escape-closes-all", not find(a.tree(), "arr-menu"), bool(find(a.tree(), "arr-menu")))
    # At the window's end edge the submenu opens at the menu's start edge.
    click(a, "arr-edge")
    pointer("move", 5, 5)
    key("Down")
    key("Down")
    key("Right")
    mb, sb = bounds(a, "arr-edge-menu"), bounds(a, "arr-edge-menu-align-menu")
    check("submenu.flips-at-edge", mb and sb and abs((sb[0] + sb[2]) - (mb[0] - SUBMENU_GAP)) < 0.6, [mb, sb])
    key("Escape")


def sidebar_checks(a):
    """The sidebar (src/sidebar.tsx): selection, keys, disclosure, actions, accessibility."""
    states = lambda id: node(a, id).get("states") or []
    sb, home = node(a, "sb"), node(a, "sb-home")
    check("sidebar.a11y", sb.get("role") == "tree" and sb.get("label") == "Places" and home.get("role") == "treeitem"
          and home.get("label") == "Home" and "selected" in states("sb-home") and "selected" not in states("sb-inbox"),
          [sb.get("role"), sb.get("label"), home.get("role"), home.get("label"), states("sb-home"), states("sb-inbox")])
    # Expanded is three-valued: a collapsed row reports collapsed, a leaf neither.
    check("sidebar.collapsed-and-leaf", "collapsed" in states("sb-docs") and not {"collapsed", "expanded"} & set(states("sb-home")),
          [states("sb-docs"), states("sb-home")])
    heads = [n.get("label") for n in walk(a.tree()) if n.get("role") == "heading"]
    check("sidebar.headers", "Favorites" in heads and "Mailboxes" in heads, heads)
    click(a, "sb-inbox")
    check("sidebar.click-selects", out(a, "sb") == "inbox" and "selected" in states("sb-inbox") and "sb" in focused(a), [out(a, "sb"), focused(a)])
    seen = []
    for k, want in [("Down", "starred"), ("Up", "inbox"), ("Home", "home"), ("End", "trash"), ("Up", "starred"), ("Up", "inbox")]:
        key(k)
        seen.append((k, out(a, "sb"), want))
    check("sidebar.keys-skip-disabled", all(s == w for _, s, w in seen), seen)
    typed("ho")
    check("sidebar.type-select", out(a, "sb") == "home", out(a, "sb"))
    # The More button shows on the selected row only.
    check("sidebar.actions-on-selected", bool(find(a.tree(), "sb-home-more")) and not find(a.tree(), "sb-inbox-more"),
          [bool(find(a.tree(), "sb-home-more")), bool(find(a.tree(), "sb-inbox-more"))])
    click(a, "sb-home-more")
    check("sidebar.action", out(a, "act") == "home:more" and out(a, "sb") == "home", [out(a, "act"), out(a, "sb")])
    # One action that several rows offer is named for each (T2038), and two rows under one label are told
    # apart, with their disclosure buttons, by what their badges say (T2046). Read in the order of the rows.
    names = lambda: [(n.get("id"), n.get("label")) for n in walk(node(a, "disks")) if n.get("role") in ("treeitem", "button")]

    def disks(*ids, folded=()):
        want = []
        for i in ids:
            if i == "card":
                want += [("disks-card", "Camera Card"), ("disks-card-eject", "Eject Camera Card")]
                continue
            who = f"Atlas 7, Disk {dict(ssd=1, usb=2)[i]}"
            want += [(f"disks-{i}", who), (f"disks-{i}-disclosure", ("Expand " if i in folded else "Collapse ") + who),
                     (f"disks-{i}-eject", "Eject " + who)]
            if i not in folded:
                want.append((f"disks-{i}-media", "Media"))
        return want

    check("sidebar.row-names", names() == disks("ssd", "usb", "card"), names())
    click(a, "disks-reverse")
    check("sidebar.row-names-reordered", names() == disks("card", "usb", "ssd"), names())
    click(a, "disks-remove")
    check("sidebar.row-names-after-removal", names() == disks("usb", "ssd"), names())
    second = [i for i, label in names() if label == "Eject Atlas 7, Disk 2"]
    if second:
        click(a, second[0])
    check("sidebar.named-action-presses-its-row", out(a, "eject") == "usb:eject", [second, out(a, "eject")])
    second = [i for i, label in names() if label == "Collapse Atlas 7, Disk 2"]
    if second:
        click(a, second[0])
    check("sidebar.named-disclosure-folds-its-row", names() == disks("usb", "ssd", folded=("usb",)), [second, names()])
    click(a, "disks-remove")
    check("sidebar.row-names-after-another-removal", names() == disks("ssd"), names())
    # Disclosure: the chevron expands without selecting.
    click(a, "sb-docs-disclosure")
    check("sidebar.chevron-expands", out(a, "open") == "docs" and out(a, "sb") == "home" and bool(find(a.tree(), "sb-reports"))
          and "expanded" in states("sb-docs"), [out(a, "open"), out(a, "sb"), states("sb-docs")])
    click(a, "sb-docs-disclosure")
    check("sidebar.chevron-collapses", out(a, "open") == "" and not find(a.tree(), "sb-reports"), out(a, "open"))
    # The end direction expands, then enters; the start direction goes to the parent, then collapses.
    click(a, "sb-docs")
    seen = []
    for k in ["Right", "Right", "Left", "Left"]:
        key(k)
        seen.append((k, out(a, "sb"), out(a, "open")))
    check("sidebar.right-left", seen == [("Right", "docs", "docs"), ("Right", "reports", "docs"), ("Left", "docs", "docs"), ("Left", "docs", "")], seen)
    # Collapsing a row moves the selection out of it.
    key("Right")
    click(a, "sb-letters")
    click(a, "sb-docs-disclosure")
    check("sidebar.collapse-takes-selection", out(a, "sb") == "docs" and out(a, "open") == "", [out(a, "sb"), out(a, "open")])
    # A long sidebar keeps the selection in view.
    click(a, "long-n0")
    key("End")
    for _ in range(10):
        if bounds(a, "long-n1999"):
            break
        time.sleep(0.15)
    lb, rb = bounds(a, "long-list"), bounds(a, "long-n1999")
    end_ok = out(a, "long") == "n1999" and lb and rb and rb[1] >= lb[1] - 0.5 and rb[1] + rb[3] <= lb[1] + lb[3] + 0.5
    check("sidebar.end-scrolls-into-view", end_ok, [out(a, "long"), lb, rb])
    key("Home")
    lb, rb = bounds(a, "long-list"), bounds(a, "long-n0")
    check("sidebar.home-scrolls-into-view", out(a, "long") == "n0" and lb and rb and rb[1] >= lb[1] - 0.5, [out(a, "long"), lb, rb])


def toolbar_checks(a):
    """The toolbar and the search field (src/toolbar.tsx, src/searchField.tsx)."""
    tb, find_ = node(a, "tb"), node(a, "find")
    heads = [n.get("label") for n in walk(node(a, "tb")) if n.get("role") == "heading"]
    check("toolbar.a11y", tb.get("role") == "toolbar" and tb.get("label") == "Files" and find_.get("role") == "textbox"
          and find_.get("label") == "Search" and "Files" in heads, [tb.get("role"), tb.get("label"), find_.get("role"), find_.get("label"), heads])
    click(a, "tb-sidebar")
    check("toolbar.button", out(a, "toggles") == "1", out(a, "toggles"))
    check("search.no-clear-when-empty", not find(a.tree(), "find-clear"), bool(find(a.tree(), "find-clear")))
    click(a, "find")
    typed("report")
    wait_for(lambda: out(a, "q") == "report" and find(a.tree(), "find-clear"))
    check("search.typing", out(a, "q") == "report" and bool(find(a.tree(), "find-clear")), [out(a, "q"), bool(find(a.tree(), "find-clear"))])
    key("Return")
    check("search.return-submits", out(a, "found") == "report", out(a, "found"))
    key("Escape")
    check("search.escape-clears", out(a, "q") == "" and not find(a.tree(), "find-clear"), out(a, "q"))
    # The field keeps the focus after Escape: typing goes on landing in it.
    typed("ab")
    check("search.keeps-focus", out(a, "q") == "ab" and "find" in focused(a), [out(a, "q"), focused(a)])
    click(a, "find-clear")
    check("search.clear-button", out(a, "q") == "", out(a, "q"))


def joined_checks(a):
    """Joined buttons (src/button.tsx, JoinedButtons; T126): one shape, a separator between
    members only, each member its own button and Tab stop, its press filling its own part only,
    the first and last clipped to the shape's corners."""
    states = lambda id: node(a, id).get("states") or []
    jb = node(a, "jb")
    kids = [n.get("id") for n in walk(jb) if n.get("role") == "button"]
    check("joined.a11y", jb.get("role") == "group" and jb.get("label") == "History" and kids == ["jb-0", "jb-1", "jb-2"]
          and "disabled" in states("jb-2"), [jb.get("role"), jb.get("label"), kids, states("jb-2")])
    # Keyboard: each enabled member is a stop, in order; the disabled one is skipped.
    a.action("tb-sidebar", "focus")
    seen = []
    for _ in range(3):
        key("Tab")
        seen.append(focused(a))
    check("joined.tab-stops", seen[0] == ["jb-0"] and seen[1] == ["jb-1"] and "jb-2" not in seen[2] and seen[2], seen)
    # Each member presses on its own.
    out_before = out(a, "joined") or ""
    click(a, "jc-1")
    click(a, "jb-1")
    check("joined.press-each", (out(a, "joined") or "")[len(out_before):] == "1f", out(a, "joined"))
    # Geometry: members abut a 1 pt separator column, as tall as the shape.
    for g, n in (("jb", 3), ("jc", 3)):
        sh, ms = bounds(a, g), [bounds(a, f"{g}-{i}") for i in range(n)]
        gaps = [round(ms[i + 1][0] - (ms[i][0] + ms[i][2]), 3) for i in range(n - 1)]
        # Within a device pixel's snapping (text members are a fractional width).
        check(f"joined.{g}.layout", all(abs(x - 1) <= 0.15 for x in gaps) and abs(ms[0][0] - sh[0]) < 0.01 and abs(ms[-1][0] + ms[-1][2] - sh[0] - sh[2]) <= 0.15
              and all(abs(m[3] - sh[3]) < 0.01 and abs(m[1] - sh[1]) < 0.01 for m in ms), {"shape": sh, "members": ms, "gaps": gaps})
    # Pictures (the window's own rendering): the separators, and a held press on the first member.
    from PIL import Image
    d = tempfile.mkdtemp(prefix="kit-joined-")
    sh = bounds(a, "jb")
    r = [int(sh[0]) - 3, int(sh[1]) - 3, int(sh[2]) + 7, int(sh[3]) + 6]
    o = window_rect(a.p.pid)
    pointer("move", o["x"] + 5, o["y"] + o["height"] - 5)
    time.sleep(0.2)
    rest_p, down_p = os.path.join(d, "rest.png"), os.path.join(d, "down.png")
    a.inspect.call("snapshot", path=rest_p, rect=r)
    m0 = bounds(a, "jb-0")
    x, y = o["x"] + m0[0] + m0[2] / 2, o["y"] + m0[1] + m0[3] / 2
    pointer("move", int(x), int(y))
    pointer("down")
    time.sleep(0.25)
    a.inspect.idle(5)
    a.inspect.call("snapshot", path=down_p, rect=r)
    pointer("move", int(x), int(y) + 200)
    time.sleep(0.1)
    pointer("up")
    time.sleep(0.3)
    rest, down = Image.open(rest_p).convert("RGB"), Image.open(down_p).convert("RGB")
    sx = rest.width / r[2]
    px = lambda im, X, Y: im.getpixel((min(im.width - 1, int((X - r[0]) * sx)), min(im.height - 1, int((Y - r[1]) * sx))))
    diff = lambda c, e: max(abs(c[i] - e[i]) for i in range(3))
    mid = sh[1] + sh[3] / 2
    ms = [bounds(a, f"jb-{i}") for i in range(3)]
    fill = px(rest, ms[1][0] + 2, sh[1] + 2)
    seps = [px(rest, ms[i][0] + ms[i][2] + 0.5, mid) for i in range(2)]
    ends = [px(rest, sh[0] + 3, mid), px(rest, sh[0] + sh[2] - 3, mid)]
    tips = [px(rest, ms[i][0] + ms[i][2] + 0.5, sh[1] + 2) for i in range(2)]
    check("joined.separators-between-members-only", all(diff(c, fill) >= 12 for c in seps) and all(diff(c, fill) <= 2 for c in ends + tips),
          {"fill": fill, "separators": seps, "ends of the shape": ends, "separator column near the top": tips})
    inside = [px(down, m0[0] + 1.5, mid), px(down, m0[0] + m0[2] - 1.5, mid), px(down, m0[0] + m0[2] / 2, sh[1] + 0.5), px(down, m0[0] + m0[2] / 2, sh[1] + sh[3] - 0.5)]
    pressed_in = [diff(c, px(rest, X, Y)) for c, (X, Y) in zip(inside, [(m0[0] + 1.5, mid), (m0[0] + m0[2] - 1.5, mid), (m0[0] + m0[2] / 2, sh[1] + 0.5), (m0[0] + m0[2] / 2, sh[1] + sh[3] - 0.5)])]
    others = [diff(px(down, X, Y), px(rest, X, Y)) for X, Y in ((ms[1][0] + 1.5, mid), (ms[1][0] + ms[1][2] / 2, sh[1] + 0.5))]
    # The pressed fill covers the separator's column beside it (T157), at the pressed fill's level.
    column = diff(px(down, ms[0][0] + ms[0][2] + 0.5, sh[1] + 2), px(down, m0[0] + m0[2] - 1.5, sh[1] + 2))
    corner, bg = px(down, sh[0] + 0.5, sh[1] + 0.5), px(rest, sh[0] - 2, sh[1] + 0.5)
    check("joined.press-clipped-to-its-part", all(v >= 4 for v in pressed_in) and all(v <= 1 for v in others) and column <= 2 and diff(corner, bg) <= 3,
          {"pressed, by each edge": pressed_in, "neighbour": others, "separator column against the pressed fill": column, "outer corner pixel": corner, "background": bg})


def joined_separator_checks(a):
    """T157 (src/button.tsx, JoinedButtons): a separator is not drawn beside a member that is
    pressed (pointer or Space held) or on (a toggle on, a popup open), so a middle member loses
    both and an end member its one; where two members that are on meet, the column takes their
    fill; hidden by ink, so no member or separator moves. Counted on the window's own pixels, in
    light and dark: a separator is drawn where its column at the shape's middle differs from the
    same column near the top (the separator is half the shape's height; a member's fill and its
    ring are the same at both rows). The members' boxes are compared with their boxes at rest."""
    d = tempfile.mkdtemp(prefix="kit-joined-seps-")
    o = window_rect(a.p.pid)
    diff = lambda c, e: max(abs(c[i] - e[i]) for i in range(3))
    # The members' boxes (the separators are not in the accessibility tree: role none).
    boxes = lambda g: [bounds(a, f"{g}-{i}") for i in range(3)]

    def park():
        pointer("move", o["x"] + 5, o["y"] + o["height"] - 5)
        time.sleep(0.2)

    def seen(g, name):
        """Per separator: how far it is drawn (0 when not), and its column's colour against the
        members' fill beside it at the middle and near the top (for a continuous fill)."""
        a.inspect.idle(5)
        time.sleep(0.15)
        sh = bounds(a, g)
        r = [int(sh[0]) - 3, int(sh[1]) - 3, int(sh[2]) + 7, int(sh[3]) + 6]
        path = os.path.join(d, f"{name}.png")
        a.inspect.call("snapshot", path=path, rect=r)
        im = Image.open(path).convert("RGB")
        sx = im.width / r[2]
        px = lambda X, Y: im.getpixel((min(im.width - 1, int((X - r[0]) * sx)), min(im.height - 1, int((Y - r[1]) * sx))))
        ms = [bounds(a, f"{g}-{i}") for i in range(3)]
        mid, top = sh[1] + sh[3] / 2, sh[1] + 3.5
        out = []
        for i in range(2):
            cx = ms[i][0] + ms[i][2]
            drawn = max(diff(px(cx + dx, mid), px(cx + dx, top)) for dx in (-0.5, 0, 0.5, 1, 1.5))
            beside = px(ms[i][0] + ms[i][2] - 3, mid)
            out.append({"drawn": drawn, "column vs member before it": [diff(px(cx + 0.5, Y), beside) for Y in (mid, top)]})
        return out

    count = lambda v: sum(1 for x in v if x["drawn"] >= 6)
    clean = lambda v, hidden: all(v[i]["drawn"] <= 2 for i in hidden)

    def held(id, act):
        """Runs `act` with the pointer held on member `id`, then moves off and releases (no press)."""
        x, y = centre(a, id)
        pointer("move", int(x), int(y))
        pointer("down")
        try:
            return act()
        finally:
            pointer("move", int(x), int(y) + 200)
            time.sleep(0.1)
            pointer("up")
            time.sleep(0.2)
            park()

    # Hit targets: a press on a column, between two members, presses neither (the pressed fill's
    # edges drawn over it take no input).
    before = out(a, "joined") or ""
    for g in ("jc", "jd"):
        ms, sh = [bounds(a, f"{g}-{i}") for i in range(3)], bounds(a, g)
        for i in range(2):
            # The first whole point inside the column (members may end at a fractional point).
            pointer("move", int(o["x"]) + math.ceil(ms[i][0] + ms[i][2]), int(o["y"] + sh[1] + sh[3] / 2))
            pointer("click")
            time.sleep(0.25)
    after = (out(a, "joined") or "", "expanded" in (node(a, "jd-1").get("states") or []), bool({"checked", "pressed"} & set(node(a, "jd-0").get("states") or [])))
    check("joined.sep.column-takes-no-press", after == (before, False, False), {"before": before, "after": after})
    park()
    for dark in (False, True):
        mode = "dark" if dark else "light"
        a.inspect.call("appearance", dark=dark)
        park()
        time.sleep(0.3)
        rest = {g: boxes(g) for g in ("jc", "jd")}
        r = seen("jc", f"{mode}-rest")
        check(f"joined.sep.{mode}.rest-2", count(r) == 2, r)
        v, b = held("jc-1", lambda: (seen("jc", f"{mode}-middle-pressed"), boxes("jc")))
        check(f"joined.sep.{mode}.middle-pressed-0", count(v) == 0 and clean(v, (0, 1)) and b == rest["jc"], {"seen": v, "boxes": b, "at rest": rest["jc"]})
        v, b = held("jc-0", lambda: (seen("jc", f"{mode}-first-pressed"), boxes("jc")))
        check(f"joined.sep.{mode}.first-pressed-1-far", count(v) == 1 and clean(v, (0,)) and v[1]["drawn"] >= 6 and b == rest["jc"], {"seen": v, "boxes": b})
        v, b = held("jc-2", lambda: (seen("jc", f"{mode}-last-pressed"), boxes("jc")))
        check(f"joined.sep.{mode}.last-pressed-1-far", count(v) == 1 and clean(v, (1,)) and v[0]["drawn"] >= 6 and b == rest["jc"], {"seen": v, "boxes": b})
        # Space held on the focused middle member: the group's press, from the keyboard.
        a.action("jc-1", "focus")
        time.sleep(0.2)
        hold = subprocess.Popen(["wtype", "-P", "space", "-s", "1200", "-p", "space"])
        time.sleep(0.6)
        v, b = seen("jc", f"{mode}-middle-space"), boxes("jc")
        hold.wait(timeout=10)
        time.sleep(0.3)
        after = seen("jc", f"{mode}-after-space")
        check(f"joined.sep.{mode}.space-held-0", count(v) == 0 and clean(v, (0, 1)) and b == rest["jc"] and count(after) == 2, {"held": v, "after": after, "boxes": b})
        # On: a popup open on the middle member hides both; with the first on too, the column
        # between them takes their fill (the same colour at the middle and near the top).
        r = seen("jd", f"{mode}-jd-rest")
        click(a, "jd-1")
        park()
        v, b = seen("jd", f"{mode}-middle-open"), boxes("jd")
        open_ok = "expanded" in (node(a, "jd-1").get("states") or [])
        check(f"joined.sep.{mode}.middle-open-0", count(r) == 2 and open_ok and count(v) == 0 and clean(v, (0, 1)) and b == rest["jd"], {"rest": r, "open": v, "expanded": open_ok, "boxes": b})
        click(a, "jd-0")
        park()
        v, b = seen("jd", f"{mode}-two-on"), boxes("jd")
        check(f"joined.sep.{mode}.two-on-one-fill", count(v) == 0 and clean(v, (0, 1)) and all(x <= 2 for x in v[0]["column vs member before it"]) and b == rest["jd"],
              {"seen": v, "boxes": b})
        click(a, "jd-0")
        click(a, "jd-1")
        park()
        # One on beside one pressed: both active, so one continuous fill and no separator; the
        # pressed member's other side has nothing. Then the on member pressed itself.
        click(a, "jd-0")
        park()
        v, b = held("jd-1", lambda: (seen("jd", f"{mode}-on-beside-pressed"), boxes("jd")))
        check(f"joined.sep.{mode}.on-beside-pressed-one-fill", count(v) == 0 and clean(v, (0, 1)) and all(x <= 2 for x in v[0]["column vs member before it"]) and b == rest["jd"],
              {"seen": v, "boxes": b})
        v, b = held("jd-0", lambda: (seen("jd", f"{mode}-on-pressed"), boxes("jd")))
        # No lighter rim: the column beside it is the pressed member's own level, at the middle and
        # near the top.
        check(f"joined.sep.{mode}.on-pressed-no-rim", count(v) == 1 and clean(v, (0,)) and v[1]["drawn"] >= 6 and all(x <= 2 for x in v[0]["column vs member before it"])
              and b == rest["jd"], {"seen": v, "boxes": b})
        click(a, "jd-0")
        park()
        r = seen("jd", f"{mode}-jd-after")
        check(f"joined.sep.{mode}.off-again-2", count(r) == 2, r)
    a.inspect.call("appearance", dark=False)
    time.sleep(0.3)
    print(f"  (joined separator pictures: {d})")


def table_checks(a):
    """The table and the list (src/table.tsx, src/list.tsx, src/selection.ts): AppKit's selection
    rules with real pointer and keyboard input, sorting, keeping the cursor in view, accessibility."""
    states = lambda id: node(a, id).get("states") or []
    t, h, r0 = node(a, "t"), node(a, "t-h-name"), node(a, "t-r0")
    check("table.a11y", t.get("role") == "grid" and t.get("label") == "Files" and h.get("role") == "columnheader"
          and h.get("label") == "Name" and r0.get("role") == "row" and "multiselectable" in states("t") and "multiselectable" not in states("l"),
          [t.get("role"), t.get("label"), h.get("role"), h.get("label"), r0.get("role"), states("t"), states("l")])
    check("table.a11y-sort", "ascending" in states("t-h-name") and not {"ascending", "descending"} & set(states("t-h-size")), [states("t-h-name"), states("t-h-size")])
    cells = [n.get("role") for n in walk(r0)]
    check("table.a11y-cells", cells.count("gridcell") == 2, cells)
    click(a, "t-r1")
    check("table.click-selects", out(a, "tsel") == "r1" and "selected" in states("t-r1") and "t" in focused(a), [out(a, "tsel"), states("t-r1"), focused(a)])
    seen = []
    for k, want in [("Down", "r2"), ("shift+Down", "r2,r3"), ("shift+Down", "r2,r3,r5"), ("shift+Up", "r2,r3"), ("Up", "r2")]:
        key(k)
        seen.append((k, out(a, "tsel"), want))
    check("table.arrows-extend-from-anchor-skip-disabled", all(s == w for _, s, w in seen), seen)
    key("shift+Down")
    modclick(a, "t-r8", "ctrl")
    check("table.cmd-click-toggles", out(a, "tsel") == "r2,r3,r8", out(a, "tsel"))
    modclick(a, "t-r10", "shift")
    check("table.shift-click-range-from-anchor", out(a, "tsel") == "r2,r3,r8,r9,r10", out(a, "tsel"))
    modclick(a, "t-r9", "ctrl")
    check("table.cmd-click-toggles-off", out(a, "tsel") == "r2,r3,r8,r10", out(a, "tsel"))
    chord("ctrl", "a")
    n = len((out(a, "tsel") or "").split(","))
    check("table.select-all", n == 29 and "r4" not in (out(a, "tsel") or "").split(","), [n, out(a, "tsel")])
    click(a, "t-r6")
    typed("gr")
    check("table.type-select", out(a, "tsel") == "r7", out(a, "tsel"))
    # Space inside a name being typed is a part of it; a second later it is the window's.
    spaces = int(out(a, "space"))
    time.sleep(1.1)
    typed("grape 2")
    check("table.type-select-takes-space", out(a, "tsel") == "r27" and int(out(a, "space")) == spaces, [out(a, "tsel"), out(a, "space"), spaces])
    time.sleep(1.1)
    key("space")
    check("table.space-reaches-window", wait_for(lambda: int(out(a, "space")) == spaces + 1) and out(a, "tsel") == "r27", [out(a, "space"), spaces])
    typed("grape 7")
    key("Return")
    key("space")
    check("table.return-space-keep-selection", out(a, "tsel") == "r7", out(a, "tsel"))
    key("Home")  # "grape 2" scrolled the table down; the selection stays
    # Sorting: the app sorts; the header reports it.
    click(a, "t-h-name")
    check("table.sort-toggles", out(a, "sort") == "name:descending" and "descending" in states("t-h-name"),
          [out(a, "sort"), states("t-h-name")])
    rows = [n.get("id") for n in walk(node(a, "t-list")) if n.get("role") == "row"]
    check("table.sorted-rows", rows[:2] == ["t-r29", "t-r28"] and "selected" in states("t-r7"), [rows[:3], states("t-r7")])
    click(a, "t-h-size")
    check("table.sort-other-column", out(a, "sort") == "size:ascending" and not {"ascending", "descending"} & set(states("t-h-name"))
          and "ascending" in states("t-h-size"), [out(a, "sort"), states("t-h-name"), states("t-h-size")])
    # 10,000 rows: End, Home and the Page keys scroll and leave the selection; the arrows keep the
    # cursor's row in view. (Option-arrows are checked in test/selection.test.mjs: the test
    # session's virtual keyboard delivers Alt without its modifier.)
    click(a, "tl-r2")
    key("End")
    ok, seen = in_view(a, "tl-list", "tl-r9999")
    check("table.end-scrolls-only", out(a, "long") == "r2" and ok, [out(a, "long"), seen])
    click(a, "tl-r9998")
    key("Down")
    key("Down")
    check("table.arrow-at-end-stays", out(a, "long") == "r9999", out(a, "long"))
    key("Home")
    ok, seen = in_view(a, "tl-list", "tl-r0")
    check("table.home-scrolls-only", out(a, "long") == "r9999" and ok, [out(a, "long"), seen])
    key("Next")
    ok, seen = in_view(a, "tl-list", "tl-r12")
    check("table.page-down-scrolls-only", out(a, "long") == "r9999" and ok and not in_view(a, "tl-list", "tl-r0")[0], [out(a, "long"), seen])
    key("shift+Up")
    key("shift+Up")
    ok, seen = in_view(a, "tl-list", "tl-r9997")
    check("table.shift-arrows-reveal-cursor", out(a, "long") == "r9997,r9998,r9999" and ok, [out(a, "long"), seen])
    # The rows' inset (T523; ROW_INSET in src/table.tsx): 8 pt above the first row and below the
    # last, inside the scrolling content. End and Home show it, as does the keyboard's move to the
    # first or the last row from out of view (the list's start or end, where the smallest move that
    # shows the row would leave the inset hidden). A press in it selects nothing; a press just
    # inside the first or the last row's edge selects that row.
    inset = 8
    def gap(end):
        for _ in range(10):
            lb, rb = bounds(a, "tl-list"), bounds(a, "tl-r0" if end == "start" else "tl-r9999")
            if lb and rb:
                return round(rb[1] - lb[1] if end == "start" else lb[1] + lb[3] - rb[1] - rb[3], 2)
            time.sleep(0.15)
        return None
    def press_at(id, dy):
        b, o = bounds(a, id), window_rect(a.p.pid)
        pointer("move", int(o["x"] + b[0] + b[2] / 2), round(o["y"] + b[1] + (dy if dy >= 0 else b[3] + dy)))
        pointer("click")
        time.sleep(0.25)
    key("End")
    g = gap("end")
    check("table.inset-at-end", g is not None and abs(g - inset) <= 0.5, {"below_last_row": g, "inset": inset})
    key("Home")
    g = gap("start")
    check("table.inset-at-start", g is not None and abs(g - inset) <= 0.5, {"above_first_row": g, "inset": inset})
    click(a, "tl-r1")
    press_at("tl-list", 3)
    kept = out(a, "long")
    press_at("tl-r0", 1.5)
    check("table.inset-press-selects-nothing", kept == "r1" and out(a, "long") == "r0", [kept, out(a, "long")])
    click(a, "tl-r1")
    key("Next")
    key("Up")
    g = gap("start")
    check("table.arrow-to-first-shows-inset", out(a, "long") == "r0" and g is not None and abs(g - inset) <= 0.5, [out(a, "long"), g])
    key("End")
    click(a, "tl-r9998")
    press_at("tl-list", -3)
    kept = out(a, "long")
    press_at("tl-r9999", -1.5)
    check("table.inset-press-selects-nothing-at-end", kept == "r9998" and out(a, "long") == "r9999", [kept, out(a, "long")])
    click(a, "tl-r9998")
    key("Prior")
    key("Down")
    g = gap("end")
    check("table.arrow-to-last-shows-inset", out(a, "long") == "r9999" and g is not None and abs(g - inset) <= 0.5, [out(a, "long"), g])
    # Down held through the 10,000 rows (the key repeating): every frame drawn shows the selected
    # row whole inside the list (the selection and the scroll travel in one batch).
    key("Home")
    click(a, "tl-r0")
    r0, r1, view = bounds(a, "tl-r0"), bounds(a, "tl-r1"), bounds(a, "tl-list")
    # The rows start below the inset: row i's top in the content is the inset plus i rows.
    h, vh, top0 = r1[1] - r0[1], view[3], r0[1] - view[1]
    a.inspect.call("lists", record=True)
    # The session's keyboard does not repeat a held key: 150 presses, 20 ms apart, stand in for
    # the repeat (faster than the usual 30 a second).
    subprocess.run(["wtype", "-d", "20"] + ["-k", "Down"] * 150, check=True, timeout=30)
    a.inspect.idle(5)
    time.sleep(0.3)
    rec = a.inspect.call("lists", record=False)
    drawn, outside, rows_seen = 0, [], set()
    for f in rec["frames"]:
        lab = ((f.get("watched") or {}).get("out-long") or {}).get("label") or ""
        lst = next((l for l in f.get("lists") or [] if l.get("id") == "tl-list"), None)
        if not lst or not lab.startswith("out-long=r"):
            continue
        i = int(lab.split("=r")[1].split(",")[0])
        drawn += 1
        rows_seen.add(i)
        top, off = top0 + i * h, lst["offset"]
        if top < off - 0.5 or top + h > off + vh + 0.5:
            outside.append({"row": i, "top": top, "offset": off, "seq": f.get("seq")})
    check("table.held-down-row-always-in-view", drawn > 0 and max(rows_seen, default=0) > 40 and not outside,
          {"frames": drawn, "rows": len(rows_seen), "last": max(rows_seen, default=None), "row_h": h, "view_h": vh, "outside": outside[:5]})
    # The list: a list box of options; the keys skip the disabled one.
    l, la = node(a, "l"), node(a, "l-a")
    check("list.a11y", l.get("role") == "listbox" and l.get("label") == "Things" and la.get("role") == "option" and la.get("label") == "Alpha",
          [l.get("role"), l.get("label"), la.get("role"), la.get("label")])
    click(a, "l-b")
    key("Down")
    check("list.keys-skip-disabled", out(a, "lsel") == "d" and "selected" in states("l-d") and "selected" not in states("l-b"), [out(a, "lsel"), states("l-d")])
    modclick(a, "l-a", "shift")
    check("list.single-ignores-shift", out(a, "lsel") == "a", out(a, "lsel"))


def tables():
    """The list and the table (test/app/tables.tsx), in their own window."""
    a = App(bundle=os.path.join(HERE, "app", "dist", "tables.mjs"), size="900x620", env={"KIT_WATCH_NODES": "out-long", "KIT_WATCH_DRAWN": "t"})
    try:
        a.wait_first_frame()
        a.wait_sockets()
        a.inspect.idle(5)
        time.sleep(0.5)
        table_checks(a)
        shown = rings.shown_rows(a, "t")
        rings.no_ring_on_press(a, check, shown[1:2] + ["l-b", "t-h-name"])
        # The header's press sorted the rows again: the rows in view now.
        rings.keyboard_after_click(a, check, rings.shown_rows(a, "t")[0], "Down", "t")
        rings.ring_on_row(a, check, "t", "table")
        rings.keyboard_after_click(a, check, "l-b", "Down", "l")
        rings.ring_on_row(a, check, "l", "list")
    finally:
        a.stop()
    # No ring where the selection shows the focus (the accent look), in its own window.
    focusring.run(check)


def press_shows_inside(a):
    """A press on a checkbox's or a radio's label shows on its box or circle, on every frame drawn
    while the pointer is down, and not after (the row is the pressable, the box draws the press)."""
    o = window_rect(a.p.pid)
    for target, box in (("checkbox", "checkbox-box"), ("radios-b", "radios-b-circle")):
        b = bounds(a, target)
        x, y = o["x"] + b[0] + b[2] - 10, o["y"] + b[1] + b[3] / 2  # on the label's text
        pointer("move", int(x), int(y))
        time.sleep(0.3)
        rest = None
        a.inspect.call("lists", record=True)
        time.sleep(0.15)
        interrupted.send("down"); time.sleep(0.2); interrupted.send("up")
        time.sleep(0.4)
        r = a.inspect.call("lists", record=False)
        buttons = r.get("buttons") or []
        seen = []
        for f in r.get("drawn") or []:
            n = f["nodes"].get(box)
            if not n:
                continue
            downs = [x for x in buttons if x["at"] <= f["at"]]
            seen.append((bool(downs) and downs[-1]["down"], n.get("shown") or n["fill"], f["at"]))
        # Unchecked before the press: pressed it is fill-3 (black at 10% in light), and after the
        # release it is the checked look (the accent), not the pressed one.
        pressed = [c for p, c, _ in seen if p]
        after = [c for p, c, t in seen if not p and buttons and t > buttons[-1]["at"]]
        check(f"press.{target}-label-shows-on-box", pressed and all(c == "#0000001a" for c in pressed) and after and after[-1] != "#0000001a",
              {"pressed": pressed[:4], "after": after[-2:], "frames": len(seen)})
        # Put it back: the press toggled it.
        interrupted.send("down"); time.sleep(0.05); interrupted.send("up")
        time.sleep(0.4)


SUBMENU_GAP = -4  # a submenu's edge from its menu's (menu-entry.ts): 4 pt over it (the owner, T337)
ROW_END_PAD = 8  # a menu row's end padding: a regular control's (menuList.tsx, Row)


def row_texts(a, id):
    """The text nodes a menu row draws inside it: its shortcut if it has one (the label is the row's
    own name, not a node of its own)."""
    n = node(a, id)
    return [c.get("label") for c in walk(n) if c is not n and c.get("role") == "text"]


def row_end(a, id):
    """Where a menu row's content ends, and where it may end (the row's end edge less its padding),
    both from one source: the end column that holds a check or a chevron (`<row>-end`, no node of
    the accessibility tree) as drawn, or else the row's last text (its shortcut) in the tree.
    None for what is not found."""
    d = a.inspect.call("drawn", ids=[id, f"{id}-end"]) or {}
    row, col = d.get(id), d.get(f"{id}-end")
    if row and col:
        r, c = row["bounds"], col["bounds"]
        return c[0] + c[2], r[0] + r[2] - ROW_END_PAD
    n = node(a, id)
    b = n.get("bounds")
    ends = [c["bounds"][0] + c["bounds"][2] for c in walk(n) if c is not n and c.get("role") == "text" and c.get("bounds")]
    return (max(ends) if ends else None), (b[0] + b[2] - ROW_END_PAD if b else None)


def menus():
    """The menus in their own window (test/app/menus.tsx): one row size for every menu-like
    surface, the menu bar, the select over its trigger and at the window's edges, the submenu's
    gap and the tooltip's size."""
    a = App(bundle=os.path.join(HERE, "app", "dist", "menus.mjs"), size="720x520")
    try:
        a.wait_first_frame()
        a.wait_sockets()
        a.inspect.idle(5)
        time.sleep(0.5)
        menus_checks(a)
        trigger_keys_checks(a)
    finally:
        a.stop()


def trigger_keys_checks(a):
    """A menu's trigger in a dialog, by the keyboard (T1756): Space opens the menu with its first
    item chosen, Escape closes the menu alone, Return stays the dialog's default button's, and a
    menu that a press opened has no item chosen."""
    def on_trigger():
        return "asked" in focused(a)

    def is_open():
        return bool(find(a.tree(), "asked-menu"))

    click(a, "ask")
    for _ in range(3):
        if on_trigger():
            break
        key("Tab")
    was = focused(a)
    key("space")
    opened = is_open()
    key("Return")
    check("menu.space-chooses-the-first", opened and out(a, "asked") == "first" and not is_open() and on_trigger(),
          {"focused": was, "opened": opened, "chosen": out(a, "asked"), "after": focused(a)})
    key("space")
    opened = is_open()
    key("Escape")
    check("menu.escape-closes-the-menu-alone", opened and not is_open() and bool(find(a.tree(), "ask-dlg")) and on_trigger(),
          {"opened": opened, "menu": is_open(), "dialog": bool(find(a.tree(), "ask-dlg")), "focused": focused(a)})
    # By a press, after one by Space: no item is chosen, so Down goes to the first and not past it.
    click(a, "asked")
    opened = is_open()
    key("Down")
    key("Return")
    check("menu.a-press-chooses-none", opened and not is_open() and out(a, "asked") == "first",
          {"opened": opened, "menu": is_open(), "chosen": out(a, "asked")})
    if is_open():
        key("Escape")
    was = on_trigger()
    key("Return")
    check("menu.return-is-the-default-buttons", was and out(a, "answer") == "confirm" and not find(a.tree(), "ask-dlg"),
          {"answer": out(a, "answer"), "menu": is_open()})


def triangle_checks(a):
    """The safe triangle toward an open submenu (menuList.tsx, T141), with real pointer moves in
    small steps (the pointer's own path, not jumps), read from the tree and the drawn frames."""
    import math
    o = window_rect(a.p.pid)

    def at(id):
        b = bounds(a, id)
        return (o["x"] + b[0], o["y"] + b[1], b[2], b[3]) if b else None

    def present(id):
        return bool(find(a.tree(), id))

    def glide(p0, p1, step=2.5, pause=0.008, check_mid=None):
        n = max(1, math.ceil(math.hypot(p1[0] - p0[0], p1[1] - p0[1]) / step))
        mid = []
        for i in range(1, n + 1):
            f = i / n
            pointer("move", int(round(p0[0] + (p1[0] - p0[0]) * f)), int(round(p0[1] + (p1[1] - p0[1]) * f)))
            time.sleep(pause)
            if check_mid and i in (n // 3, 2 * n // 3):
                mid.append(check_mid())
        return mid


    def open_align(menu, end=False):
        click(a, menu)
        x, y, w, h = at(f"{menu}-menu-align")
        p = (x + 40, y + h / 2) if end else (x + w - 40, y + h / 2)
        pointer("move", int(p[0]), int(p[1]))
        time.sleep(0.45)
        return p

    for menu, end in (("tri", False), ("trie", True)):
        side = "start" if end else "end"
        sub = f"{menu}-menu-align-menu"
        # The diagonal from Align to the submenu's last row, across the rows under Align: the
        # submenu stays open, so no other row took the highlight (one that did would close it).
        p = open_align(menu, end)
        opened = present(sub)
        sx, sy, sw, sh = at(sub)
        mb, sb = bounds(a, f"{menu}-menu"), bounds(a, sub)
        flipped = mb and sb and (sb[0] + sb[2] <= mb[0] - SUBMENU_GAP + 0.6 if end else sb[0] >= mb[0] + mb[2] + SUBMENU_GAP - 0.6)
        lx, ly, lw, lh = at(f"{sub}-bottom")
        target = (lx + lw - 30, ly + lh / 2) if end else (lx + 30, ly + lh / 2)
        mid = glide(p, target, check_mid=lambda: present(sub))
        time.sleep(0.15)
        stayed = present(sub)
        pointer("click")
        time.sleep(0.25)
        ok = opened and flipped and all(mid) and stayed and out(a, "tri") == "bottom"
        check(f"triangle.{side}.diagonal-keeps-submenu", ok,
              {"opened": opened, "on_its_side": flipped, "on_the_way": mid, "after": stayed, "chosen": out(a, "tri")})
        # Straight down from Align to Distribute: Distribute takes the highlight at once (Align's
        # submenu closes within 100 ms, and Distribute's opens 200 ms later).
        p = open_align(menu, end)
        dx, dy, dw, dh = at(f"{menu}-menu-distribute")
        glide(p, (p[0], dy + dh / 2))
        time.sleep(0.1)
        gone = not present(sub)
        time.sleep(0.35)
        theirs = present(f"{menu}-menu-distribute-menu")
        check(f"triangle.{side}.straight-down-hands-over-at-once", gone and theirs, {"closed": gone, "distribute's opened": theirs})
        key("Escape")
        key("Escape")
        # Along the diagonal, stopping over Group inside the triangle: the submenu waits, then
        # Group takes the highlight after SUBMENU_GRACE_MS (450 ms; AppKit: 420 to 500 ms).
        p = open_align(menu, end)
        # 32 pt across for 72 down: inside the triangle (its lower edge runs about 0.33 pt across
        # for each point down here) and still inside Group's row.
        gx, gy, gw, gh = at(f"{menu}-menu-group")
        stop = (p[0] + (-32 if end else 32), gy + gh / 2)
        glide(p, stop)
        time.sleep(0.25)
        waited = present(sub)
        time.sleep(0.5)
        gone = not present(sub)
        key("Return")
        chosen = out(a, "tri")
        if chosen is None:
            key("Escape")
            key("Escape")
            key("Escape")
        check(f"triangle.{side}.pause-hands-over", waited and gone and chosen == "group", {"at 250 ms": waited, "gone at 750 ms": gone, "chosen": chosen})

    # Nested: along Align's row into the submenu's first row (More Options), then down its
    # diagonal to the nested submenu's last row, across the submenu's own rows.
    p = open_align("tri")
    mx, my, mw, mh = at("tri-menu-align-menu-more")
    q = (mx + mw - 30, my + mh / 2)
    glide(p, q)
    time.sleep(0.45)
    nested = "tri-menu-align-menu-more-menu"
    opened = present(nested)
    lx, ly, lw, lh = at(f"{nested}-m4")
    mid = glide(q, (lx + 30, ly + lh / 2), check_mid=lambda: present(nested))
    time.sleep(0.15)
    stayed = present(nested)
    pointer("click")
    time.sleep(0.25)
    check("triangle.nested-keeps-submenu", opened and all(mid) and stayed and out(a, "tri") == "m4", {"opened": opened, "during": mid, "after": stayed, "chosen": out(a, "tri")})
    # No submenu open: a row takes the highlight at once, as before.
    click(a, "tri")
    gx, gy, gw, gh = at("tri-menu-group")
    pointer("move", int(gx + 30), int(gy + gh / 2))
    time.sleep(0.1)
    lx, ly, lw, lh = at("tri-menu-lock")
    pointer("move", int(lx + 30), int(ly + lh / 2))
    time.sleep(0.1)
    key("Return")
    check("triangle.no-submenu-no-delay", out(a, "tri") == "lock", out(a, "tri"))
    # The keys are as before: Down to Align, Right goes in at its first item, Down, Return.
    click(a, "tri")
    pointer("move", 5, 5)
    for k in ("Down", "Right", "Down", "Return"):
        key(k)
    check("triangle.keys-unchanged", out(a, "tri") == "start", out(a, "tri"))


def gesture_checks(a, titles, bar_open):
    """Menus in one gesture (menu-hold.ts, useHold; T137): press a trigger, drag into its menu with
    the button held, release on an item. Real pointer input in small steps."""
    import math
    o = window_rect(a.p.pid)

    def at(id):
        b = bounds(a, id)
        return (o["x"] + b[0] + b[2] / 2, o["y"] + b[1] + b[3] / 2) if b else None

    def present(id):
        return bool(find(a.tree(), id))

    def glide(p0, p1, step=3, pause=0.01):
        n = max(1, math.ceil(math.hypot(p1[0] - p0[0], p1[1] - p0[1]) / step))
        for i in range(1, n + 1):
            f = i / n
            pointer("move", int(round(p0[0] + (p1[0] - p0[0]) * f)), int(round(p0[1] + (p1[1] - p0[1]) * f)))
            time.sleep(pause)
        return p1

    def press_on(id):
        x, y = centre(a, id)
        pointer("move", int(x), int(y))
        time.sleep(0.2)
        pointer("down")
        time.sleep(0.3)
        return (x, y)

    def release():
        pointer("up")
        time.sleep(0.35)

    def shut():
        for _ in range(3):
            key("Escape")

    # Menu bar: press File, drag down to Close, release: Close is chosen and the menu closes.
    p = press_on("bar-file")
    held = bar_open()
    p = glide(p, (p[0], p[1] + 12))
    p = glide(p, at("bar-file-menu-close"))
    release()
    check("gesture.menubar.press-drag-release", held == ["file"] and out(a, "bar") == "close" and bar_open() == [], [held, out(a, "bar"), bar_open()])
    # Across the titles with the button held: File, then Edit's menu in its place, release on Copy.
    p = press_on("bar-file")
    p = glide(p, titles["edit"])
    time.sleep(0.2)
    moved = bar_open()
    p = glide(p, (p[0], p[1] + 12))
    p = glide(p, at("bar-edit-menu-copy"))
    release()
    check("gesture.menubar.across-titles", moved == ["edit"] and out(a, "bar") == "copy" and bar_open() == [], [moved, out(a, "bar"), bar_open()])
    # Into a submenu with the button held, across a sibling under its item (the safe triangle):
    # Find opens, the diagonal to its last item keeps it, the release chooses there.
    p = press_on("bar-edit")
    p = glide(p, (p[0], p[1] + 12))
    fx, fy = at("bar-edit-menu-find")
    fb = bounds(a, "bar-edit-menu-find")
    p = glide(p, (o["x"] + fb[0] + fb[2] - 30, fy))
    time.sleep(0.45)
    opened = present("bar-edit-menu-find-menu")
    lb = bounds(a, "bar-edit-menu-find-menu-find-sel")
    mid = []
    if lb:
        q = (o["x"] + lb[0] + 30, o["y"] + lb[1] + lb[3] / 2)
        n = 0
        while math.hypot(q[0] - p[0], q[1] - p[1]) > 3:
            d = math.hypot(q[0] - p[0], q[1] - p[1])
            p = (p[0] + (q[0] - p[0]) * 3 / d, p[1] + (q[1] - p[1]) * 3 / d)
            pointer("move", int(round(p[0])), int(round(p[1])))
            time.sleep(0.01)
            n += 1
            if n % 6 == 0:
                mid.append(present("bar-edit-menu-find-menu"))
        p = glide(p, q)
    release()
    check("gesture.menubar.triangle-into-submenu", opened and all(mid) and out(a, "bar") == "find-sel" and bar_open() == [], [opened, mid, out(a, "bar"), bar_open()])
    # A click (press and release without moving, even a slow one) leaves the menu open.
    p = press_on("bar-view")
    time.sleep(0.5)
    release()
    stays = bar_open()
    shut()
    check("gesture.menubar.slow-click-stays", stays == ["view"], stays)
    # Released on a disabled row of the menu: it stays open, nothing is chosen.
    before = out(a, "bar")
    p = press_on("bar-edit")
    p = glide(p, (p[0], p[1] + 12))
    p = glide(p, at("bar-edit-menu-redo"))
    release()
    stays = bar_open()
    shut()
    check("gesture.menubar.release-on-disabled-stays", stays == ["edit"] and out(a, "bar") == before, [stays, out(a, "bar")])
    # Dragged into the menu and back onto its title: it stays open.
    p = press_on("bar-file")
    p = glide(p, (p[0], p[1] + 12))
    p = glide(p, at("bar-file-menu-open"))
    p = glide(p, titles["file"])
    release()
    stays = bar_open()
    shut()
    check("gesture.menubar.back-on-title-stays", stays == ["file"], stays)
    # Dragged into the menu and released away from it and the titles: it closes, nothing chosen.
    p = press_on("bar-file")
    p = glide(p, (p[0], p[1] + 12))
    p = glide(p, at("bar-file-menu-open"))
    bx, by = centre(a, "out-bar")
    p = glide(p, (bx + 200, by))
    release()
    check("gesture.menubar.release-away-closes", bar_open() == [] and out(a, "bar") == before, [bar_open(), out(a, "bar")])

    # A menu button: press, drag to Copy, release.
    p = press_on("menu")
    p = glide(p, (p[0], p[1] + 14))
    p = glide(p, at("menu-menu-copy"))
    release()
    check("gesture.menu.press-drag-release", out(a, "menu") == "copy" and not present("menu-menu"), [out(a, "menu"), present("menu-menu")])
    # With the triangle: Arrange, held, to Align, its submenu opens, the diagonal to Bottom Edges
    # across Distribute, Offline and Group, release.
    p = press_on("tri")
    p = glide(p, (p[0], p[1] + 14))
    ab = bounds(a, "tri-menu-align")
    p = glide(p, (o["x"] + ab[0] + ab[2] - 40, o["y"] + ab[1] + ab[3] / 2))
    time.sleep(0.45)
    opened = present("tri-menu-align-menu")
    bb = bounds(a, "tri-menu-align-menu-bottom")
    mid = []
    if bb:
        q = (o["x"] + bb[0] + 30, o["y"] + bb[1] + bb[3] / 2)
        n = 0
        while math.hypot(q[0] - p[0], q[1] - p[1]) > 3:
            d = math.hypot(q[0] - p[0], q[1] - p[1])
            p = (p[0] + (q[0] - p[0]) * 3 / d, p[1] + (q[1] - p[1]) * 3 / d)
            pointer("move", int(round(p[0])), int(round(p[1])))
            time.sleep(0.01)
            n += 1
            if n % 6 == 0:
                mid.append(present("tri-menu-align-menu"))
        p = glide(p, q)
    release()
    check("gesture.menu.triangle-into-submenu", opened and all(mid) and out(a, "tri") == "bottom", [opened, mid, out(a, "tri")])
    # Straight down from Align with the button held: Distribute takes over at once, as without it.
    p = press_on("tri")
    p = glide(p, (p[0], p[1] + 14))
    p = glide(p, (o["x"] + ab[0] + ab[2] - 40, o["y"] + ab[1] + ab[3] / 2))
    time.sleep(0.45)
    opened = present("tri-menu-align-menu")
    p = glide(p, (p[0], p[1] + ab[3]))
    time.sleep(0.1)
    gone = not present("tri-menu-align-menu")
    release()
    shut()
    check("gesture.menu.straight-down-hands-over", opened and gone, [opened, gone])

    # A select: press on it, drag from the chosen row to Large, release.
    before = out(a, "sel")
    p = press_on("sel")
    held = present("sel-list")
    p = glide(p, at("sel-list-large"))
    release()
    check("gesture.select.press-drag-release", held and out(a, "sel") == "large" and not present("sel-list"), [held, before, out(a, "sel"), present("sel-list")])
    # A click on it leaves it open; the keys then work in it.
    p = press_on("sel")
    release()
    stays = present("sel-list")
    key("Up")
    key("Return")
    check("gesture.select.click-stays", stays and out(a, "sel") == "medium", [stays, out(a, "sel")])

    # The context menu's submenu keeps the safe triangle of its own: diagonal from Transformations
    # to its last item, across Paste; then the straight path down hands over at once.
    x, y = centre(a, "ctx")
    pointer("move", int(x), int(y))
    pointer("rclick")
    time.sleep(0.3)
    cb = bounds(a, "ctx-menu-case")
    p = (o["x"] + cb[0] + cb[2] - 40, o["y"] + cb[1] + cb[3] / 2)
    pointer("move", int(p[0]) - 6, int(p[1]))
    time.sleep(0.05)
    pointer("move", int(p[0]), int(p[1]))
    time.sleep(0.45)
    opened = present("ctx-menu-case-menu")
    lb = bounds(a, "ctx-menu-case-menu-title")
    q = (o["x"] + lb[0] + 30, o["y"] + lb[1] + lb[3] / 2) if lb else p
    glide(p, q, step=2.5)
    time.sleep(0.15)
    stayed = present("ctx-menu-case-menu")
    pointer("click")
    time.sleep(0.3)
    check("gesture.context.triangle-keeps-submenu", opened and stayed and out(a, "ctx") == "title", [opened, stayed, out(a, "ctx")])
    pointer("move", int(x), int(y))
    pointer("rclick")
    time.sleep(0.3)
    cb = bounds(a, "ctx-menu-case")
    p = (o["x"] + cb[0] + cb[2] - 40, o["y"] + cb[1] + cb[3] / 2)
    pointer("move", int(p[0]) - 6, int(p[1]))
    time.sleep(0.05)
    pointer("move", int(p[0]), int(p[1]))
    time.sleep(0.45)
    opened = present("ctx-menu-case-menu")
    glide(p, (p[0], p[1] + cb[3]))
    time.sleep(0.1)
    gone = not present("ctx-menu-case-menu")
    shut()
    check("gesture.context.straight-down-hands-over", opened and gone, [opened, gone])


def menus_checks(a):
    seen = {}      # every surface opened: its rows' heights
    expect = {}    # a surface's row height where it is not MENU_ROW (a select's: its trigger's)

    def record():
        seen.update(item_rows(a))

    titles = {t: centre(a, f"bar-{t}") for t in ("file", "edit", "view")}  # read first: under a modal menu they leave the tree

    def bar_open():
        return [t for t in titles if find(a.tree(), f"bar-{t}-menu")]

    def to(t):
        x, y = titles[t]
        pointer("move", int(x), int(y))
        time.sleep(0.3)

    # The menu bar. With no menu open, the pointer over the titles opens nothing.
    for t in titles:
        to(t)
    check("menubar.pointer-opens-nothing", bar_open() == [], bar_open())
    # A press opens a menu; the pointer on another title then opens that one in its place, with
    # no press, and back.
    to("file")
    pointer("click")
    time.sleep(0.3)
    first = bar_open()
    record()
    to("edit")
    second = bar_open()
    record()
    to("view")
    third = bar_open()
    record()
    to("file")
    check("menubar.pointer-switches", first == ["file"] and second == ["edit"] and third == ["view"] and bar_open() == ["file"],
          [first, second, third, bar_open()])
    # The keys go to the menu the pointer opened: Down highlights its first item, Return chooses.
    to("edit")
    key("Down")
    key("Return")
    check("menubar.keys-after-switch", out(a, "bar") == "undo" and bar_open() == [], [out(a, "bar"), bar_open()])
    # A press on the open menu's title closes it.
    to("file")
    pointer("click")
    time.sleep(0.3)
    was = bar_open()
    pointer("click")
    time.sleep(0.3)
    check("menubar.press-open-title-closes", was == ["file"] and bar_open() == [], [was, bar_open()])
    # Right and Left move to the next and previous menus, wrapping, with the first item highlighted.
    to("edit")
    pointer("click")
    time.sleep(0.3)
    pointer("move", 700, 500)
    key("Right")
    right = bar_open()
    key("Return")
    check("menubar.right-moves", right == ["view"] and out(a, "bar") == "list", [right, out(a, "bar")])
    to("view")
    pointer("click")
    time.sleep(0.3)
    pointer("move", 700, 500)
    key("Right")
    wrap = bar_open()
    key("Return")
    check("menubar.right-wraps", wrap == ["file"] and out(a, "bar") == "new", [wrap, out(a, "bar")])
    to("file")
    pointer("click")
    time.sleep(0.3)
    pointer("move", 700, 500)
    key("Left")
    left1 = bar_open()
    key("Left")
    left2 = bar_open()
    key("Down")
    key("Return")
    check("menubar.left-moves-and-wraps", left1 == ["view"] and left2 == ["edit"] and out(a, "bar") == "copy", [left1, left2, out(a, "bar")])
    # Right on an item with a submenu goes into it; Right again, on an item without one, goes on
    # to the next menu.
    to("edit")
    pointer("click")
    time.sleep(0.3)
    pointer("move", 700, 500)
    for k in ("Down", "Down", "Down", "Right"):
        key(k)
    inside = bool(find(a.tree(), "bar-edit-menu-find-menu"))
    record()
    key("Right")
    on = bar_open()
    key("Down")
    key("Return")
    check("menubar.right-from-submenu", inside and on == ["view"] and out(a, "bar") == "icons", [inside, on, out(a, "bar")])
    # View: rows that can be checked draw no shortcut (they are given one), and the check sits at
    # the row's end, in the end column it shares with Sort By's chevron (T337).
    to("view")
    pointer("click")
    time.sleep(0.3)
    texts = row_texts(a, "bar-view-menu-list")
    check("menus.checkable-row-no-shortcut", texts == [] and row_texts(a, "bar-view-menu-icons") == [],
          [texts, row_texts(a, "bar-view-menu-icons")])
    end, want = row_end(a, "bar-view-menu-list")
    check("menus.check-at-end", end is not None and want is not None and abs(end - want) < 0.6, {"drawn_to": end, "edge": want})
    key("Escape")

    gesture_checks(a, titles, bar_open)
    key("Escape")

    # A menu and its submenu, the submenu over the menu's edge by SUBMENU_GAP; a shortcut and a
    # chevron both end at the row's end (one end column, kept only on the row with the submenu).
    click(a, "menu")
    pointer("move", 700, 500)
    for k in ("Down", "Down", "Down", "Right"):
        key(k)
    mb, sb = bounds(a, "menu-menu"), bounds(a, "menu-menu-find-menu")
    record()
    check("submenu.gap", mb and sb and abs(sb[0] - (mb[0] + mb[2] + SUBMENU_GAP)) < 0.6, [mb, sb])
    ends = {r: row_end(a, f"menu-menu-{r}") for r in ("undo", "copy", "find")}
    check("menus.shortcut-and-chevron-at-end", all(e is not None and w is not None and abs(e - w) < 0.6 for e, w in ends.values()), ends)
    key("Escape")
    # A context menu and its submenu.
    x, y = centre(a, "ctx")
    pointer("move", int(x), int(y))
    pointer("rclick")
    time.sleep(0.3)
    for k in ("Down", "Down", "Down", "Right"):
        key(k)
    cb, sb = bounds(a, "ctx-menu"), bounds(a, "ctx-menu-case-menu")
    record()
    check("context.submenu-gap", cb and sb and abs(sb[0] - (cb[0] + cb[2] + SUBMENU_GAP)) < 0.6, [cb, sb])
    key("Escape")

    # The select opens over its trigger: the chosen row is the trigger's shape and its label exactly
    # where the trigger's is (within half a point, and a point of width: the session is at scale 1,
    # where the list's hairline edge is a whole point), at the regular and the small size.
    for id, pad in (("sel", 8), ("sm", 6)):
        trig = node(a, id)
        tb, tt = trig.get("bounds"), text_in(trig, "Medium")
        expect[f"{id}-list"] = tb[3] if tb else None
        click(a, id)
        row = node(a, f"{id}-list-medium")
        rb, rt = row.get("bounds"), text_in(row, "Medium")
        record()
        # The text nodes where the tree has them; otherwise the label's place from the row's and
        # the trigger's padding, which are both `pad`.
        if tt and rt:
            how, d = "text", (rt[0] - tt[0], (rt[1] + rt[3] / 2) - (tt[1] + tt[3] / 2))
        else:
            how, d = "padding", ((rb[0] + pad) - (tb[0] + pad), (rb[1] + rb[3] / 2) - (tb[1] + tb[3] / 2)) if rb and tb else (None, None)
        check(f"select.{id}.chosen-over-trigger-text", d[0] is not None and abs(d[0]) <= 0.5 and abs(d[1]) <= 0.5 and rb and abs(rb[3] - tb[3]) < 0.1 and abs(rb[2] - tb[2]) <= 1,
              {"how": how, "dx_dy": d, "trigger": tb, "row": rb, "trigger_text": tt, "row_text": rt})
        key("Down")
        key("Return")
        check(f"select.{id}.keys", out(a, id) == "large", out(a, id))
        a.action(id, "focus")
        key("space")
        typed("s")
        key("Return")
        check(f"select.{id}.type-select", out(a, id) == "small", out(a, id))
    # At the window's edges the list shifts to stay inside it (8 pt from the edge), and the chosen
    # row is then no longer over the trigger. The top select's last item is chosen, so the list
    # would go above the window; the bottom one's first, so it would go below.
    root = a.tree().get("bounds") or [0, 0, 720, 520]
    for id, val in (("top", "v8"), ("bottom", "v0")):
        tb = bounds(a, id)
        click(a, id)
        lb, rb = bounds(a, f"{id}-list"), bounds(a, f"{id}-list-{val}")
        record()
        expect[f"{id}-list"] = tb[3] if tb else None
        inside = lb and lb[1] >= root[1] + 8 - 0.6 and lb[1] + lb[3] <= root[1] + root[3] - 8 + 0.6
        moved = rb and tb and abs((rb[1] + rb[3] / 2) - (tb[1] + tb[3] / 2)) > 2
        check(f"select.{id}-edge-stays-inside", inside and moved, {"window": root, "trigger": tb, "list": lb, "chosen": rb})
        key("Escape")

    # Every surface opened above: every row the one menu size (a select's, its trigger's).
    off = {sid: [(i, h) for i, h in rows if h is None or abs(h - (expect.get(sid) or MENU_ROW)) > 0.1] for sid, rows in seen.items()}
    off = {k: v for k, v in off.items() if v}
    want = {"bar-file-menu", "bar-edit-menu", "bar-view-menu", "bar-edit-menu-find-menu", "menu-menu", "menu-menu-find-menu", "ctx-menu", "ctx-menu-case-menu",
            "sel-list", "sm-list", "top-list", "bottom-list"}
    check("menus.one-item-size", want <= set(seen) and not off and expect.get("sm-list") == 20,
          {"surfaces": sorted(seen), "missing": sorted(want - set(seen)), "off": off, "selects": expect})

    triangle_checks(a)

    # The tooltip: a regular control's height (24 pt) for one line, its text in the middle; the
    # shortcut's key caps keep their 16 pt. At scale 1 the 0.5 pt hairline edge takes a whole
    # point each side, so the tooltip is 25 pt here (24 at scale 2, where the edge is 0.5 pt).
    pointer("move", 700, 500)
    time.sleep(0.5)
    x, y = centre(a, "tip-btn")
    pointer("move", int(x), int(y))
    time.sleep(1.1)
    t = node(a, "tip-tip")
    tb = t.get("bounds")
    tt = text_in(t, "New Folder")
    caps = [n.get("bounds") for n in walk(t) if n.get("role") == "group"]
    check("tooltip.regular-size", tb and 24 - 0.1 < tb[3] < 25 + 0.1 and (not tt or abs((tt[1] + tt[3] / 2) - (tb[1] + tb[3] / 2)) <= 0.5)
          and caps and caps[0] and abs(caps[0][3] - 16) < 0.1, {"tip": tb, "text": tt, "caps": caps})
    pointer("move", 700, 500)
    time.sleep(0.3)


def desktop():
    """The desktop pieces (test/app/desktop.tsx), in their own window."""
    a = App(bundle=os.path.join(HERE, "app", "dist", "desktop.mjs"), size="900x560", env={"KIT_WATCH_DRAWN": "sb,fs-knob,fs-fill"})
    try:
        a.wait_first_frame()
        a.wait_sockets()
        a.inspect.idle(5)
        time.sleep(0.5)
        sidebar_checks(a)
        toolbar_title.title_checks(a, check)
        toolbar_checks(a)
        joined_checks(a)
        joined_separator_checks(a)
        rings.no_ring_on_press(a, check, ["sb-inbox", "sb-docs-disclosure", "tb-sidebar", "jb-0", "jc-1"])
        rings.keyboard_after_click(a, check, "sb-home", "Down", "sb")
        rings.ring_on_row(a, check, "sb", "sidebar")
        chevron.chevron_checks(a, check, out)
        follow_slider_checks(a)
    finally:
        a.stop()


def main():
    # A filtered run (KIT_ONLY=main,menus,desktop,tables; behaviour.sh --only) runs the parts
    # named, in the same order as a full run; names of behaviour.sh's other parts are ignored.
    only = [x for x in os.environ.get("KIT_ONLY", "").split(",") if x]
    for name, run in (("main", main_window), ("menus", menus), ("desktop", desktop), ("tables", tables)):
        if not only or name in only:
            run()
    print(f"\n{len(failures)} failures" + (f": {', '.join(failures)}" if failures else ""))
    sys.exit(len(failures))


def main_window():
    """The main test app's controls, in one window."""
    # The switch's frames are recorded for interrupted.py (KIT_WATCH_DRAWN).
    a = App(bundle=os.path.join(HERE, "app", "dist", "app.mjs"), size="720x960", env={"KIT_WATCH_DRAWN": "switch,switch-thumb,switch-l-track,switch-l-thumb,checkbox-box,radios-b-circle"})
    try:
        a.wait_first_frame()
        a.wait_sockets()
        a.inspect.idle(5)
        time.sleep(0.5)

        # Accessibility: roles, names and states.
        t = a.tree()
        want = {
            "btn": ("button", "Press Me"), "btn-default": ("button", "Default"), "btn-disabled": ("button", "Disabled"),
            "icon-btn": ("button", "Search"), "switch": ("switch", "Wi-Fi"), "checkbox": ("checkbox", "Remember Me"),
            "radios": ("radiogroup", "Size"), "radios-a": ("radio", "Small"), "segments": ("radiogroup", "View"),
            "segments-one": ("radio", "One"), "field": ("textbox", "Name"), "area": ("textbox", "Notes"),
            "btn-cancel": ("button", "Cancel"), "mixed": ("checkbox", "Some"), "win": ("window", "Window"),
            "win-close": ("button", "Close"), "win-zoom": ("button", "Zoom"),
        }
        seen = {k: (find(t, k) or {}).get("role") and ((find(t, k) or {})["role"], (find(t, k) or {}).get("label")) for k in want}
        check("a11y.roles-and-names", all(seen[k] == v for k, v in want.items()), seen)
        check("a11y.disabled-state", "disabled" in node(a, "btn-disabled").get("states", []), node(a, "btn-disabled").get("states"))
        check("a11y.mixed", "mixed" in json.dumps(node(a, "mixed").get("states", [])), node(a, "mixed").get("states"))
        check("a11y.default-button", "default" in json.dumps(node(a, "btn-default").get("states", [])), node(a, "btn-default").get("states"))
        # A labelled switch whose width comes from its content across a column (items-start) shows
        # its label: the label takes its text's width (it had none when it was flex-1, the "Play
        # sounds" example).
        cb_ = bounds(a, "switch-c")
        check("switch.label-shown-in-content-sized-row", bool(cb_) and cb_[2] >= 38 + 40, cb_)
        # An empty text input with a placeholder, its width from its content (a column in a row),
        # is as wide as its placeholder (T189): 107 pt for "Untitled report"; it was 22 pt, its
        # padding and one letter.
        fc = bounds(a, "field-c")
        check("field.empty-as-wide-as-placeholder", bool(fc) and fc[2] >= 100, fc)
        check("a11y.radio-checked", "checked" in node(a, "radios-a").get("states", []) and "checked" not in node(a, "radios-b").get("states", []),
              [node(a, "radios-a").get("states"), node(a, "radios-b").get("states")])

        # Button: activation on release inside, not when released outside.
        click(a, "btn")
        check("button.click", out(a, "presses") == "1", out(a, "presses"))
        x, y = centre(a, "btn")
        pointer("move", int(x), int(y))
        pointer("down")
        pointer("move", int(x), int(y) + 60)
        pointer("up")
        time.sleep(0.25)
        check("button.release-outside-cancels", out(a, "presses") == "1", out(a, "presses"))
        click(a, "btn-disabled")
        check("button.disabled-ignores-click", out(a, "disabled") == "0", out(a, "disabled"))
        click(a, "icon-btn")
        check("icon-button.click", out(a, "icon") == "1", out(a, "icon"))

        # Keyboard (classic macOS): Space presses the focused button; Return presses the default
        # button whatever has focus; Escape presses the cancel button.
        a.action("btn", "focus")
        key("space")
        check("button.space", out(a, "presses") == "2", out(a, "presses"))
        key("Return")
        check("button.return-goes-to-default", out(a, "presses") == "2" and out(a, "defaults") == "1", [out(a, "presses"), out(a, "defaults")])
        a.action("switch", "focus")
        key("Return")
        check("button.default-action", out(a, "defaults") == "2", out(a, "defaults"))
        key("Escape")
        check("button.escape-presses-cancel", out(a, "cancels") == "1", out(a, "cancels"))

        # Window controls: pressable, not Tab stops.
        click(a, "win-close")
        check("window.close-click", out(a, "closes") == "1", out(a, "closes"))
        # A window that stays (T858): close and minimize take no press and say so; zoom does.
        for light in ("close", "minimize", "zoom"):
            click(a, f"stays-{light}")
        states = ["disabled" in node(a, f"stays-{light}").get("states", []) for light in ("close", "minimize", "zoom")]
        check("window.stays-controls-disabled", states == [True, True, False] and out(a, "refused") == "0+1", [states, out(a, "refused")])
        a.action("btn", "focus")
        stops = []
        for _ in range(3):
            key("shift+Tab")
            stops += [n.get("id") for n in walk(a.tree()) if "focused" in (n.get("states") or [])]
        check("window.controls-not-tab-stops", not any(str(s).startswith("win-") for s in stops), stops)

        # Switch and checkbox.
        click(a, "switch")
        check("switch.click", out(a, "switch") == "true" and "checked" in node(a, "switch").get("states", []), [out(a, "switch"), node(a, "switch").get("states")])
        a.action("switch", "focus")
        key("space")
        check("switch.space", out(a, "switch") == "false", out(a, "switch"))
        # Motion, sampled from what is drawn: the thumb travels on its curve when the app's
        # state changes, and a pressed control keeps its size and place.
        def sample(ids, span=0.5):
            seen, t0 = [], time.time()
            while time.time() - t0 < span:
                seen.append(a.inspect.call("drawn", ids=ids))
                time.sleep(0.012)
            return seen
        before = a.inspect.call("drawn", id="switch-thumb")["bounds"][0]
        a.action("switch", "focus")
        subprocess.run([os.path.join(KIT, "tests", "lib", "input.sh"), "key", "space"], check=True, timeout=10)
        xs = [d["switch-thumb"]["bounds"][0] for d in sample(["switch-thumb"]) if d.get("switch-thumb")]
        after = xs[-1] if xs else None
        between = [x for x in xs if after is not None and min(before, after) + 0.5 < x < max(before, after) - 0.5]
        check("switch.thumb-moves", after is not None and abs(after - before) > 10 and len(between) >= 2,
              {"from": before, "to": after, "frames_between": len(between)})
        # The track's colour fades with the thumb, both ways, toggled from the keyboard: pictures
        # of the track taken through the inspect interface while it moves show colours between
        # the off fill and the accent, each a mix of the two (not another colour on the way).
        def track_fade():
            tb = a.inspect.call("drawn", id="switch")["bounds"]
            d = tempfile.mkdtemp(prefix="kit-switch-")

            def shot(name):
                p = os.path.join(d, name)
                a.inspect.call("snapshot", path=p, rect=list(tb))
                im = Image.open(p).convert("RGB")
                # The track's top strip at its middle: above the thumb, whichever end it is at.
                return im.getpixel((im.width // 2, 1))
            time.sleep(0.6)
            start = shot("start.png")
            # Shoot from the moment the key goes in: the fade lasts a quarter of a second.
            press = subprocess.Popen([os.path.join(KIT, "tests", "lib", "input.sh"), "key", "space"])
            seen, t0 = [], time.time()
            while time.time() - t0 < 0.6:
                seen.append(shot(f"f{len(seen)}.png"))
            press.wait(timeout=10)
            time.sleep(0.4)
            end = shot("end.png")
            span = sum(abs(x - y) for x, y in zip(start, end))

            # The renderer mixes in a perceptual colour space, so a colour on the way is not on
            # the straight sRGB line and a channel may dip a little past an end; what is measured
            # is distance. A colour farther from the start than the end is (a spring's bounce
            # carrying the fill past the off grey or past the accent) is an overshoot.
            dist = lambda c, o: sum(abs(c[i] - o[i]) for i in range(3))

            def between(c):
                return min(dist(c, start), dist(c, end)) > 0.08 * span and dist(c, start) < span
            out_of_range = [c for c in seen if dist(c, start) > span + 6]
            return {"from": start, "to": end, "span": span, "frames": len(seen), "between": sum(1 for c in seen if between(c)), "overshoot": out_of_range[:3]}
        a.action("switch", "focus")
        on = track_fade()
        off = track_fade()
        check("switch.track-fades", on["span"] > 60 and on["between"] >= 2 and off["between"] >= 2 and not on["overshoot"] and not off["overshoot"], {"on": on, "off": off})

        sx, sy = centre(a, "btn")
        rest = a.inspect.call("drawn", id="btn")["bounds"]
        pointer("move", int(sx), int(sy))
        pointer("down")
        pressed = [d["btn"]["bounds"] for d in sample(["btn"], 0.3) if d.get("btn")]
        pointer("up")
        moved = [b for b in pressed if max(abs(p - q) for p, q in zip(b, rest)) > 0.01]
        check("press.stays-put", pressed and not moved, {"rest": rest, "moved": moved[:2]})
        time.sleep(0.3)

        click(a, "checkbox")
        check("checkbox.click", out(a, "checkbox") == "true", out(a, "checkbox"))
        a.action("checkbox", "focus")
        key("space")
        check("checkbox.space", out(a, "checkbox") == "false", out(a, "checkbox"))

        # Radio group: a click selects; arrows move the selection.
        click(a, "radios-b")
        check("radio.click", out(a, "radio") == "b", out(a, "radio"))
        a.action("radios-b", "focus")
        key("Down")
        check("radio.arrow-selects", out(a, "radio") == "c", out(a, "radio"))

        # Segmented control: arrows move focus, Space selects.
        click(a, "segments-two")
        check("segmented.click", out(a, "seg") == "two", out(a, "seg"))
        a.action("segments-two", "focus")
        key("Right")
        check("segmented.arrow-moves-focus-only", out(a, "seg") == "two", out(a, "seg"))
        key("space")
        check("segmented.space-selects", out(a, "seg") == "three", out(a, "seg"))

        # Text field: typing, Return submits, Escape cancels and stops at the field.
        click(a, "field")
        typed("Hello")
        check("field.typing", out(a, "text") == "Hello", out(a, "text"))
        key("Return")
        # The field uses Return, so the default button does not also run.
        check("field.return-submits", out(a, "submitted") == "Hello" and out(a, "defaults") == "2", [out(a, "submitted"), out(a, "defaults")])
        key("Escape")
        check("field.escape-cancels", out(a, "cancelled") == "1" and out(a, "cancels") == "1", [out(a, "cancelled"), out(a, "cancels")])

        # Clear button: absent while empty, shown with text, not a Tab stop, clears.
        check("clear.hidden-when-empty", not find(a.tree(), "search-clear"), bool(find(a.tree(), "search-clear")))
        click(a, "search")
        typed("abc")
        check("clear.shown-with-text", bool(find(a.tree(), "search-clear")), out(a, "search"))
        # The field keeps focus when the clear button appears: every character lands in it.
        check("clear.field-keeps-focus", out(a, "search") == "abc" and out(a, "area") == "0", [out(a, "search"), out(a, "area")])
        key("Tab")
        focused = [n.get("id") for n in walk(a.tree()) if "focused" in (n.get("states") or [])]
        check("clear.not-a-tab-stop", "search-clear" not in focused, focused)
        click(a, "search-clear")
        # An empty value has no label of its own, so the tree reports the element's text.
        check("clear.clears", out(a, "search") == "" and not find(a.tree(), "search-clear"), out(a, "search"))
        click(a, "area")
        typed("one")
        key("Return")
        typed("two")
        check("textarea.multiline", out(a, "area") == "7", [out(a, "area"), out(a, "defaults")])
        overlays(a)

        caret_checks(a)
        slider_checks(a)
        interrupted.switch_checks(a, check)
        interrupted.switch_checks(a, check, labelled=True)
        press_shows_inside(a)
        # Space held shows the press as the pointer's does (spacepress.py).
        spacepress.space_checks(a, check)
        submenu_checks(a)
        # Focus rings come from the keyboard only (rings.py).
        rings.no_ring_on_press(a, check, ["btn", "btn-default", "icon-btn", "switch", "switch-l", "checkbox", "radios-a",
                                          "segments-one", "slider-knob", "tip-btn"])
        rings.no_ring_on_press(a, check, ["menu", "sel"], then=lambda _id: key("Escape"))
        rings.drag_off(a, check, "btn")
        rings.dialog_modality(a, check, "dlg-open", "dlg")
    finally:
        a.stop()


if __name__ == "__main__":
    main()
