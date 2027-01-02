# A one-off walk through "Dock: the way there" (T3184) with a real pointer and real keys.
import json, os, subprocess, sys, time, traceback
from pathlib import Path
root = Path(__file__).resolve().parents[3]
kit = root / "kit"
sys.path.insert(0, str(kit / "tests" / "lib"))
from kitapp import App, centre, find, pointer
from driving import click, key, typed
from reading import walk

out = Path(os.environ["KIT_JOB_FILES"])
bundle = root / "build" / "walk-canvas.mjs"
bundle.parent.mkdir(exist_ok=True)
subprocess.run(["node", "--input-type=module", "-e",
    "import {bundleCanvas} from './packages/canvas/node/snapshot.mjs'; await bundleCanvas(['../apps/settings'], process.argv[1]); process.exit(0)",
    str(bundle)], cwd=kit, check=True, timeout=180)
# The focused canvas, as a design round opens it.
board = root / "build" / "walk-board"
board.mkdir(exist_ok=True)
env = {"KIT_LANG": "en", "KIT_CANVAS_MODE": "focus",
       "KIT_CANVAS_FOCUS": json.dumps({"tid": "T3184", "folder": str(board), "entries": ["Dock: the way there"]})}
app = App(bundle=str(bundle), cwd=str(root / "apps" / "settings"), size="1700x1180", env=env)
count = 0
S = "settings-dock-size"
KNOB = S + "-knob"

def node(id):
    return find(app.tree(), id)
def ids():
    return [n["id"] for n in walk(app.tree()) if n.get("id")]
def box(id):
    n = node(id)
    return n["bounds"] if n else None
def shown():
    dock, knob = box("sample-dock"), box(KNOB)
    # The slider says its value itself; the node is printed once, below.
    size = None
    if knob:
        value = node(KNOB).get("value")
        size = value.get("now", value.get("v")) if isinstance(value, dict) else value
        size = size if size is None else round(float(size))
    return {"size": size, "dock": dock and [round(dock[2]), round(dock[3])], "line": node("settings-dock-note") is not None,
            "hidden": node("sample-hidden") is not None, "sliderY": knob and round(knob[1]),
            "windowWidth": box("settings") and round(box("settings")[2])}
def step(name, good):
    global count
    count += 1
    time.sleep(0.6)
    app.inspect.idle(5)
    app.inspect.snapshot(str(out / f"{count:02d}-{name}.png"))
    now = shown()
    print("PASS" if good(now) else "FAIL", f"{count:02d}", name, now, flush=True)
def press(id):
    if node(id) is None:
        raise RuntimeError(f"no {id}; have {ids()}")
    click(app, id)
    time.sleep(0.5)
def drag(to):
    """Takes the knob and carries it to `to`, a share of the slider's width (past an end too)."""
    x, y = centre(app, KNOB)
    # The slider is 240 points wide and its knob 18: where its start is, from the value it says.
    start = x - 222 * (shown()["size"] - 32) / 40 - 9
    end = start + 240 * to
    pointer("move", int(x), int(y))
    pointer("down")
    for i in range(1, 13):
        pointer("move", int(x + (end - x) * i / 12), int(y))
        time.sleep(0.03)
    pointer("up")
    time.sleep(0.5)
def bar(size, apps):
    space = int(size / 4 + 0.5)
    return [apps * size + (apps + 1) * space, size + 2 * space]
def focused():
    return [n.get("id") for n in walk(app.tree()) if "focused" in (n.get("states") or [])]

try:
    app.wait_first_frame(); app.wait_sockets(); app.inspect.idle(5); time.sleep(4)
    print("NOTE sample ids", [i for i in ids() if i.startswith("sample")], flush=True)
    step("start-on-general", lambda s: s["size"] is None and s["dock"] == bar(48, 10))
    press("settings-area-dock")
    print("NOTE knob", node(KNOB), flush=True)
    step("dock-pressed-in-sidebar", lambda s: s["size"] == 48 and not s["line"])
    rest = shown()["sliderY"]
    drag(-0.3)
    step("dragged-to-smallest", lambda s: s["size"] == 32 and s["dock"] == bar(32, 10) and not s["line"])
    drag(1.3)
    step("dragged-to-largest", lambda s: s["size"] == 72 and s["dock"] == bar(72, 10) and not s["line"] and s["dock"][0] <= s["windowWidth"])
    drag(0.5)
    step("dragged-to-middle", lambda s: 50 <= s["size"] <= 54 and s["dock"] == bar(s["size"], 10))
    middle = shown()["size"]
    for i in range(40):
        key("Tab")
        if KNOB in focused():
            break
    print("NOTE focus after Tab", i + 1, focused(), flush=True)
    step("keyboard-on-slider", lambda s: KNOB in focused() and s["size"] == middle)
    for name, keys, want in (("arrow-left-3", ["Left"] * 3, middle - 3), ("arrow-right-1", ["Right"], middle - 2),
                             ("arrow-up-1", ["Up"], middle - 1), ("arrow-down-1", ["Down"], middle - 2),
                             ("key-home", ["Home"], 32), ("key-end", ["End"], 72), ("page-down", ["Next"], 62)):
        key(*keys)
        step(name, lambda s: s["size"] == want and s["dock"] == bar(want, 10))
    drag(0.5)
    press("settings-dock-hide")
    step("switch-on", lambda s: s["hidden"] and s["dock"] is None)
    press("settings-dock-hide")
    step("switch-off", lambda s: not s["hidden"] and s["dock"] == bar(middle, 10))
    room = [i for i in ids() if i.startswith("sample-room")]
    print("NOTE room ids", room, flush=True)
    press("sample-room-full")
    # Choosing Full draws the sample anew, at the size and on the page it starts with.
    step("full", lambda s: s["line"] and s["dock"] == bar(37, 20) and s["dock"][0] <= s["windowWidth"])
    kept = shown()["size"]
    drag(-0.3)
    step("full-smallest-fits-no-line", lambda s: s["size"] == 32 and s["dock"] == bar(32, 20) and not s["line"])
    drag(1.3)
    step("full-largest", lambda s: s["size"] == 72 and s["dock"] == bar(37, 20) and s["line"] and s["sliderY"] == rest and s["dock"][0] <= s["windowWidth"])
    press("sample-room-free")
    step("free-again", lambda s: not s["line"] and s["dock"] == bar(s["size"], 10))
    press("settings-area-general")
    step("back-to-general", lambda s: s["size"] is None)
    press("settings-search")
    typed("dock")
    step("searched-dock", lambda s: node("settings-area-dock") is not None and node("settings-area-general") is None)
    press("settings-area-dock")
    step("result-pressed", lambda s: s["size"] is not None)
except Exception as e:
    print("FAIL stopped", type(e).__name__, str(e)[:1500], traceback.format_exc().split("\n")[-4], flush=True)
    app.inspect.snapshot(str(out / "99-failed.png"))
finally:
    app.stop()
