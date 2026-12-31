#!/usr/bin/env python3
"""How the menu bar gives out its room as its menus, its width and what plays change
(desktop/barTry.tsx, T606), in test/app/barRoom.tsx, with real input in a headless session, read
through our inspect interface and the backend's frame recorder (KIT_WATCH_DRAWN).

The owner, 2026-12-31: "Now playing moves eratically when the number of menu items changes."

- `bar-room.switch.song-moves-once`: a change of the menus moves the song at most once: one run of
  frames in one direction, not a series of places.
- `bar-room.switch.song-never-turns`: in no change does the song turn back.
- `bar-room.switch.no-wrong-frames`: in no frame is the song outside the way from its old place to
  its new one, gone while it is there before and after, or there when it is in neither; it rests
  over no menu's title, status icon or the clock; and the titles and icons are those of before or
  those of after, never something else. The frames in which it passes over one on its way (new
  menus are there at once, where it still is) are counted and printed, not failed.
- `bar-room.switch.song-kept`: while a song has a place before and after, it is never taken away.
- `bar-room.drag.no-flip`: as the slider narrows or widens the screen, the song never goes back to
  a look it has just left, and it rests over nothing.
- `bar-room.reduced.at-once`: with reduced motion the song is only ever at its old or new place.

    python3 apps/prototypes/test/bar_room.py [--strip]   # in the headless session (tests/lib/session.sh). Linux.

With KIT_JOB_FILES set, the figures are written there, and with --strip pictures of one switch
from a few menus to many and back.
"""
import json, os, re, subprocess, sys, time

HERE = os.path.dirname(os.path.abspath(__file__))
KIT = os.path.abspath(os.path.join(HERE, "..", "..", ".."))
sys.path.insert(0, os.path.join(KIT, "tests", "lib"))
sys.path.insert(0, os.path.join(KIT, "packages", "components", "test"))
from kitapp import App, centre, find, pointer, window_rect  # noqa: E402
from checks import check, failures  # noqa: E402
from driving import key  # noqa: E402
from reading import walk  # noqa: E402

SONG = "bar-desktop-center-now-playing-item"
# Beside a housing: its artwork before it and its level after it.
SIDES = ("bar-desktop-center-now-playing-art", "bar-desktop-center-now-playing-level")
TEXT = "bar-desktop-center-now-playing-text"
CLOCK = "desktop-clock"
TITLE = "bar-desktop-bar-"
ICONS = ("bar-desktop-wifi", "bar-desktop-volume", "bar-desktop-battery")
WATCH = "bar-desktop*,desktop-clock"
WIDEST, NARROWEST, STEP = 1480, 840, 20
WIDTHS = (1480, 1280, 1180, 1000, 840)
# A move smaller than this is the same place (a spring's last hair).
SAME = 0.5
# Two moving frames further apart than this are two moves.
STILL_MS = 120
# Further right of the screen's middle than this, the song is beside the status icons.
BESIDE = 60
# How far past the two places, or over a neighbor, is still in place.
SLACK = 1.0

figures = {"changes": [], "drags": []}


def record(a):
    a.inspect.call("lists", record=True)
    a.inspect.present()


def stop(a):
    a.inspect.idle(5)
    a.inspect.present()
    run = a.inspect.call("lists", record=False) or {}
    return [(f["at"], f.get("nodes") or {}) for f in run.get("drawn") or []]


def seen(nodes, id):
    n = nodes.get(id)
    if not n or not n.get("rect") or n["rect"][2] <= 0 or n.get("opacity", 1) <= 0.02:
        return None
    return n["rect"]


def state(nodes, origin):
    """What one frame shows in the bar, in points from the screen's start."""
    def box(id):
        r = seen(nodes, id)
        return None if r is None else (r[0] - origin, r[2])

    song = box(SONG)
    pieces = [b for b in [song] if b]
    sides = [box(id) for id in SIDES]
    if not song and all(sides):
        song = (sides[0][0], sides[1][0] + sides[1][1] - sides[0][0])
        pieces = sides
    titles = {k[len(TITLE):]: box(k) for k in nodes if k.startswith(TITLE) and not k.endswith(("-at", "-menu", "-live")) and box(k)}
    icons = {k.rsplit("-", 1)[1]: box(k) for k in ICONS if box(k)}
    text = any(k.startswith(TEXT) and seen(nodes, k) for k in nodes)
    return {"song": song, "pieces": pieces, "text": text, "titles": titles, "icons": icons, "clock": box(CLOCK)}


def same_places(a, b):
    return a.keys() == b.keys() and all(abs(a[k][0] - b[k][0]) <= SLACK and abs(a[k][1] - b[k][1]) <= SLACK for k in a)


def center(box):
    return box[0] + box[1] / 2


def overlaps(s):
    """What the song lies over: titles, icons, the clock."""
    others = dict(s["titles"], **s["icons"])
    if s["clock"]:
        others["clock"] = s["clock"]
    return [k for k, (ox, ow) in others.items() for x, w in s["pieces"] if min(x + w, ox + ow) - max(x, ox) > SLACK]


