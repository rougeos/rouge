#!/usr/bin/env python3
"""The middle of the black bar as one system (desktop/barCenter.tsx, useBarCenter.ts; T194), in
test/app/barCenter.tsx, with real pointer and keyboard input in a headless session, read through
our inspect interface and the backend's frame recorder (KIT_WATCH_DRAWN: each drawn frame's
rect, opacity and visible part of the watched elements). The owner settled the design on
2026-12-22 ("Ok that's much better. Ship it."); these checks hold its rules and its values.

The title change (the owner: "The text change move is still glitchy. Analyze it frame by
frame"; two recordings on 2026-12-22, before and after the fix):

- `bar-center.title.no-jump`: on a new track, the artist's box (and so whatever follows the
  title) does not land at its new place on the change's first frame: it has gone at most a
  quarter of its way there in that frame. The argument for the bound: the box moves on a spring
  (0.35 s, bounce 0.15) that starts at rest; the first frame of a change is drawn within one
  frame interval of its start, under 40 ms in the session, by which time such a spring has gone
  17% of its way. Measured: 1% after the fix; before it, the box landed at once, 190% and 71% of
  its way (it jumped to its place relative to the new title while the item had not moved yet).
  Judged on the track changes whose artist moves 10 pt or more (two of them).
- `bar-center.title.unclipped`: no layer of the title or the artist is clipped while the texts
  cross: in every frame, each layer drawn at more than 5% is visible over its whole width, to
  half a point (the window's device pixels; measured 0.0 after the fix). Before the fix the
  text's fade-truncating place around the cross-fade cut the arriving title to the box's moving
  width and the leaving one as it shrank: up to 38 pt of a 108 pt title hidden.

The rules (useBarCenter.ts), which also take over what still applied of the system change
overlay's and the grown overlay's checks, removed with them (T194, 2026-12-22):

- `bar-center.overlay.announced`, `.focus-stays`, `.not-focusable`: a change is a status named
  with it ("Volume, 63%"), the focus stays on the button that made it, nothing in it can take the
  focus.
- `bar-center.overlay.starts-at-half`, `.comes-to-rest`: the pill starts at half its size in the
  middle of the bar (116 by 22) and comes to rest 8 pt under it (232 by 44) on its spring (T344).
- `bar-center.overlay.content-moves-with-the-pill`: its content's middle is on the pill's in
  every frame.
- `bar-center.overlay.press-takes-nothing`: a press on the pill moves no focus and changes
  nothing.
- `bar-center.overlay.in-place`: another kind while the pill is out changes its content and name;
  the pill keeps its place and size in every frame, and once it has changed there is one status.
- `bar-center.overlay.leaves`: it goes back after its time and is gone.
- `bar-center.panel.lower-row`: a change while the panel is out shows in the panel's lower row,
  as a status; the pill does not come out.
- `bar-center.panel.closing-ends-it`: letting the panel go ends the change it showed; the pill
  does not come out for it afterwards.
- `bar-center.pointer.sends-pill-back`: the pointer over the indicator while the pill is out
  sends the pill back, then the panel comes out.
- `bar-center.exclusive`: in no frame recorded here are the pill and the panel both out under the
  bar.

    python3 apps/prototypes/test/bar_center.py   # in the headless session (tests/lib/session.sh). Linux.
"""
import os, re, sys, time

HERE = os.path.dirname(os.path.abspath(__file__))
KIT = os.path.abspath(os.path.join(HERE, "..", "..", ".."))
sys.path.insert(0, os.path.join(KIT, "tests", "lib"))
sys.path.insert(0, os.path.join(KIT, "packages", "components", "test"))
from kitapp import App, centre, pointer  # noqa: E402
from checks import check, failures  # noqa: E402
from driving import click, key, wait_for  # noqa: E402
from behaviour import focused, node, walk  # noqa: E402

