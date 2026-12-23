"""Trial only (T973), never to land: the swipe prototype on macOS. The entry in a window of its own,
strokes posted through the system as a trackpad sends them; then the focused canvas opens on it."""
import json, os, shutil, subprocess, sys, tempfile, time
HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import back_forward as bf
from back_forward import KIT, Window, check, failures, find, not_judged, unjudged, wait_for

bf.BUNDLE = os.path.join(HERE, "app", "dist", "swipeTrial.mjs")
bf.SIZE = "860x640"
OUT = os.environ.get("KIT_CI_LOGS") or os.path.join(KIT, "tests", "results")
BEGAN, CHANGED, ENDED = 1, 2, 4


def stroke(total, steps=20, ms=12, dy=0.0, back=0.0, rest=0.1, glide=True):
    """The fingers right by `total` points and down by `dy`, maybe back again, a rest, the lift, and the
    system's momentum after it."""
    t, out = 0.0, []
    for i in range(steps):
        out.append([t, total / steps, dy / steps, BEGAN if i == 0 else CHANGED, 0]); t += ms / 1000
    for i in range(steps if back else 0):
        out.append([t, -back / steps, 0, CHANGED, 0]); t += ms / 1000
    t += rest
    out.append([t, 0, 0, ENDED, 0]); t += 0.005
    if glide:
        v = (total - back) / steps
        for i in range(25):
            out.append([t, v * 0.85 ** i, 0, 0, 1 if i == 0 else 2]); t += 0.008
        out.append([t, 0, 0, 0, 3])
    return out


def on(a, tool, pointer):
    root = lambda: a.inspect.tree()

    def page():
        t = root()
        return next((i for i in range(8) if find(t, f"swipe-page-{i}")), None)

    def said():
        n = find(root(), "swipe-result")
        return n and (n.get("label") or n.get("value"))

    def at(id, dy=0.5):
        x, y, w, h = find(root(), id)["bounds"]
        pointer.move(x + w / 2, y + h * dy)
        return pointer.at

    def go(where, events):
        subprocess.run([tool, *map(str, where), json.dumps(events)], check=True, timeout=30)
        time.sleep(0.9)
        a.inspect.idle(6)

    def row():
        n = find(root(), f"swipe-page-{page()}-strip")
        return round(n["children"][0]["bounds"][0])

    body = lambda: at(f"swipe-page-{page()}", 0.85)
    strip = lambda: at(f"swipe-page-{page()}-strip")
    go(body(), stroke(260))
    if page() == 2 and "none yet" in (said() or ""):
        not_judged("swipe.mac.any", "no posted stroke reached the page", {"said": said()})
        return
    check("swipe.mac.back", page() == 1, {"page": page(), "want": 1, "said": said()})
    go(body(), stroke(-260))
    check("swipe.mac.forward", page() == 2, {"page": page(), "want": 2, "said": said()})
    go(body(), stroke(30, ms=16))
    check("swipe.mac.short", page() == 2, {"page": page(), "want": 2, "said": said()})
    go(body(), stroke(90, steps=6, ms=8, rest=0))
    check("swipe.mac.quick-goes-one-page", page() == 1, {"page": page(), "want": 1, "said": said()})
    go(body(), stroke(260, back=230))
    check("swipe.mac.taken-back", page() == 1, {"page": page(), "want": 1, "said": said()})
    before = row()
    go(strip(), stroke(-200))
    after = row()
    check("swipe.mac.row-scrolls", page() == 1 and after < before - 100, {"page": page(), "row": [before, after]})
    go(strip(), stroke(900, steps=40, glide=False))
    check("swipe.mac.row-to-its-start", page() == 1 and row() == before, {"page": page(), "row": row(), "want": before})
    go(strip(), stroke(260))
    check("swipe.mac.row-at-its-start-goes-back", page() == 0, {"page": page(), "want": 0, "said": said()})
    # A stroke with the fingers still down, to look at.
    go(body(), stroke(-260))
    held = stroke(-260, glide=False)
    subprocess.run([tool, *map(str, body()), json.dumps(held[:-1])], check=True, timeout=30)
    subprocess.run(["screencapture", "-x", os.path.join(OUT, "swipe-mac-held.png")], timeout=20)
    before = page()
    go(pointer.at, [[0, 0, 0, ENDED, 0]])
    check("swipe.mac.held-then-lifted", before is not None and page() == before + 1, {"page": page(), "want": (before or 0) + 1, "said": said()})
    lines = [l for l in a.log().splitlines() if "rror" in l]
    check("swipe.mac.log", not lines, {"errors": lines[:4]})