def movement(times, centers):
    """(turns, moves, the largest share of the whole way in one frame)."""
    turns, moves, way, last_sign, last_at, biggest = 0, 0, 0.0, 0, None, 0.0
    prev = None
    for at, c in zip(times, centers):
        if c is None:
            continue
        if prev is not None:
            d = c - prev
            if abs(d) > SAME:
                sign = 1 if d > 0 else -1
                way += abs(d)
                biggest = max(biggest, abs(d))
                if last_sign and sign != last_sign:
                    turns += 1
                if last_sign != sign or at - last_at > STILL_MS:
                    moves += 1
                last_sign, last_at = sign, at
        prev = c
    return turns, moves, (biggest / way if way else 0.0)


def judge(frames, origin):
    states = [state(n, origin) for _, n in frames]
    first, last = states[0], states[-1]
    times = [t for t, _ in frames]
    centers = [center(s["song"]) if s["song"] else None for s in states]
    turns, moves, share = movement(times, centers)
    ends = [s["song"] for s in (first, last)]
    wrong_song, wrong_bar, gone, over = 0, 0, 0, 0
    for s in states:
        box = s["song"]
        bad = False
        if box is None:
            if all(ends):
                gone += 1
                bad = True
        elif not any(ends):
            bad = True
        else:
            known = [center(e) for e in ends if e]
            if len(known) == 2 and not min(known) - SLACK <= center(box) <= max(known) + SLACK:
                bad = True
        over += bool(overlaps(s))
        wrong_song += bad
        is_before = same_places(s["titles"], first["titles"]) and same_places(s["icons"], first["icons"])
        is_after = same_places(s["titles"], last["titles"]) and same_places(s["icons"], last["icons"])
        wrong_bar += not (is_before or is_after)
    rests_over = bool(overlaps(last))
    wrong_song += rests_over
    # The song as it goes: each new (x, w, look) once.
    path = []
    for t, s in zip(times, states):
        p = None if not s["song"] else (round(s["song"][0]), round(s["song"][1]), "whole" if s["text"] else "small")
        if not path or path[-1][1] != p:
            path.append((round(t - times[0]), p))
    return {
        "frames": len(states), "turns": turns, "moves": moves, "biggest step": round(share, 2),
        "wrong song frames": wrong_song, "gone": gone, "over a neighbor": over, "wrong bar frames": wrong_bar,
        "from": path[0][1] if path else None, "to": path[-1][1] if path else None, "path": path,
    }


def origin_of(a):
    """The made-up screen's start, in the window's points: the menu bar's."""
    return find(a.tree(), "bar-desktop-menubar")["bounds"][0]


def change(a, name, act):
    origin = origin_of(a)
    record(a)
    act()
    time.sleep(0.9)
    out = judge(stop(a), origin)
    out["change"] = name
    figures["changes"].append(out)
    return out


def press(a, id):
    a.inspect.act(id, "press")


def settle(a, id):
    press(a, id)
    time.sleep(0.6)
    a.inspect.idle(5)


def width_of(a):
    """The screen's width, as the slider's line says it."""
    for n in walk(a.tree()):
        m = re.match(r"Screen, (\d+) points wide", str(n.get("label") or ""))
        if m:
            return int(m.group(1))
    return None


