#!/usr/bin/env python3
"""A trial drive of the dock's prototype (T780), for the design round: it does with the pointer what a
person would, prints what was drawn on the way, and leaves a picture of each step. Not a check of the
suite: the checks are written once the look is settled (docs/design-rounds.md).

Linux, in the headless session, after building test/app/dock.tsx:

    python3 apps/prototypes/test/dock.py PICTURES_FOLDER"""
import os, subprocess, sys, time

from PIL import Image, ImageChops

HERE = os.path.dirname(os.path.abspath(__file__))
KIT = os.path.abspath(os.path.join(HERE, "..", "..", ".."))
sys.path.insert(0, os.path.join(KIT, "tests", "lib"))
sys.path.insert(0, os.path.join(KIT, "packages", "components", "test"))
from kitapp import App, centre, pointer, screenshot, window_rect  # noqa: E402
from behaviour import check, click, failures, key, node, wait_for, walk  # noqa: E402

OUT = sys.argv[1]
MESSAGES = "desktop-messages-1"
FILES = "desktop-files-1"
PICTURE = "dock-window-messages-1"


def ids(a):
    return [str(n.get("id")) for n in walk(a.tree()) if n.get("id")]


def shot(a, name):
    screenshot(a, os.path.join(OUT, f"{name}.png"))


def recorded(a, do, watched, settle=0.9):
    """`do()`, with every frame drawn meanwhile: each watched element's rect and opacity, by ms."""
    a.inspect.call("lists", record=True)
    a.inspect.present()
    do()
    time.sleep(settle)
    a.inspect.idle(5)
    a.inspect.present()
    run = a.inspect.call("lists", record=False) or {}
    frames = [(f["at"], f.get("nodes") or {}) for f in run.get("drawn") or []]
    out = {w: [(round(at - frames[0][0]), [round(v, 1) for v in n[w]["rect"]], round(n[w].get("opacity", 1), 2))
               for at, n in frames if w in n and n[w].get("rect")] for w in watched}
    for w, rows in out.items():
        moving = [r for i, r in enumerate(rows) if i == 0 or r[1:] != rows[i - 1][1:]]
        print(f"  {w}: {len(frames)} frames, {len(moving)} different")
        for r in moving[:3] + ([("...",)] if len(moving) > 9 else []) + moving[3:][-6:]:
            print("   ", *r)
    return out


def is_drawn(a, element):
    """In the next frame drawn. The tree of `ids` has no decoration (role none); a frame has it."""
    a.inspect.call("lists", record=True)
    a.inspect.present()
    time.sleep(0.3)
    frames = (a.inspect.call("lists", record=False) or {}).get("drawn") or []
    if not frames:
        raise SystemExit(f"no frame was drawn: whether {element} shows is not known")
    return element in (frames[-1].get("nodes") or {})


def bar_rows(a, name, card):
    """The first and the last row of the scroll bar at the card's end side, in points down from the
    card's top: what is on the screen now and no longer once the bar has faded. None if no bar was seen."""
    shot(a, name)
    time.sleep(1.6)
    shot(a, name + "-bar-gone")
    x, y, w, h = card
    strip = (round(x + w) - 14, round(y), round(x + w) - 1, round(y + h))
    seen, gone = (Image.open(os.path.join(OUT, n + ".png")).convert("RGB").crop(strip) for n in (name, name + "-bar-gone"))
    box = ImageChops.difference(seen, gone).convert("L").point(lambda v: 255 if v > 24 else 0).getbbox()
    return box and (box[1], box[3])


def frames_in(a, seconds):
    """How many frames are drawn in so long, with nothing asking for one."""
    a.inspect.call("lists", record=True)
    time.sleep(seconds)
    return len((a.inspect.call("lists", record=False) or {}).get("drawn") or [])


def away(a):
    """The pointer over the switches' row, far from the dock."""
    o = window_rect(a.p.pid)
    pointer("move", o["x"] + 60, o["y"] + 12)


def on_the_way(a, do, name, count=18, every=0.07):
    """Pictures of the display from `do()` on, one each `every` seconds."""
    o = window_rect(a.p.pid)
    do()
    t0 = time.time()
    for i in range(count):
        time.sleep(max(0, t0 + i * every - time.time()))
        at = round((time.time() - t0) * 1000)
        subprocess.run(["grim", "-l", "0", "-g", f"{o['x']},{o['y']} {o['width']}x{o['height']}", os.path.join(OUT, f"{name}-{i}-{at}ms.png")], timeout=10)


def is_front(a, window):
    """The window in front has no cover over it."""
    return f"{window}-cover" not in ids(a)


