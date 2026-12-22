#!/usr/bin/env python3
"""Menus in a surface of their own: T535's spike (docs/proposals/overlay-surfaces.md).

Under our compositor, headless at scale 1 with its test input, the app of
test/app/overlaySurfaces.tsx in a 360x240 window, with a menu at the window's bottom right. Run
twice, on the same painter: once with the menu in the window as today, once with it in a popup of
its own (KIT_OVERLAY_SURFACES=1; the backend built with its `overlay-surfaces` feature and the
renderer's proposed patch popup-parent-state). Both with KIT_OVERLAY_TRACE=1, which prints when
each overlay's first frame is out.

What it reports, for each path:

- `os.<path>.leaves`: where the menu is, against the window (the popup only: it leaves the
  window at its bottom edge);
- `os.<path>.keys`: Down then Return picks the first row;
- `os.<path>.hover`: the pointer over the fourth row, then Return, picks it;
- `os.<path>.press`: a press on the second row picks it;
- `os.<path>.escape`: Escape closes it;
- `os.<path>.outside`: a press on a button of the window closes it, and the button is not pressed;
- `os.<path>.desktop`: a press on the desktop outside the window closes it;
- `os.<path>.longer`: rows added while it is open: it grows to show them;
- `os.<path>.submenu`: the context menu's submenu, at the window's right edge, leaves the window
  in a popup of the menu's popup, and stays inside it in the window;
- `os.<path>.submenu-press`: a press on a row of the submenu picks it and closes both;
- `os.<path>.closing`: the window closed with the menu open: the app ends cleanly;

Whether a popup's menu is open is read from the backend's trace (KIT_OVERLAY_TRACE: opened, then
not closed or dismissed since), never from the inspect tree: the window keeps a copy of the menu
to measure it, which takes no input and so is not in the tree. Read from the tree, every "it
closed" step of the popup path passed whatever the menu did (T535, 2026-12-22).
- MEASURE lines: from the press to the menu's first frame (TRIES tries), and the app's resident
  memory before and with the menu open.

The compositor's binary as for the painter's check (painter.py): KIT_COMPOSITOR, or
target/compositor/rouge-compositor. Each check prints PASS or FAIL with what it saw; the exit
status is the number of failures.

    python3 packages/components/test/overlay_surfaces.py   # after building test/app/overlaySurfaces.tsx"""
import json, os, re, shutil, signal, statistics, subprocess, sys, tempfile, time

HERE = os.path.dirname(os.path.abspath(__file__))
KIT = os.path.abspath(os.path.join(HERE, "..", "..", ".."))
sys.path.insert(0, HERE)
sys.path.insert(0, os.path.join(KIT, "tests", "lib"))
from behaviour import check, failures  # noqa: E402
from kitapp import App, find  # noqa: E402
from painter import COMPOSITOR, ask, rss_of, wait_for  # noqa: E402

BUNDLE = os.path.join(HERE, "app", "dist", "overlay_surfaces.mjs")
OUT = os.path.join(KIT, "tests", "results", "overlay-surfaces")
SCREEN = (1200, 800)
WINDOW = "360x240"
# As a part of the behaviour checks (parts/470-overlay-surfaces.sh): the checks' painter, fewer
# tries, and what the build or main does not have yet is UNJUDGED, not FAIL.
PART = os.environ.get("OS_PART") == "1"
TRIES = int(os.environ.get("OS_TRIES", "5" if PART else "20"))
PAINTER = os.environ.get("OS_PAINTER", "cpu" if PART else "gpu")
ESC, ENTER, DOWN = 1, 28, 108
MENU = "edge-menu"
CONTEXT = "edge-context-menu"


def lines(a, needle):
    return [l.strip() for l in open(a.err_path, errors="replace") if needle in l]


def fields(line):
    return {k: v for k, v in re.findall(r"(\w+)=(\S+)", line)}


def is_open(a, node=MENU):
    """In the window: the menu is in the tree. In a popup: the window's copy of the menu takes no
    input and is not in the tree, so the backend's trace says it: a popup opened and not closed
    or dismissed since."""
    if not getattr(a, "surfaces", False):
        return find(a.tree(), node) is not None
    state = {}
    for l in open(a.err_path, errors="replace"):
        m = re.search(r"kit: overlay-(step id=(\d+) opened|closed id=(\d+)|dismissed id=(\d+))", l)
        if m:
            if m.group(2):
                state[m.group(2)] = True
            else:
                state[m.group(3) or m.group(4)] = False
    return any(state.values())