def canvas(work):
    """The focused canvas on the two entries, as the preview opens it (apps/canvas/dev/focus-mac)."""
    sock = bf.inspect_path(os.path.relpath(os.path.join(work, "f.sock"), KIT))
    log = os.path.join(OUT, "swipe-canvas.log")
    env = dict(os.environ, KIT_INSPECT=sock, KIT_CANVAS_MODE="focus", KIT_CANVAS_DARK="1", KIT_CANVAS_CONTROL=os.path.relpath(os.path.join(work, "f.c"), KIT),
               KIT_CANVAS_STATE=os.path.join(work, "state.json"), TASK_TOOL=os.path.join(KIT, "..", "tools", "task"),
               KIT_CANVAS_FOCUS=json.dumps({"tid": "T548", "folder": os.path.abspath(os.path.join(KIT, "..", "tasks")),
                                            "entries": ["Back by a swipe: to try", "Back by a swipe: the looks, held"]}))
    with open(log, "w") as f:
        p = subprocess.Popen([bf.NODE, "packages/canvas/node/cli.mjs", "dev", "apps/prototypes/back-swipe", "--size", "1000x640"], cwd=KIT, env=env, stdout=f, stderr=subprocess.STDOUT)
    try:
        text = lambda: open(log, errors="replace").read()
        drew = wait_for(lambda: '"first-frame"' in text() or p.poll() is not None, 60, 0.1) and p.poll() is None
        i = drew and bf.Inspect(sock)
        shown = drew and wait_for(lambda: find(i.tree(), "swipe-page-2"), 10, 0.2)
        check("swipe.mac.canvas-opens", bool(shown), {"drew": bool(drew), "log": None if shown else text()[-900:]})
    finally:
        p.terminate()
        try:
            p.wait(5)
        except subprocess.TimeoutExpired:
            p.kill()


def main():
    os.chdir(KIT)  # the sockets' paths are from here
    os.makedirs(os.path.join(KIT, "build"), exist_ok=True)
    work = tempfile.mkdtemp(prefix="sw-", dir=os.path.join(KIT, "build"))
    a = None
    try:
        tools = {}
        for name, src in (("pointer", bf.POINTER_SRC), ("stroke", os.path.join(HERE, "swipe_stroke.swift"))):
            tools[name] = os.path.join(work, name)
            r = subprocess.run(["swiftc", "-O", "-o", tools[name], src], capture_output=True, text=True)
            if r.returncode:
                check("swipe.mac.helper", False, {"of": name, "error": r.stderr[-900:]})
                return 1
        a = Window(work, {})
        hand = bf.MacPointer(tools["pointer"], a.p.pid)
        hand.run("activate", a.p.pid)
        on(a, tools["stroke"], hand)
        subprocess.run(["screencapture", "-x", os.path.join(OUT, "swipe-mac.png")], timeout=20)
    except Exception as e:
        check("swipe.mac.run", False, {"error": repr(e), "app": a and a.log()[-800:]})
    finally:
        if a:
            a.stop()
    try:
        canvas(work)
    except Exception as e:
        check("swipe.mac.canvas-opens", False, {"error": repr(e)})
    shutil.rmtree(work, ignore_errors=True)
    return 1 if failures else 2 if unjudged else 0


if __name__ == "__main__":
    sys.exit(main())