def main():
    a = App(bundle=os.path.join(HERE, "app", "dist", "dock.mjs"), size="1488x1012", env={"KIT_WATCH_DRAWN": "desktop-messages-1,dock,dock-files,dock-window-*,dock-photos-veil"})
    try:
        a.wait_first_frame()
        a.wait_sockets()
        time.sleep(1.5)
        shot(a, "01-start")

        print("minimize: the window goes to its picture in the dock")
        recorded(a, lambda: a.action(f"{MESSAGES}-minimize"), [MESSAGES, "dock", "dock-files"])
        check("dock.minimized", PICTURE in ids(a) and is_front(a, FILES), [i for i in ids(a) if "messages-1" in i][:4])
        shot(a, "02-minimized")

        print("a press on the picture brings it back")
        recorded(a, lambda: click(a, PICTURE), [MESSAGES, "dock"])
        shot(a, "03-back")

        on_the_way(a, lambda: a.action(f"{MESSAGES}-minimize"), "way-to-dock")
        time.sleep(0.6)
        on_the_way(a, lambda: a.action(PICTURE), "way-back")
        time.sleep(0.6)

        print("the name shows with the pointer on an icon, at once")
        x, y = centre(a, "dock-mail")
        pointer("move", int(x), int(y))
        check("dock.name", wait_for(lambda: "dock-mail-name" in ids(a)), [i for i in ids(a) if i.endswith("-name")])
        shot(a, "04-name")

        click(a, "dock-files")
        check("dock.press-front", wait_for(lambda: is_front(a, FILES)), is_front(a, MESSAGES))
        click(a, "dock-files")
        check("dock.second-press-nothing", is_front(a, FILES), is_front(a, MESSAGES))

        click(a, "dock-notes")
        time.sleep(0.2)
        shot(a, "05-notes-starting")
        check("dock.starts", wait_for(lambda: any(i.startswith("desktop-notes") for i in ids(a))), "window")
        shot(a, "06-notes-open")

        print("the name stays the app's name as it opens")
        click(a, "dock-photos")
        time.sleep(0.6)
        check("dock.name-while-opening", node(a, "dock-photos").get("label") == "Photos" and "dock-photos-name" in ids(a), node(a, "dock-photos").get("label"))
        shot(a, "06b-photos-opening")
        away(a)
        time.sleep(3.4)
        check("dock.not-late-yet", not is_drawn(a, "dock-photos-veil"), "no veil at 4 s")
        time.sleep(6.5)
        shot(a, "07-photos-late")
        check("dock.late", is_drawn(a, "dock-photos-veil") and node(a, "dock-photos").get("label") == "Photos", node(a, "dock-photos").get("label"))

        away(a)
        time.sleep(4)
        turning = frames_in(a, 1)
        time.sleep(6)
        still = frames_in(a, 2)
        check("dock.spinner-stops", turning > 2 and still <= 1, {"frames in 1 s as it turns": turning, "in 2 s after": still})
        shot(a, "07b-photos-still")

        x, y = centre(a, "dock-photos")
        pointer("move", int(x), int(y))
        pointer("rclick")
        time.sleep(0.4)
        shot(a, "08-photos-menu")
        check("dock.menu", any("menu" in i for i in ids(a)), [i for i in ids(a) if "photos" in i])
        click(a, "dock-photos-menu-quit")
        check("dock.force-quit", wait_for(lambda: not is_drawn(a, "dock-photos-veil")), "no veil")
        click(a, "dock-photos")
        time.sleep(7)
        check("dock.starts-anew", not is_drawn(a, "dock-photos-veil"), "not late 7 s after a second start")

        click(a, "dock-folder-downloads")
        opened = wait_for(lambda: "dock-panel-downloads" in ids(a))
        away(a)
        # At rest. The hairline is a point wide on each side at 1x, and the first line starts inside it. The
        # button is as wide as its words, so its place is rounded to a pixel: half a point here.
        time.sleep(1)
        x, y, w, h = node(a, "dock-panel-downloads").get("bounds")
        check("dock.folder", opened and [round(w), round(h)] == [466, 458], [w, h])
        bx, by, bw, bh = node(a, "dock-panel-downloads-files").get("bounds")
        tx, ty, _, th = node(a, "dock-panel-downloads-title").get("bounds")
        edges = {"button from the side": x + w - 1 - bx - bw, "button from the top": by - y - 1}
        check("dock.folder-first-line", round(tx - x - 1, 1) == 16 and all(abs(v - 10) <= 0.5 for v in edges.values()) and round(ty + th / 2 - by - bh / 2, 1) == 0, {"title from the side": tx - x - 1, **edges, "button": [bw, bh], "title's height": th})
        shot(a, "09-downloads")
        # A pressed item's fill, clear of the 4 points that a list fades at rest. Let go elsewhere: no press.
        top = node(a, "dock-panel-downloads-scroller").get("bounds")[1]
        check("dock.folder-same-room-round-the-button", abs((by - y - 1) - (top - by - bh)) <= 0.5, {"above": by - y - 1, "below, to the list": top - by - bh})
        room = node(a, "dock-panel-downloads-d1").get("bounds")[1] - top
        check("dock.folder-pressed-clear-of-fade", room >= 8, {"from the list's top to the item": room, "from the button to the item": top + room - by - bh})
        px, py = centre(a, "dock-panel-downloads-d1")
        pointer("move", int(px), int(py))
        pointer("down")
        time.sleep(0.3)
        shot(a, "09-downloads-pressed")
        away(a)
        pointer("up")
        time.sleep(0.3)
        px, py = centre(a, "dock-panel-downloads-d6")
        pointer("move", int(px), int(py))
        pointer("scroll", 150)
        time.sleep(1)
        moved = py - centre(a, "dock-panel-downloads-d6")[1]
        check("dock.folder-scrolls", moved > 60, {"moved up": moved})
        shot(a, "09-downloads-scrolled")
        # The bar at the list's end keeps clear of the card's corner: its tip 12.5 from the end for a corner of 18.
        card = node(a, "dock-panel-downloads").get("bounds")
        pointer("scroll", 4000)
        time.sleep(0.25)
        rows = bar_rows(a, "09-downloads-end", card)
        check("dock.folder-bar-clears-corner", rows is not None and 12 <= card[3] - 1 - rows[1] <= 14, {"bar's rows": rows, "from the card's end": rows and card[3] - 1 - rows[1]})
        pointer("scroll", -4000)
        time.sleep(0.25)
        rows = bar_rows(a, "09-downloads-start", card)
        check("dock.folder-bar-from-the-list-top", rows is not None and abs(rows[0] - (top - card[1])) <= 1, {"bar's rows": rows, "the list's top": top - card[1]})
        check("dock.folder-back-at-start", round(centre(a, "dock-panel-downloads-d6")[1] - py, 1) == 0, centre(a, "dock-panel-downloads-d6")[1] - py)
        x, y = centre(a, "dock-panel-downloads-d3")
        pointer("move", int(x), int(y) + 32)
        time.sleep(1.5)
        shot(a, "09-downloads-name-whole")
        check("dock.name-whole", "dock-panel-downloads-names-tip" in ids(a), [i for i in ids(a) if i.endswith("-tip")])
        away(a)
        a.inspect.call("appearance", dark=True)
        time.sleep(0.8)
        shot(a, "09-downloads-dark")
        key("Escape")
        a.action("dock-choose-folder-list")
        click(a, "dock-folder-downloads")
        away(a)
        time.sleep(0.8)
        shot(a, "09-downloads-list-dark")
        a.inspect.call("appearance", dark=False)
        time.sleep(0.4)
        shot(a, "09-downloads-list")
        check("dock.folder-list", "dock-folder-downloads-contents" in ids(a), [i for i in ids(a) if "contents" in i][:3])
        key("Escape")
        check("dock.folder-closed", wait_for(lambda: "dock-folder-downloads-contents" not in ids(a)), "closed")
        a.action("dock-choose-folder-grid")

        print("a folder with one file: the file in the middle of a card two files wide, or a card one file wide")
        for single, width in (("center", 242), ("narrow", 130)):
            a.action(f"dock-choose-single-{single}")
            # Read first: with a card open, the tree has nothing under it.
            icon = centre(a, "dock-folder-invoices")[0]
            click(a, "dock-folder-invoices")
            opened = wait_for(lambda: "dock-panel-invoices" in ids(a))
            away(a)
            time.sleep(1)
            x, y, w, h = node(a, "dock-panel-invoices").get("bounds")
            off = {i: round(centre(a, i)[0] - icon, 1) for i in ("dock-panel-invoices", "dock-panel-invoices-i1")}
            check(f"dock.one-file-{single}", opened and round(w) == width and all(abs(v) <= 1 for v in off.values()), {"card": [w, h], "from the icon's middle": off})
            shot(a, f"09e-one-file-{single}")
            if single == "narrow":
                bx, by, bw, bh = node(a, "dock-panel-invoices-files").get("bounds")
                tx, _, tw, _ = node(a, "dock-panel-invoices-title").get("bounds")
                edges = [bw, bh, x + w - 1 - bx - bw, by - y - 1]
                check("dock.one-file-icon-button", [round(v, 1) for v in edges] == [28, 28, 10, 10] and tx + tw <= bx - 9.5, {"width, height, from the side, from the top": edges, "title's end to the button": bx - tx - tw})
                bx, by = centre(a, "dock-panel-invoices-files")
                pointer("move", int(bx), int(by))
                check("dock.one-file-button-named", wait_for(lambda: "dock-panel-invoices-files-name-tip" in ids(a)), [i for i in ids(a) if i.endswith("-tip")])
                shot(a, "09e-one-file-narrow-named")
                click(a, "dock-panel-invoices-files")
            else:
                key("Escape")
            check(f"dock.one-file-{single}-closed", wait_for(lambda: "dock-panel-invoices" not in ids(a)), "closed")
        a.action("dock-choose-single-center")

        print("a drag by the title bar, and zoom by its button")
        click(a, "dock-files")
        before = node(a, FILES).get("bounds")
        o = window_rect(a.p.pid)
        x, y = o["x"] + before[0] + 380, o["y"] + before[1] + 22
        pointer("move", int(x), int(y))
        pointer("down")
        for i in range(1, 11):
            pointer("move", int(x + 12 * i), int(y + 6 * i))
        pointer("up")
        t0, seen = time.time(), []
        while time.time() - t0 < 2.5:
            seen.append((round((time.time() - t0) * 1000), [round(v, 1) for v in node(a, FILES).get("bounds")[:2]]))
            time.sleep(0.15)
        print("  after the release:", seen)
        g = (a.inspect.call("drags") or {}).get("last") or {}
        print("  the drag:", {k: g.get(k) for k in ("inputs", "shown", "delay")}, (g.get("stages") or {}).get("received-handled"), (g.get("stages") or {}).get("handled-committing"))
        after = node(a, FILES).get("bounds")
        check("dock.drag", [round(after[0] - before[0]), round(after[1] - before[1])] == [120, 60], [before, after])
        a.action(f"{FILES}-zoom")
        t0, seen = time.time(), []
        while time.time() - t0 < 1.5:
            seen.append((round((time.time() - t0) * 1000), [round(v, 1) for v in node(a, FILES).get("bounds")]))
            time.sleep(0.15)
        print("  after the zoom:", seen)
        check("dock.zoom-ends-above", node(a, FILES).get("bounds")[2:] == [1440, 784], node(a, FILES).get("bounds"))
        shot(a, "09b-zoomed")
        click(a, f"{FILES}-search") if f"{FILES}-search" in ids(a) else print("  no search", [i for i in ids(a) if i.startswith(FILES)][:12])
        a.action(f"{FILES}-zoom")
        time.sleep(0.6)

        print("turned back halfway: it goes on from where it is, with no jump")
        def there_and_back():
            a.action(f"{MESSAGES}-minimize")
            time.sleep(0.25)
            a.action("dock-messages")
        rows = recorded(a, there_and_back, [MESSAGES], settle=1.3)[MESSAGES]
        steps = [abs(b[1][2] - c[1][2]) for b, c in zip(rows, rows[1:])]
        check("dock.turned-back", is_front(a, MESSAGES) and rows[-1][1][2] == 760, {"widths": [r[1][2] for r in rows], "largest step": max(steps or [0])})

        print("hides, set from its own menu: the dock goes under the edge")
        x, y = centre(a, "dock-apps")
        pointer("move", int(x), int(y))
        pointer("rclick")
        time.sleep(0.4)
        shot(a, "09d-dock-menu")
        x, y = centre(a, "dock")
        click(a, "dock-apps-menu-hide")
        recorded(a, lambda: away(a), ["dock"])
        shot(a, "10-hidden")
        # The screen's last row of points: the view's padding, the switches, 900 points of screen.
        y = window_rect(a.p.pid)["y"] + 979
        print("the pointer at the edge calls it")
        recorded(a, lambda: pointer("move", int(x), int(y)), ["dock"])
        shot(a, "11-called")
        x, y = centre(a, "dock-calendar")
        pointer("move", int(x), int(y))
        time.sleep(0.8)
        check("dock.stays-under-pointer", "dock-calendar-name" in ids(a), node(a, "dock").get("bounds"))
        click(a, "dock-folder-invoices")
        away(a)
        time.sleep(1)
        check("dock.stays-with-a-folder-open", "dock-panel-invoices" in ids(a), node(a, "dock").get("bounds"))
        shot(a, "11b-called-folder")
        key("Escape")
        print("the folder closes with the pointer away, and the dock goes")
        time.sleep(1.2)
        shot(a, "12-left")
        print("  dock", node(a, "dock").get("bounds"))
    finally:
        a.stop()
    print(f"{len(failures)} not as meant: {failures}")
    return len(failures)


sys.exit(main())