def readout(a, id):
    n = find(a.tree(), id) or {}
    for k in ("label", "name", "text"):
        v = n.get(k)
        if isinstance(v, str) and "=" in v:
            return v.split("=", 1)[1]
    return json.dumps(n)[:120]


def session(work, surfaces):
    """Our compositor, and the app in it with the menu's path chosen."""
    path = "surface" if surfaces else "window"
    rt = os.path.join(work, path)
    os.mkdir(rt, 0o700)
    env = dict(os.environ, XDG_RUNTIME_DIR=rt, ROUGE_COMPOSITOR_TEST_INPUT="1")
    env.pop("WAYLAND_DISPLAY", None)
    env.pop("NOTIFY_SOCKET", None)
    log_path = os.path.join(rt, "compositor.log")
    log = open(log_path, "w")
    comp = subprocess.Popen([COMPOSITOR, "--headless", "--size", f"{SCREEN[0]}x{SCREEN[1]}", "--scale", "1", "--renderer", "pixman",
                             "--socket", path, "--control", "--no-shell-folders"], cwd=KIT, env=env, stdout=log, stderr=subprocess.STDOUT)
    ctl = os.path.join(rt, path + ".control")
    if not wait_for(lambda: os.path.exists(ctl), 15):
        raise RuntimeError("compositor did not start: " + open(log_path, errors="replace").read()[-1500:])
    app_env = {"XDG_RUNTIME_DIR": rt, "WAYLAND_DISPLAY": path, "KIT_OVERLAY_TRACE": "1", "KIT_OVERLAY_SURFACES": "1" if surfaces else "0"}
    a = App(bundle=BUNDLE, size=WINDOW, n=0, painter=PAINTER, cwd=KIT, env=app_env)
    a.surfaces = surfaces
    a.wait_first_frame(30)
    a.wait_sockets()
    a.inspect.idle(5)
    return comp, log, log_path, ctl, a


def end(comp, log, log_path, a, path):
    try:
        a.stop()
    except Exception:
        pass
    comp.send_signal(signal.SIGTERM)
    try:
        comp.wait(10)
    except subprocess.TimeoutExpired:
        comp.kill()
    log.close()
    os.makedirs(OUT, exist_ok=True)
    shutil.copy(log_path, os.path.join(OUT, f"compositor-{path}.log"))
    shutil.copy(a.err_path, os.path.join(OUT, f"app-{path}.err"))


def window(ctl):
    return wait_for(lambda: next((w for w in ask(ctl, {"cmd": "windows"}).get("windows", []) if w.get("mapped")), None), 10)


def click(ctl, x, y):
    r = ask(ctl, {"cmd": "test_click", "x": x, "y": y})
    if not r.get("ok", True):
        raise RuntimeError(f"test_click: {r}")


def key(ctl, code):
    ask(ctl, {"cmd": "test_key", "code": code})


def settle(a):
    try:
        a.inspect.idle(3)
    except Exception:
        pass


def open_menu(a, ctl, w, again=True):
    """Presses the trigger; returns (ms from the press to the first frame, the trace's line). A
    press that only gave the window back its focus (after one on the desktop) is made again."""
    b = find(a.tree(), "edge")["bounds"]
    n = len(lines(a, "overlay-first-frame"))
    t0 = time.time() * 1000
    click(ctl, w["x"] + b[0] + b[2] / 2, w["y"] + b[1] + b[3] / 2)
    got = wait_for(lambda: len(lines(a, "overlay-first-frame")) > n, 5, 0.005)
    if not got:
        if again and not is_open(a):
            return open_menu(a, ctl, w, False)
        return None, None
    line = lines(a, "overlay-first-frame")[n]
    f = fields(line)
    settle(a)
    if "wall" not in f or "ms" not in f:
        # A line another thread's output cut: the try is not counted.
        print(f"NOTE os: a trace line without its times: {line[:160]}", flush=True)
        return None, None
    f["t0"] = t0
    return float(f["wall"]) - t0, f


