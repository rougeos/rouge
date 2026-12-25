#!/usr/bin/env python3
"""T1543, a trial that never lands: what a menu and a select of 60 rows do today in a window 300
points high, in the window and in a surface of their own. It judges nothing: it prints what a
pointer, the keys and a wheel reach, and keeps a picture of each."""
import os, sys, tempfile, time

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import overlay_surfaces as o  # noqa: E402
from compositor import ask, wait_for  # noqa: E402
from kitapp import find  # noqa: E402

BUNDLE = os.path.join(HERE, "app", "dist", "long_menus.mjs")
FILES = os.environ.get("KIT_JOB_FILES") or o.OUT
ESC, ENTER, END, HOME, DOWN = 1, 28, 107, 102, 108
MENUS = (("menu", "long", "long-menu"), ("select", "pick", "pick-list"))


def send(ctl, req):
    r = ask(ctl, req)
    if not r.get("ok", True):
        raise RuntimeError(f"{req}: {r}")
    return r


def keys(a, ctl, code, times=1):
    for _ in range(times):
        send(ctl, {"cmd": "test_key", "code": code})
        a.inspect.idle(3)


def open_(a, ctl, w, trigger, node):
    b = find(a.tree(), trigger)["bounds"]
    o.click(ctl, w["x"] + b[0] + b[2] / 2, w["y"] + b[1] + b[3] / 2)
    if not wait_for(lambda: o.is_open(a, node), 5, 0.05):
        raise RuntimeError(f"{node} did not open")
    time.sleep(0.5)
    o.settle(a)


def shut(a, ctl, node):
    if o.is_open(a, node):
        keys(a, ctl, ESC)
        wait_for(lambda: not o.is_open(a, node), 3)
    time.sleep(0.4)
    o.settle(a)


def rows(a, node):
    """Each row's bounds, in the window's points."""
    t = a.tree()
    got = {n: find(t, f"{node}-v{n}") for n in range(1, 61)}
    return {n: r["bounds"] for n, r in got.items() if r}


def picture(ctl, name):
    os.makedirs(FILES, exist_ok=True)
    open(os.path.join(FILES, name + ".png"), "wb").write(ask(ctl, {"cmd": "picture"})["png"])


def widths(a, node):
    """The menu's and its first row's widths, and the roles from the menu down to that row."""
    def chain(n, roles):
        if n.get("id") == f"{node}-v1":
            return roles + [n.get("role")]
        for c in n.get("children", []):
            got = chain(c, roles + [n.get("role")] if n.get("id") == node or roles else roles)
            if got:
                return got
        return None
    t = a.tree()
    m = find(t, node)
    return (m["bounds"][2] if m else None), find(t, f"{node}-v1")["bounds"][2], chain(t, [])


def first(a, node):
    """The trace's lines of the first opening: what was drawn, and what the scroll area was told."""
    ls = [l for l in o.lines(a, "kit:") if "t1543" in l or "overlay-first-frame" in l or "overlay-step" in l and " opened " in l]
    at = next((i for i, l in enumerate(ls) if "t1543 offset" in l), None)
    print(f"{node}: around the first offset told: {ls[max(0, at - 3):at + 5] if at is not None else ls[-5:]}", flush=True)


def run(work, surfaces):
    path = "surface" if surfaces else "window"
    comp, log, log_path, ctl, a = o.session(work, surfaces, bundle=BUNDLE, size="400x300")
    done = 0
    try:
        w = o.window(ctl)
        print(f"{path}: window at {w['x']},{w['y']}, screen {o.SCREEN}", flush=True)
        for kind, trigger, node in MENUS:
            tag = f"{path}-{kind}"
            open_(a, ctl, w, trigger, node)
            picture(ctl, tag + "-open")
            print(f"{tag}: menu width, row width, roles: {widths(a, node)}", flush=True)
            if kind == "menu":
                first(a, tag)
            r = rows(a, node)
            tb = find(a.tree(), trigger)["bounds"]
            if surfaces:
                p = o.placed(a)
                menu = [p["x"], p["y"], p["w"], p["h"]]
            else:
                menu = find(a.tree(), node)["bounds"]
            # What shows: inside the menu's own rect, and inside the window (or the screen).
            top = max(menu[1], -w["y"] if surfaces else 0)
            bottom = min(menu[1] + menu[3], o.SCREEN[1] - w["y"] if surfaces else 300)
            seen = [n for n, b in r.items() if b[1] + b[3] / 2 > top and b[1] + b[3] / 2 < bottom]
            print(f"{tag}: trigger={tb} menu={[round(v, 1) for v in menu]} rows_in_tree={len(r)} row1={r.get(1)} row40={r.get(40)} row60={r.get(60)}", flush=True)
            print(f"{tag}: rows whose centre shows: {seen[0] if seen else None}..{seen[-1] if seen else None} ({len(seen)})", flush=True)
            x = w["x"] + menu[0] + menu[2] / 2
            # The pointer at the last point that shows, then Return.
            send(ctl, {"cmd": "test_motion", "x": x, "y": w["y"] + bottom - 20})
            send(ctl, {"cmd": "test_motion", "x": x, "y": w["y"] + bottom - 12})
            time.sleep(0.4)
            keys(a, ctl, ENTER)
            print(f"{tag}: pointer at the bottom, Return: picked={o.readout(a, 'out-picked')}", flush=True)
            shut(a, ctl, node)
            # The wheel, ten notches down over the menu.
            open_(a, ctl, w, trigger, node)
            send(ctl, {"cmd": "test_motion", "x": x, "y": w["y"] + (top + bottom) / 2})
            before = rows(a, node).get(1)
            for _ in range(10):
                send(ctl, {"cmd": "test_scroll", "source": "wheel", "dy": 15.0, "v120_y": 120.0})
            time.sleep(0.6)
            o.settle(a)
            print(f"{tag}: wheel: row1 before={before} after={rows(a, node).get(1)}", flush=True)
            picture(ctl, tag + "-wheel")
            shut(a, ctl, node)
            # The arrows: Down 45 times, a picture, Return.
            open_(a, ctl, w, trigger, node)
            keys(a, ctl, HOME)
            keys(a, ctl, DOWN, 44)
            picture(ctl, tag + "-row45-by-keys")
            now = rows(a, node).get(45)
            keys(a, ctl, ENTER)
            print(f"{tag}: Home, Down x44 (row 45 at {now}, shown {top:.0f}..{bottom:.0f}), Return: picked={o.readout(a, 'out-picked')}", flush=True)
            shut(a, ctl, node)
            open_(a, ctl, w, trigger, node)
            keys(a, ctl, END)
            now = rows(a, node).get(60)
            keys(a, ctl, ENTER)
            print(f"{tag}: End (row 60 at {now}), Return: picked={o.readout(a, 'out-picked')}", flush=True)
            shut(a, ctl, node)
            done += 1
    finally:
        o.end(comp, log, log_path, a, path)
    return done


def main():
    work = tempfile.mkdtemp(prefix="long-menus-")
    done = run(work, False) + run(work, True)
    print(f"MEASURED: {done} of 4")
    return 0 if done == 4 else 1


if __name__ == "__main__":
    sys.exit(main())