BAR = 28
REST = [384, 36, 232, 44]
START = [442, 3, 116, 22]
TEXT = "bc-now-playing-text"
OVERLAY_SHAPE = "bc-overlay-shape"
PANEL_SHAPE = "bc-now-playing-expanded-shape"
# The first frame's share of the artist's way, and the least way judged (the docstring says why).
FIRST_SHARE = 0.25
LEAST_WAY = 10.0
CLIP_TOLERANCE = 0.5

# Every frame recorded, for the exclusion.
seen_frames = []


def record(a):
    """Starts recording, with one frame drawn at once: the frame before what follows (nothing moves
    in the app at rest, so no frame would be drawn until the change)."""
    a.inspect.call("lists", record=True)
    a.inspect.present()


def frames(a, settle=1.0):
    """The frames drawn since `record`, after `settle` s and the window idle: (ms, {id: node})."""
    time.sleep(settle)
    a.inspect.idle(5)
    a.inspect.present()
    run = a.inspect.call("lists", record=False) or {}
    out = [(f["at"], f.get("nodes") or {}) for f in run.get("drawn") or []]
    seen_frames.extend(out)
    return out


def rect(nodes, id):
    return (nodes.get(id) or {}).get("rect")


def out_under_bar(nodes, id):
    r = rect(nodes, id)
    return bool(r) and r[1] + r[3] > BAR + 0.5


def holds(a):
    label = node(a, "bc-holds").get("label") or ""
    return label.replace("Holds: ", "")


def statuses(a):
    return [n.get("id") for n in walk(a.tree()) if n.get("role") == "status" and str(n.get("id")).startswith("bc-")]


def pointer_away(a):
    """The pointer on the line under the buttons, away from the bar's middle (a pointer left where
    the pill was would be over the panel when it comes out, and hold it there)."""
    x, y = centre(a, "bc-holds")
    pointer("move", int(x), int(y))


def title_checks(a):
    layer = re.compile(re.escape(TEXT) + r"-(title|artist)-\d+$")
    artist = f"{TEXT}-artist"
    judged, jumps, clipped = 0, [], []
    for i in range(3):
        record(a)
        a.inspect.act("bc-next", "press")
        fs = frames(a)
        before = {k for k in (fs[0][1] if fs else {}) if layer.match(k)}
        first = next((n for n, (_, nodes) in enumerate(fs) if any(layer.match(k) and k not in before for k in nodes)), None)
        for _, nodes in fs:
            for k, v in nodes.items():
                if layer.match(k) and v.get("opacity", 1) > 0.05 and v.get("visible") and v.get("rect"):
                    hidden = v["rect"][2] - v["visible"][2]
                    if hidden > CLIP_TOLERANCE:
                        clipped.append({"change": i + 1, "layer": k, "hidden (pt)": round(hidden, 1)})
        if first is None or first == 0 or not rect(fs[first][1], artist) or not rect(fs[-1][1], artist):
            jumps.append({"change": i + 1, "error": "no change seen in the frames", "frames": len(fs)})
            continue
        x0 = rect(fs[first - 1][1], artist)[0]
        x1 = rect(fs[first][1], artist)[0]
        xe = rect(fs[-1][1], artist)[0]
        way = abs(xe - x0)
        if way < LEAST_WAY:
            continue
        judged += 1
        share = abs(x1 - x0) / way
        if share > FIRST_SHARE:
            jumps.append({"change": i + 1, "first frame's share": round(share, 2), "way (pt)": round(way, 1)})
    check("bar-center.title.no-jump", judged >= 2 and not jumps, {"judged": judged, "jumps": jumps})
    check("bar-center.title.unclipped", not clipped, clipped[:6])