def set_width(a, width):
    a.inspect.act("bar-width-knob", "focus")
    time.sleep(0.2)
    now = width_of(a)
    if width == WIDEST:
        key("End")
    elif width == NARROWEST:
        key("Home")
    else:
        key(*(["Left" if width < now else "Right"] * (abs(width - now) // STEP)))
    time.sleep(0.6)
    a.inspect.idle(5)
    check(f"bar-room.width.{width}", width_of(a) == width, width_of(a))


def switches(a):
    for housing in ("none", "seen"):
        settle(a, f"bar-housing-{housing}")
        for width in WIDTHS:
            set_width(a, width)
            for playback in ("playing", "paused"):
                settle(a, f"bar-playback-{playback}")
                settle(a, "bar-menus-many")
                where = f"{housing} {width} {playback}"
                change(a, f"{where} many>few", lambda: press(a, "bar-menus-few"))
                change(a, f"{where} few>many", lambda: press(a, "bar-menus-many"))
    settle(a, "bar-housing-none")
    settle(a, "bar-playback-playing")


def look_of(nodes, origin):
    """Which of its looks the song has in a frame: gone, its artwork and level alone, whole in the
    middle of the screen, or whole beside the status icons."""
    s = state(nodes, origin)
    bar = seen(nodes, "bar-desktop-menubar")
    if not s["song"]:
        return s, "gone"
    if not s["text"]:
        return s, "small"
    # A spring trails the screen's edge a little as it is dragged: beside the icons is far off the middle.
    return s, "middle" if bar and center(s["song"]) - bar[2] / 2 < BESIDE else "end"


def drag(a, menus):
    """The knob dragged slowly to the narrow end and back."""
    settle(a, f"bar-menus-{menus}")
    set_width(a, WIDEST)
    track = 200  # the slider's width (barTry.tsx)
    for name, way in (("narrower", -1), ("wider", 1)):
        x, y = centre(a, "bar-width-knob")
        pointer("move", int(x), int(y))
        time.sleep(0.2)
        origin = origin_of(a)
        record(a)
        pointer("down")
        for dx in range(0, int(track) + 12, 2):
            pointer("move", int(x + way * dx), int(y))
            time.sleep(0.02)
        time.sleep(0.6)
        frames = stop(a)
        pointer("up")
        time.sleep(0.4)
        looks, over = [], 0
        for _, nodes in frames:
            s, look = look_of(nodes, origin)
            if not looks or looks[-1] != look:
                looks.append(look)
            over += bool(overlaps(s))
        flips = sum(1 for i in range(2, len(looks)) if looks[i] == looks[i - 2])
        rests_over = bool(overlaps(look_of(frames[-1][1], origin)[0]))
        figures["drags"].append({"rests over a neighbor": rests_over, "drag": f"{menus} {name}", "frames": len(frames), "width": width_of(a), "looks": looks, "flips": flips, "over a neighbor": over})


def reduced(a):
    settle(a, "bar-menus-many")
    set_width(a, WIDEST)
    a.inspect.call("reduced_motion", on=True)
    out = [change(a, f"reduced {name}", lambda id=id: press(a, id)) for name, id in (("many>few", "bar-menus-few"), ("few>many", "bar-menus-many"))]
    a.inspect.call("reduced_motion", on=None)
    between = [{"change": o["change"], "path": o["path"]} for o in out if len([p for p in o["path"] if p[1] not in (o["from"], o["to"])])]
    check("bar-room.reduced.at-once", not between, between)


def strip(a, folder):
    """Pictures of the bar while a switch plays, as fast as they can be taken."""
    settle(a, "bar-menus-few")
    set_width(a, WIDEST)
    o = window_rect(a.p.pid)
    b = find(a.tree(), "bar-desktop-menubar")["bounds"]
    region = f"{int(o['x'] + b[0])},{int(o['y'] + b[1])} {int(b[2])}x{int(b[3])}"
    for name, id in (("few-many", "bar-menus-many"), ("many-few", "bar-menus-few")):
        times = []

        def take(i):
            subprocess.run(["grim", "-t", "ppm", "-g", region, os.path.join(folder, f"{name}-{i:02d}.ppm")], check=True, timeout=10)

        take(0)
        start = time.time()
        press(a, id)
        for i in range(1, 16):
            take(i)
            times.append(round((time.time() - start) * 1000))
        figures.setdefault("strip", {})[name] = times
        time.sleep(0.8)


def main():
    app = App(bundle=os.path.join(HERE, "app", "dist", "barRoom.mjs"), size="1540x800", env={"KIT_WATCH_DRAWN": WATCH})
    folder = os.environ.get("KIT_JOB_FILES")
    try:
        app.wait_first_frame()
        app.wait_sockets()
        time.sleep(1.0)
        app.inspect.idle(5)
        if "--strip" in sys.argv and folder:
            strip(app, folder)
        switches(app)
        every = figures["changes"][:]
        for menus in ("many", "few"):
            drag(app, menus)
        reduced(app)
    finally:
        app.stop()
        if folder:
            with open(os.path.join(folder, "bar_room.json"), "w") as f:
                json.dump(figures, f, indent=1)

    def bad(name, holds):
        out = [{k: c[k] for k in ("change", name, "from", "to")} for c in every if not holds(c[name])]
        return {"changes": len(every), "wrong": len(out), "sum": sum(c[name] for c in every), "first": out[:5]}

    for c in figures["changes"]:
        print("CHANGE", c["change"], "| turns", c["turns"], "| moves", c["moves"], "| wrong song", c["wrong song frames"], "| gone", c["gone"],
              "| over", c["over a neighbor"], "| wrong bar", c["wrong bar frames"], "| step", c["biggest step"], "|", c["path"] if len(c["path"]) < 9 else c["path"][:9], flush=True)
    for d in figures["drags"]:
        print("DRAG", json.dumps(d), flush=True)
    moves = bad("moves", lambda v: v <= 1)
    check("bar-room.switch.song-moves-once", not moves["wrong"], moves)
    turns = bad("turns", lambda v: v == 0)
    check("bar-room.switch.song-never-turns", not turns["wrong"], turns)
    song = bad("wrong song frames", lambda v: v == 0)
    bar = bad("wrong bar frames", lambda v: v == 0)
    check("bar-room.switch.no-wrong-frames", not song["wrong"] and not bar["wrong"], {"song": song, "bar": bar})
    kept = bad("gone", lambda v: v == 0)
    check("bar-room.switch.song-kept", not kept["wrong"], kept)
    flips = [d for d in figures["drags"] if d["flips"] or d["rests over a neighbor"]]
    check("bar-room.drag.no-flip", not flips, flips)
    sys.exit(1 if failures else 0)


if __name__ == "__main__":
    main()