def steps(a, f):
    """Each traced step of the overlay's opening, in ms from the check's press: `press` (to the
    view that asked for it), then the backend's steps (view-relative) shifted by it."""
    out = {}
    for l in lines(a, f"overlay-step id={f['id']} "):
        g = fields(l)
        what = l.split(f"id={f['id']} ", 1)[1].split(" ", 1)[0]
        if what == "view" and "wall" in g:
            out["press"] = float(g["wall"]) - f["t0"]
        elif "ms" in g and what not in out:
            out[what] = float(g["ms"])
    out["first-frame"] = float(f["ms"])
    return out


def close_menu(a, ctl):
    if is_open(a):
        key(ctl, ESC)
        wait_for(lambda: not is_open(a), 3)
    settle(a)


def placed(a, id=None):
    """A popup's last place (the last popup's, without `id`), its x and y against the window."""
    ls = [l for l in lines(a, "overlay-placed") if id is None or f"id={id} " in l]
    if not ls:
        return None
    p = {k: float(v) for k, v in fields(ls[-1]).items() if k != "id"}
    # A popup of a popup is placed against its parent: rx and ry are against the window.
    p["x"], p["y"] = p.get("rx", p["x"]), p.get("ry", p["y"])
    return p


def opened_ids(a):
    return [fields(l)["id"] for l in lines(a, "overlay-step") if " opened " in l and "id" in fields(l)]


def submenu(a, ctl, w, surfaces, offsets):
    """Right-click near the window's bottom right edge: the context menu. The pointer on its
    Transformations item opens the submenu; across to it on the item's line (not through the
    safe triangle, which a popup does not know yet), then down to Make Upper Case, pressed."""
    seen = {}
    before = set(opened_ids(a))
    x, y = w["x"] + w["width"] - 30, w["y"] + w["height"] - 60
    for state in ("press", "release"):
        r = ask(ctl, {"cmd": "test_button", "x": x, "y": y, "state": state, "button": 273})
        if not r.get("ok", True):
            raise RuntimeError(f"test_button: {r}")
    wait_for(lambda: is_open(a, CONTEXT), 3)
    settle(a)

    def rect(id, n):
        if surfaces:
            # Only a popup opened by this step: never the edge menu's last place.
            p = placed(a, id) if id else None
            return [w["x"] + p["x"], w["y"] + p["y"], p["w"], p["h"]] if p else None
        node = find(a.tree(), n)
        return [w["x"] + node["bounds"][0], w["y"] + node["bounds"][1], node["bounds"][2], node["bounds"][3]] if node else None

    new = [i for i in opened_ids(a) if i not in before]
    menu = rect(new[0] if new else None, "edge-context-menu")
    seen["menu"] = menu
    if not surfaces and menu:
        t = a.tree()
        for n, k in (("edge-context-menu", "transform"),):
            m = find(t, n)["bounds"]
            b = (find(t, f"{n}-{k}") or {}).get("bounds")
            if b:
                offsets["ctx-transform"] = (b[0] + b[2] / 2 - m[0], b[1] + b[3] / 2 - m[1])
    if not menu or "ctx-transform" not in offsets:
        return seen
    dx, dy = offsets["ctx-transform"]
    row = (menu[0] + dx, menu[1] + dy)
    ask(ctl, {"cmd": "test_motion", "x": row[0], "y": row[1]})
    wait_for(lambda: (len(opened_ids(a)) > len(before) + 1) if surfaces else find(a.tree(), "edge-context-menu-transform-menu") is not None, 3)
    time.sleep(0.15)
    settle(a)
    new = [i for i in opened_ids(a) if i not in before]
    sub = rect(new[1] if len(new) > 1 else None, "edge-context-menu-transform-menu")
    seen["submenu"] = sub
    if not surfaces and sub:
        t = a.tree()
        m = find(t, "edge-context-menu-transform-menu")["bounds"]
        b = (find(t, "edge-context-menu-transform-menu-upper") or {}).get("bounds")
        if b:
            offsets["sub-upper"] = (b[0] + b[2] / 2 - m[0], b[1] + b[3] / 2 - m[1])
    if not sub or "sub-upper" not in offsets:
        return seen
    ux, uy = sub[0] + offsets["sub-upper"][0], sub[1] + offsets["sub-upper"][1]
    ask(ctl, {"cmd": "test_motion", "x": ux, "y": row[1]})
    time.sleep(0.15)
    ask(ctl, {"cmd": "test_motion", "x": ux, "y": uy})
    time.sleep(0.15)
    settle(a)
    click(ctl, ux, uy)
    wait_for(lambda: not is_open(a, CONTEXT), 3)
    settle(a)
    return seen