def overlay_checks(a):
    check("bar-center.overlay.hidden-at-first", not node(a, "bc-overlay") and holds(a) == "rest", [bool(node(a, "bc-overlay")), holds(a)])

    # A change by the keyboard: a status, the focus kept, grown from half its size.
    a.inspect.act("bc-volume", "focus")
    time.sleep(0.2)
    a.inspect.idle(5)
    record(a)
    key("space")
    n = wait_for(lambda: node(a, "bc-overlay"))
    check("bar-center.overlay.announced", bool(n) and n.get("role") == "status" and n.get("label") == "Volume, 63%", [n and n.get("role"), n and n.get("label")])
    check("bar-center.overlay.focus-stays", "bc-volume" in focused(a), focused(a))
    check("bar-center.overlay.not-focusable", bool(n) and not any("focusable" in (x.get("states") or []) for x in walk(n)), n)
    fs = frames(a, 0.6)
    rects = [rect(nodes, OVERLAY_SHAPE) for _, nodes in fs if rect(nodes, OVERLAY_SHAPE)]
    first = rects[0] if rects else None
    check("bar-center.overlay.starts-at-half", bool(first) and all(abs(first[i] - v) < 0.5 for i, v in enumerate(START)), first)
    last = rects[-1] if rects else None
    steps = [max(abs(r1[i] - r0[i]) for i in range(4)) for r0, r1 in zip(rects, rects[1:])]
    moving = [s for s in steps if s > 0.01]
    past = max((r[2] - REST[2] for r in rects), default=0), max((r[3] - REST[3] for r in rects), default=0)
    check("bar-center.overlay.comes-to-rest", bool(last) and all(abs(last[i] - REST[i]) < 0.5 for i in range(4)) and len(moving) >= 4
          and moving[-1] <= 0.5 and max(past) <= 1.0,
          {"frames": len(rects), "moving": len(moving), "last steps (pt)": [round(s, 2) for s in moving[-6:]], "past rest (w, h)": [round(v, 2) for v in past], "last": last})
    mid = lambda r: (r[0] + r[2] / 2, r[1] + r[3] / 2)
    pairs = [(mid(rect(nodes, "bc-overlay")), mid(rect(nodes, OVERLAY_SHAPE))) for _, nodes in fs if rect(nodes, "bc-overlay") and rect(nodes, OVERLAY_SHAPE)]
    off = max((max(abs(c[0] - s[0]), abs(c[1] - s[1])) for c, s in pairs), default=None)
    check("bar-center.overlay.content-moves-with-the-pill", len(pairs) >= 4 and off is not None and off < 1, {"frames with both": len(pairs), "most apart (pt)": off})

    # A press on the pill takes nothing.
    before = node(a, "bc-overlay")
    click(a, "bc-overlay")
    after = node(a, "bc-overlay")
    check("bar-center.overlay.press-takes-nothing", not any(str(i).startswith("bc-overlay") for i in focused(a))
          and before.get("label") == after.get("label"), [focused(a), before.get("label"), after.get("label")])
    pointer_away(a)

    # Another kind while it is out: the content and its name change in place, one pill.
    record(a)
    a.inspect.act("bc-brightness", "press")
    renamed = wait_for(lambda: node(a, "bc-overlay").get("label") == "Brightness, 81%")
    fs = frames(a, 0.5)
    one = statuses(a)
    rects = [rect(nodes, OVERLAY_SHAPE) for _, nodes in fs if rect(nodes, OVERLAY_SHAPE)]
    moved = max((max(abs(r[i] - REST[i]) for i in range(4)) for r in rects), default=None)
    check("bar-center.overlay.in-place", bool(renamed) and len(one) == 1 and len(rects) >= 2 and moved is not None and moved < 0.5,
          {"renamed": bool(renamed), "statuses": one, "frames": len(rects), "most off rest (pt)": moved})

    # Its time over (1.5 s after the last change), it goes back and is gone.
    record(a)
    gone = wait_for(lambda: not node(a, "bc-overlay"), tries=30)
    fs = frames(a, 0.8)
    check("bar-center.overlay.leaves", bool(gone) and holds(a) == "rest" and bool(fs) and not rect(fs[-1][1], OVERLAY_SHAPE),
          {"status gone": bool(gone), "holds": holds(a), "frames": len(fs)})


