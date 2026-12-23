"""Trial only (T629), never to land: the desktops prototype on macOS. The entry in a window of its own,
strokes posted through the system as a trackpad sends them; then the focused canvas opens on it."""
import json, os, shutil, subprocess, sys, tempfile, time
HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import back_forward as bf
from back_forward import KIT, Window, check, failures, find, not_judged, unjudged, wait_for

bf.BUNDLE = os.path.join(HERE, "app", "dist", "desktopsTrial.mjs")
bf.SIZE = "960x700"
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


def frames_after_lift(record, name):
    """What the app drew in the half second after the last lift, by the backend's recorder (scroll_record.rs). The
    holes are counted from the last frame before the lift, so a wait right after it is seen."""
    lines = [json.loads(l) for l in open(record).read().splitlines() if l.endswith("}")]
    lift = max((l["t"] for l in lines if l["k"] == "ev" and not l["os_momentum"]), default=None)
    ended = [l for l in lines if l["k"] == "enc"]
    drawn = [l for l in ended if l["outcome"] == "drawn"]
    if lift is None or not drawn:
        return f"NOTE {name}: the recorder has no stroke, or no frame"
    before = [l for l in drawn if l["t"] < lift][-1:]
    after = [l for l in drawn if lift <= l["t"] <= lift + 0.5]
    skipped = [l for l in ended if lift <= l["t"] <= lift + 0.5 and l["outcome"] == "skipped"]
    ms = lambda v: round(v * 1000, 1)
    gaps = [ms(y["t"] - x["t"]) for x, y in zip(before + after, after if before else after[1:])]
    settled = sorted(ms(y["t"] - x["t"]) for x, y in zip(after, after[1:]))
    half = lambda v: sorted(v)[len(v) // 2] if v else None
    work = lambda key: half([round(l[key], 1) for l in after if l.get(key) is not None])
    return (f"NOTE {name}: {len(after)} frames in 0.5 s after the lift, the first {ms(after[0]['t'] - lift) if after else None} ms after it, one every {half(settled)} ms; "
            f"longest hole {max(gaps, default=None)} ms, holes over 25 ms {[g for g in gaps if g > 25]}; skipped {len(skipped)} {sorted({l['skip'] for l in skipped})}; "
            f"the display's rate {round(after[0]['hz'], 1) if after and after[0]['hz'] else None}; each frame's own work: update {work('update')} ms, encode {work('encode')} ms")


def on(a, tool, pointer, record):
    root = lambda: a.inspect.tree()

    def words(n):
        return " ".join([n.get("label") or n.get("value") or "", *(words(c) for c in n.get("children", []))]).strip() if n else ""

    state = lambda: (words(find(root(), "desktops-app")), sum(1 for i in range(6) if find(root(), f"desktops-dot-{i}")))
    said = lambda: words(find(root(), "desktops-said"))

    def slots():
        t = root()
        return {i: round(find(t, f"desktops-desktop-{i}")["bounds"][0]) for i in range(5) if find(t, f"desktops-desktop-{i}")}

    def middle():
        x, y, w, h = find(root(), "desktops")["bounds"]
        pointer.move(x + w / 2, y + h / 2)
        return pointer.at

    def post(events):
        subprocess.run([tool, *map(str, middle()), json.dumps(events)], check=True, timeout=30)

    def case(name, want, events):
        before = state()
        post(events)
        time.sleep(1.0)
        a.inspect.idle(6)
        check(f"desktops.mac.{name}", state() == want and len(slots()) == 1, {"before": before, "after": state(), "want": want, "desktops": slots(), "said": said()})
        print(frames_after_lift(record, name), flush=True)

    case("far", ("Terminal", 3), stroke(-300))
    if state()[0] == "Notes" and "last swipe" not in said():
        not_judged("desktops.mac.any", "no posted stroke reached the row", {"said": said()})
        return
    case("back", ("Notes", 3), stroke(300))
    case("short", ("Notes", 3), stroke(-40, ms=20))
    case("quick-goes-one", ("Terminal", 3), stroke(-120, steps=6, ms=8, rest=0))
    case("quick-again", ("Mail", 3), stroke(-120, steps=6, ms=8, rest=0))
    case("to-the-empty-one", ("Files", 4), stroke(-300))
    post(stroke(-600, steps=40, glide=False)[:-1])
    subprocess.run(["screencapture", "-x", os.path.join(OUT, "desktops-mac-past-the-end.png")], timeout=20)
    gave, width = -next(iter(slots().values())), find(root(), "desktops")["bounds"][2]
    check("desktops.mac.gives-a-tenth-at-most", 20 < gave <= width / 10, {"points of black": gave, "the screen": width})
    case("past-the-end", ("Files", 4), [[0, 0, 0, ENDED, 0]])
    case("the-empty-one-goes", ("Mail", 3), stroke(300))
    case("quick-back", ("Terminal", 3), stroke(120, steps=6, ms=8, rest=0))

    def held(name):
        events = stroke(-200, glide=False)
        post(events[:-1])
        subprocess.run(["screencapture", "-x", os.path.join(OUT, f"{name}.png")], timeout=20)
        two = slots()
        case(f"{name}-then-lifted", ("Mail", 3), [[0, 0, 0, ENDED, 0]])
        check(f"desktops.mac.{name}", len(two) == 2, {"desktops": two})

    held("desktops-mac-held")

    def ids(n):
        return [(n.get("id"), n.get("label") or "")] + [i for c in n.get("children", []) for i in ids(c)]

    b = next((i for i, label in ids(root()) if i and label.startswith("B:")), None)
    a.inspect.act(b)
    a.inspect.idle(6)
    case("still-back", ("Terminal", 3), stroke(300))
    held("desktops-mac-still-held")
    case("still-quick-back", ("Terminal", 3), stroke(120, steps=6, ms=8, rest=0))
    lines = [l for l in a.log().splitlines() if "rror" in l]
    check("desktops.mac.log", not lines, {"errors": lines[:4]})


def canvas(work):
    """The focused canvas on the two entries, as the preview opens it (apps/canvas/dev/focus-mac)."""
    sock = bf.inspect_path(os.path.relpath(os.path.join(work, "f.sock"), KIT))
    log = os.path.join(OUT, "desktops-canvas.log")
    env = dict(os.environ, KIT_INSPECT=sock, KIT_CANVAS_MODE="focus", KIT_CANVAS_DARK="1", KIT_CANVAS_CONTROL=os.path.relpath(os.path.join(work, "f.c"), KIT),
               KIT_CANVAS_STATE=os.path.join(work, "state.json"), TASK_TOOL=os.path.join(KIT, "..", "tools", "task"),
               KIT_CANVAS_FOCUS=json.dumps({"tid": "T629", "folder": os.path.abspath(os.path.join(KIT, "..", "tasks")),
                                            "entries": ["Several desktops: to try", "Several desktops: held between two"]}))
    with open(log, "w") as f:
        p = subprocess.Popen([bf.NODE, "packages/canvas/node/cli.mjs", "dev", "apps/prototypes/several-desktops", "--size", "1000x640"], cwd=KIT, env=env, stdout=f, stderr=subprocess.STDOUT)
    try:
        text = lambda: open(log, errors="replace").read()
        drew = wait_for(lambda: '"first-frame"' in text() or p.poll() is not None, 60, 0.1) and p.poll() is None
        i = drew and bf.Inspect(sock)
        shown = drew and wait_for(lambda: find(i.tree(), "desktops-desktop-0"), 10, 0.2)
        check("desktops.mac.canvas-opens", bool(shown), {"drew": bool(drew), "log": None if shown else text()[-900:]})
    finally:
        p.terminate()
        try:
            p.wait(5)
        except subprocess.TimeoutExpired:
            p.kill()


def main():
    os.chdir(KIT)  # the sockets' paths are from here
    os.makedirs(os.path.join(KIT, "build"), exist_ok=True)
    work = tempfile.mkdtemp(prefix="sd-", dir=os.path.join(KIT, "build"))
    a = None
    try:
        tools = {}
        for name, src in (("pointer", bf.POINTER_SRC), ("stroke", os.path.join(HERE, "swipe_stroke.swift"))):
            tools[name] = os.path.join(work, name)
            r = subprocess.run(["swiftc", "-O", "-o", tools[name], src], capture_output=True, text=True)
            if r.returncode:
                check("desktops.mac.helper", False, {"of": name, "error": r.stderr[-900:]})
                return 1
        record = os.path.join(OUT, "desktops-mac-frames.jsonl")
        a = Window(work, {"KIT_SCROLL_RECORD": record})
        hand = bf.MacPointer(tools["pointer"], a.p.pid)
        hand.run("activate", a.p.pid)
        on(a, tools["stroke"], hand, record)
        subprocess.run(["screencapture", "-x", os.path.join(OUT, "desktops-mac.png")], timeout=20)
    except Exception as e:
        check("desktops.mac.run", False, {"error": repr(e), "app": a and a.log()[-800:]})
    finally:
        if a:
            a.stop()
    try:
        canvas(work)
    except Exception as e:
        check("desktops.mac.canvas-opens", False, {"error": repr(e)})
    shutil.rmtree(work, ignore_errors=True)
    return 1 if failures else 2 if unjudged else 0


if __name__ == "__main__":
    sys.exit(main())