def menu_rect(a, w, surfaces):
    """The menu's content on the screen: the popup's place (its shadow's margin left out), or the
    in-window menu's bounds."""
    if surfaces:
        p = placed(a)
        if not p:
            return None
        return [w["x"] + p["x"], w["y"] + p["y"], p["w"], p["h"]]
    n = find(a.tree(), MENU)
    if not n:
        return None
    b = n["bounds"]
    return [w["x"] + b[0], w["y"] + b[1], b[2], b[3]]


def row_offsets(a):
    """Each row's centre, against the menu's top left, from the in-window menu's layout."""
    t = a.tree()
    m = find(t, MENU)["bounds"]
    out = {}
    for v in ("alpha", "bravo", "charlie", "delta", "echo"):
        for prefix in ("edge-menu-", "edge-"):
            n = find(t, prefix + v)
            if n:
                b = n["bounds"]
                out[v] = (b[0] + b[2] / 2 - m[0], b[1] + b[3] / 2 - m[1])
                break
    return out


def run(work, surfaces, offsets):
    path = "surface" if surfaces else "window"
    comp, log, log_path, ctl, a = session(work, surfaces)
    result = {"path": path}
    try:
        w = window(ctl)
        result["window"] = w
        if surfaces:
            bound = lines(a, "surfaces of their own")
            if PART and not bound:
                # Built without the backend's feature, which needs the renderer's proposed popup
                # patches (kit/patches/rune/proposed/): nothing of this path to judge.
                print("UNJUDGED os.surface: SKIPPED, the backend is built without its overlay-surfaces feature", flush=True)
                return result
            check(f"os.{path}.bound", bool(lines(a, "overlays in surfaces of their own: on")), bound[:1])
        # The press to the first frame, TRIES times; Escape closes it each time.
        times, builds, parts, escapes = [], [], [], 0
        for _ in range(TRIES + 3):
            if len(times) == TRIES:
                break
            ms, f = open_menu(a, ctl, w)
            if ms is None:
                close_menu(a, ctl)
                continue
            times.append(ms)
            builds.append(float(f["ms"]))
            parts.append(steps(a, f))
            key(ctl, ESC)
            if wait_for(lambda: not is_open(a), 3):
                escapes += 1
            settle(a)
        result["press_to_frame_ms"] = times
        result["build_to_frame_ms"] = builds
        if times:
            print(f"MEASURE os.{path}.press-to-first-frame: median {statistics.median(times):.1f} ms, min {min(times):.1f}, max {max(times):.1f}, n {len(times)}", flush=True)
            print(f"MEASURE os.{path}.view-to-first-frame: median {statistics.median(builds):.1f} ms, min {min(builds):.1f}, max {max(builds):.1f}", flush=True)
            # Where the time goes: the press to the view, then each step after the view.
            names = [k for k in ("press", "window-frame", "sized", "anchored", "opened", "first-frame") if any(k in p for p in parts)]
            medians = {k: statistics.median([p[k] for p in parts if k in p]) for k in names}
            print(f"MEASURE os.{path}.steps (medians, ms; press from the check's click, the others from the view): " + ", ".join(f"{k} {v:.1f}" for k, v in medians.items()), flush=True)
        check(f"os.{path}.opens", len(times) == TRIES, {"opened": len(times), "tries": TRIES, "log": lines(a, "kit: overlay")[-3:]})
        check(f"os.{path}.escape", escapes == len(times) and escapes > 0, {"closed": escapes, "of": len(times)})

        # Where it is, and the memory with it open, against the same app warm with it closed.
        time.sleep(0.3)
        rss_before = rss_of(a.p.pid)
        open_menu(a, ctl, w)
        time.sleep(0.3)
        rss_open = rss_of(a.p.pid)
        r = menu_rect(a, w, surfaces)
        result["menu"] = r
        result["placed"] = placed(a)
        result["rss_kb"] = {"before": rss_before, "open": rss_open}
        print(f"MEASURE os.{path}.rss: {rss_before} kB before, {rss_open} kB with the menu open ({(rss_open or 0) - (rss_before or 0):+d} kB)", flush=True)
        bottom = w["y"] + w["height"]
        right = w["x"] + w["width"]
        if surfaces:
            check(f"os.{path}.leaves", bool(r) and r[1] + r[3] > bottom + 1, {"menu": r, "window": [w["x"], w["y"], w["width"], w["height"]]})
        else:
            if not offsets:
                offsets.update(row_offsets(a))
            result["rows"] = dict(offsets)
            check(f"os.{path}.inside", bool(r) and r[1] + r[3] <= bottom + 1 and r[0] + r[2] <= right + 1, {"menu": r})
        result["right"], result["bottom"] = right, bottom

        # Keys: Down, Return picks the first row.
        key(ctl, DOWN)
        settle(a)
        key(ctl, ENTER)
        wait_for(lambda: not is_open(a), 3)
        settle(a)
        check(f"os.{path}.keys", readout(a, "out-picked") == "alpha" and not is_open(a), {"picked": readout(a, "out-picked"), "open": is_open(a)})

        # The pointer over the fourth row, then Return: the row the pointer highlighted.
        open_menu(a, ctl, w)
        r = menu_rect(a, w, surfaces)
        if r and "delta" in offsets:
            dx, dy = offsets["delta"]
            ask(ctl, {"cmd": "test_motion", "x": r[0] + dx, "y": r[1] + dy})
            time.sleep(0.15)  # a popup's runtime takes the motion on its own frame
            settle(a)
            key(ctl, ENTER)
            wait_for(lambda: not is_open(a), 3)
            settle(a)
        check(f"os.{path}.hover", readout(a, "out-picked") == "delta", {"picked": readout(a, "out-picked"), "menu": r, "row": offsets.get("delta")})
        close_menu(a, ctl)

        # A press on the second row.
        open_menu(a, ctl, w)
        r = menu_rect(a, w, surfaces)
        if r and "bravo" in offsets:
            dx, dy = offsets["bravo"]
            click(ctl, r[0] + dx, r[1] + dy)
            wait_for(lambda: not is_open(a), 3)
            settle(a)
        check(f"os.{path}.press", readout(a, "out-picked") == "bravo", {"picked": readout(a, "out-picked")})
        close_menu(a, ctl)

        # A press on a button of the window: it closes the menu and does not press the button.
        before = readout(a, "out-presses")
        # Read before the menu opens: an open modal menu leaves the rest of the window out of
        # the tree it reports.
        b = find(a.tree(), "behind")["bounds"]
        open_menu(a, ctl, w)
        click(ctl, w["x"] + b[0] + b[2] / 2, w["y"] + b[1] + b[3] / 2)
        wait_for(lambda: not is_open(a), 3)
        settle(a)
        check(f"os.{path}.outside", not is_open(a) and readout(a, "out-presses") == before,
              {"open": is_open(a), "presses": [before, readout(a, "out-presses")]})
        close_menu(a, ctl)

        # A press on the desktop, outside the window.
        open_menu(a, ctl, w)
        click(ctl, 10, 10)
        wait_for(lambda: not is_open(a), 3)
        settle(a)
        if PART and not surfaces and is_open(a):
            # Today's in-window menu stays open on a press on the desktop under our compositor.
            print(f"UNJUDGED os.{path}.desktop: still open, a fault on main (T560)", flush=True)
        else:
            check(f"os.{path}.desktop", not is_open(a), {"open": is_open(a), "window": [w["x"], w["y"]]})
        # The window's focus came back to it, if the press took it away.
        close_menu(a, ctl)

        # Rows added while it is open, with no press meanwhile: it grows to show them. The press
        # on Longer is the inspect interface's, made before the menu opens; the rows change 1.5 s
        # later (LONGER_AFTER_MS in the app).
        # The press on the desktop took the window's focus: the next press on the trigger only
        # gives it back (open_menu presses again, 5 s later). Take that press first, so that the
        # menu opens before the rows change.
        open_menu(a, ctl, w)
        close_menu(a, ctl)
        a.action("longer")
        _, f = open_menu(a, ctl, w)
        # Its height as it opened: in a popup, the popup's first placement (the check's settle
        # after opening can outlast the app's delay, on a fast painter).
        first = [l for l in lines(a, "overlay-placed") if f and f"id={f['id']} " in l + " "][:1] if surfaces else []
        h0 = float(fields(first[0])["h"]) if first else (menu_rect(a, w, surfaces) or [0, 0, 0, 0])[3]
        seen = []
        until = time.monotonic() + 4
        while time.monotonic() < until and (menu_rect(a, w, surfaces) or [0, 0, 0, 0])[3] <= h0 + 40:
            seen.append(is_open(a))
            time.sleep(0.2)
        time.sleep(0.3)
        settle(a)
        r1 = menu_rect(a, w, surfaces)
        h1 = (r1 or [0, 0, 0, 0])[3]
        check(f"os.{path}.longer", h1 > h0 + 40 and is_open(a), {"height": [h0, h1], "menu": r1, "open": is_open(a), "open-while-waiting": "".join("o" if x else "-" for x in seen), "wall": time.time() * 1e3})
        result["longer"] = [h0, h1]
        close_menu(a, ctl)

        # A submenu: the context menu's, at the window's right edge. In a popup of the menu's
        # popup, it leaves the window; in the window, it flips to stay inside.
        seen = submenu(a, ctl, w, surfaces, offsets)
        sub = seen.get("submenu")
        result["submenu"] = seen
        inside = bool(sub) and sub[0] >= w["x"] - 1 and sub[0] + sub[2] <= w["x"] + w["width"] + 1
        check(f"os.{path}.submenu", bool(sub) and (inside != surfaces), dict(seen, window=[w["x"], w["y"], w["width"], w["height"]]))
        check(f"os.{path}.submenu-press", readout(a, "out-picked") == "upper" and not is_open(a, CONTEXT), {"picked": readout(a, "out-picked"), "open": is_open(a, CONTEXT)})
        if is_open(a, CONTEXT):
            key(ctl, ESC)
            wait_for(lambda: not is_open(a, CONTEXT), 3)
        close_menu(a, ctl)
        open_menu(a, ctl, w)

        # The window closed with the menu open: the app ends, cleanly.
        t = time.monotonic()
        ask(ctl, {"cmd": "close", "id": w["id"]})
        try:
            code = a.p.wait(5)
        except subprocess.TimeoutExpired:
            code = None
        bad = [l for l in open(a.err_path, errors="replace") if "panicked" in l or "protocol error" in l.lower()]
        check(f"os.{path}.closing", code == 0 and not bad, {"status": code, "ms": round((time.monotonic() - t) * 1000), "log": bad[:2]})
    finally:
        end(comp, log, log_path, a, path)
    return result