def panel_checks(a):
    # The panel held out, as the entry's switch does; a change then shows in its lower row.
    a.inspect.act("bc-hold", "press")
    out = wait_for(lambda: holds(a) == "panel")
    time.sleep(0.6)
    a.inspect.idle(5)
    record(a)
    a.inspect.act("bc-volume", "press")
    row = wait_for(lambda: node(a, "bc-footer-change"))
    fs = frames(a, 0.6)
    pill = [ms for ms, nodes in fs if out_under_bar(nodes, OVERLAY_SHAPE)]
    panel = all(out_under_bar(nodes, PANEL_SHAPE) for _, nodes in fs)
    check("bar-center.panel.lower-row", bool(out) and bool(row) and row.get("role") == "status" and row.get("label") == "Volume, 69%"
          and not node(a, "bc-overlay") and not pill and panel and len(fs) >= 2,
          {"panel out": bool(out), "row": row and [row.get("role"), row.get("label")], "pill out in frames": len(pill), "panel out in every frame": panel})
    # Letting the panel go ends the change it showed: the pill does not come out for it after.
    record(a)
    a.inspect.act("bc-hold", "press")
    rest = wait_for(lambda: holds(a) == "rest", tries=20)
    fs = frames(a, 0.6)
    pill = [ms for ms, nodes in fs if out_under_bar(nodes, OVERLAY_SHAPE)]
    check("bar-center.panel.closing-ends-it", bool(rest) and not node(a, "bc-overlay") and not node(a, "bc-footer-change") and not pill,
          {"rest": bool(rest), "status": bool(node(a, "bc-overlay")), "pill out in frames": len(pill)})


def pointer_checks(a):
    # The pill out, then the pointer over the indicator: the pill goes back, then the panel.
    a.inspect.act("bc-brightness", "press")
    wait_for(lambda: node(a, "bc-overlay"))
    time.sleep(0.5)
    a.inspect.idle(5)
    record(a)
    x, y = centre(a, "bc-now-playing-item")
    pointer("move", int(x), int(y))
    panel = wait_for(lambda: holds(a) == "panel", tries=20)
    fs = frames(a, 0.8)
    order = [("pill" if out_under_bar(nodes, OVERLAY_SHAPE) else "") + ("panel" if out_under_bar(nodes, PANEL_SHAPE) else "") for _, nodes in fs]
    compact = [k for i, k in enumerate(order) if k and (i == 0 or k != order[i - 1])]
    check("bar-center.pointer.sends-pill-back", bool(panel) and not node(a, "bc-overlay") and compact[:1] == ["pill"] and compact[-1:] == ["panel"],
          {"holds": holds(a), "status": bool(node(a, "bc-overlay")), "under the bar, in order": compact})
    pointer_away(a)
    wait_for(lambda: holds(a) == "rest", tries=20)


def main():
    watch = f"bc-overlay,{OVERLAY_SHAPE},{PANEL_SHAPE},{TEXT}*"
    a = App(bundle=os.path.join(HERE, "app", "dist", "barCenter.mjs"), size="1000x400", env={"KIT_WATCH_DRAWN": watch})
    try:
        a.wait_first_frame()
        a.wait_sockets()
        a.inspect.idle(5)
        time.sleep(0.3)
        pointer_away(a)
        title_checks(a)
        overlay_checks(a)
        panel_checks(a)
        pointer_checks(a)
        both = [ms for ms, nodes in seen_frames if out_under_bar(nodes, OVERLAY_SHAPE) and out_under_bar(nodes, PANEL_SHAPE)]
        check("bar-center.exclusive", len(seen_frames) >= 20 and not both, {"frames": len(seen_frames), "both out": len(both)})
    finally:
        a.stop()
    sys.exit(len(failures))


if __name__ == "__main__":
    main()