def main():
    if not os.access(COMPOSITOR, os.X_OK):
        print(f"UNJUDGED os: SKIPPED, no compositor at {os.path.relpath(COMPOSITOR, KIT)} (KIT_COMPOSITOR)", flush=True)
        return 0
    offsets = {}
    results = []
    with tempfile.TemporaryDirectory(prefix="kit-os-") as work:
        for surfaces in (False, True):
            try:
                results.append(run(work, surfaces, offsets))
            except Exception as e:  # one path failing still reports the other
                check(f"os.{'surface' if surfaces else 'window'}.run", False, {"error": str(e)[:600]})
    os.makedirs(OUT, exist_ok=True)
    with open(os.path.join(OUT, "spike.json"), "w") as f:
        json.dump(results, f, indent=1)
    w = next((r for r in results if r["path"] == "window"), {})
    s = next((r for r in results if r["path"] == "surface"), {})
    if w.get("press_to_frame_ms") and s.get("press_to_frame_ms"):
        d = statistics.median(s["press_to_frame_ms"]) - statistics.median(w["press_to_frame_ms"])
        print(f"MEASURE os.difference: the popup's first frame {d:+.1f} ms after the in-window menu's (medians; {d / 16.7:+.2f} frames at 60 Hz)", flush=True)
    return len(failures)


if __name__ == "__main__":
    sys.exit(main())
