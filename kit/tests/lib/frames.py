"""What is drawn between an action and the picture it settles on, for the checks that a change's
first frame is its settled frame (D70; docs/backend.md, "Motion").

From the action until the window is idle, the window is sampled as fast as the inspect interface
answers (every 30 to 60 ms on the build machine): its picture (`snapshot`), the elements not at
rest (`unsettled`: entering, leaving, or with any change playing), and the frame counter. An entrance, exit or move of the design's lasts 150 ms or more, nine
frames at 60 Hz, so it cannot fall between two samples. The rule each sample must keep:

- nothing is unsettled, except what is declared as moving on purpose (a caret, a spinner, and
  everywhere the overlay scroll bar);
- its picture is the picture before the action or the settled picture, nothing in between,
  outside where the declared elements were drawn; or, for a click, the picture the window rests
  on while the button is held, or between two clicks (below).

The renderer's own clock cannot be held in a window (its virtual clock is for headless runs), so
samples are in wall time; each says which frame it saw.

Used by tests/conformance/first_frame.py (every canvas entry) and the prototypes' behaviour checks.
Linux, in the headless session (tests/lib/session.sh)."""
import json, os, subprocess, threading, time

from kitapp import SESSION, centre, line_call, pointer

INPUT = os.path.join(os.path.dirname(os.path.abspath(__file__)), "input.sh")


# Input that returns as soon as it is sent (the behaviour checks' helpers wait after it, which
# would let an entrance play before the first sample).
def key(*names):
    subprocess.run([INPUT, "key", *names], check=True, timeout=10)


def typed(text):
    subprocess.run([INPUT, "type", text], check=True, timeout=10)


# A click as a person makes one: the button held about 100 ms, and as long between the two clicks
# of a double click. A press and a release sent together, with no time between them, is no
# pointer's. Input is handled in order with the app's answers (T444, docs/threads.md): the app is
# given the release once it has answered the press, so the press's own state is drawn (a row
# selected, a button pressed), as a person sees it for the time the button is down. So a click
# is sampled through, and the pictures the window rests on while the button is held or between
# two clicks (each taken once the app has answered that step) are the click's own states: a
# sample equal to one of them is not "in between". Anything else (a half-laid-out folder, an old
# conversation under a new header) still is.
HELD_S = 0.1
# The watch in progress: its window, its name, and the pictures of the click's states.
_watching = {}


def _vinput(cmd):
    with open(os.path.join(SESSION, "vinput"), "w") as f:
        f.write(cmd + "\n")


def click(a, id=None, count=1):
    """Clicks `id` (or where the pointer is) `count` times, as a person does (`HELD_S`)."""
    if id is not None:
        x, y = centre(a, id)
        pointer("move", int(x), int(y))
    steps = [s for _ in range(count) for s in ("down", "up")]
    for i, step in enumerate(steps):
        t = time.monotonic()
        _vinput(step)
        if i + 1 == len(steps):
            break
        w = _watching.get("win")
        if w:
            # The state the window rests on until the next step: once the app has answered.
            w.call("idle", timeout=5)
            _watching["held"].append(w.shot(f"{_watching['name']}-held-{i + 1}"))
        time.sleep(max(0.0, HELD_S - (time.monotonic() - t)))


class Window:
    def __init__(self, sock, out):
        self.sock, self.out = sock, out
        os.makedirs(out, exist_ok=True)

    def call(self, op, wait=20, **kw):
        r = line_call(self.sock, dict(op=op, **kw), wait)
        if "error" in r:
            raise RuntimeError(f"{op}: {r['error']}")
        return r.get("ok")

    def shot(self, name):
        p = os.path.join(self.out, f"{name}.png")
        self.call("snapshot", path=p)
        return p


def pixels(path):
    from PIL import Image
    return Image.open(path).convert("RGBA")


def difference(a, b, ignore=()):
    """Pixels that differ between pictures a and b (paths), outside the rectangles `ignore`
    (device pixels, [x, y, w, h]): (count, bounding box [x0, y0, x1, y1] or None, largest channel
    difference)."""
    from PIL import ImageChops, ImageDraw
    ia, ib = pixels(a), pixels(b)
    if ia.size != ib.size:
        return (ia.size[0] * ia.size[1], [0, 0, *ia.size], 255)
    d = ImageChops.difference(ia, ib)
    if ignore:
        dr = ImageDraw.Draw(d)
        for x, y, w, h in ignore:
            dr.rectangle([x, y, x + w - 1, y + h - 1], fill=(0, 0, 0, 0))
    # Every channel: Pillow's default for an RGBA picture looks at alpha alone, which is the same
    # (opaque) in both, and so would find no difference at all.
    box = d.getbbox(alpha_only=False)
    if not box:
        return (0, None, 0)
    hist = d.convert("L").histogram()
    return (sum(hist[1:]), list(box), max(i for i, c in enumerate(hist) if c))


def rects(win, ids, scale=1.0):
    """Device-pixel rectangles, a little grown, of the elements `ids` as drawn now."""
    if not ids:
        return []
    d = win.call("drawn", ids=list(ids)) or {}
    out = []
    for v in d.values():
        if v:
            out.append(grown(v["bounds"], scale))
    return out


# What moves on purpose everywhere: the overlay scroll bar shows while a list scrolls or changes
# length and fades out after (docs/backend.md, "Scroll bar").
ALWAYS = ("scroll-bar",)


def declared(u, moving):
    """An unsettled element that moves on purpose: its id, or one of its ancestors' (by path
    segment), is in `moving` or ALWAYS."""
    segs = set((u.get("path") or "").split("/")) | {u.get("id")}
    return any(m in segs or f"{m}-scroll-area" in segs for m in (*moving, *ALWAYS))


def grown(b, scale):
    return [int(b[0] * scale) - 2, int(b[1] * scale) - 2, int(b[2] * scale) + 4, int(b[3] * scale) + 4]


def landed(a, act, settle=1.0):
    """Every drawn frame from `act` until the window is idle, of the nodes the app watches
    (`KIT_WATCH_DRAWN`, set when the app starts): the rule is that from the first frame that
    shows the change, every watched node is drawn where it ends (D70: nothing slides into place).
    Returns (ok, details)."""
    a.inspect.call("lists", record=True)
    act()
    a.inspect.call("idle", timeout=5)
    time.sleep(settle)
    rec = a.inspect.call("lists", record=False) or {}
    frames = [{k: tuple(round(x, 2) for x in v["rect"]) for k, v in f["nodes"].items()} for f in rec.get("drawn", [])]
    if not frames:
        return False, {"error": "no frames recorded (is KIT_WATCH_DRAWN set?)"}
    first, last = frames[0], frames[-1]
    # When no frame was drawn between the start of the recording and the action, the first
    # recorded frame already shows the change.
    changed = next((i for i, f in enumerate(frames) if f != first), 0)
    off = [(i, k, f.get(k), last.get(k)) for i, f in enumerate(frames[changed:], changed)
           for k in set(f) | set(last) if f.get(k) != last.get(k)]
    return not off, {"frames": len(frames), "changed_at": changed, "between": len({i for i, *_ in off}), "off": off[:6]}


def watch(win, act, name, moving=(), scale=1.0, most=3.0, still=0.25, least=0.0, scrolling=False, keep=False, through=False):
    """Runs `act` and samples the window until it has been idle and settled for `still` s (at
    least `least` s, for a change that comes later on its own, at most `most` s). Returns a
    summary: the samples that broke the rule, by kind, and the elements seen unsettled with
    their lowest opacity and whether they moved.

    `scrolling`: the action scrolls, so content moves on purpose and the pictures in between are
    not compared; an element drawn partly transparent (a row fading in as it enters) still
    breaks the rule.

    `through`: the action runs beside the sampling, so that a `click` is sampled through and its
    own states are known (above); the checks that click take it.

    `keep`: the summary also lists, under `kept`, each sample that broke the rule with the paths
    of its picture, of the picture sampled just before it (the one before the action, for the
    first sample) and of the settled one, which are left on disk for the caller to keep."""
    before = win.shot(f"{name}-before")
    f0 = win.call("frames")
    # With `through`, the action runs beside the sampling, so a click is sampled through.
    _watching.update(win=win, name=name, held=[])
    failed = []
    # When the action ended: the sampling's bounds (`most`, `least`) count from there.
    ended = []

    def acted():
        try:
            act()
        except BaseException as e:  # raised again below, on the caller's thread
            failed.append(e)
        finally:
            ended.append(time.monotonic())
    acting = threading.Thread(target=acted)
    acting.start()
    if not through:
        acting.join()
    t0 = time.monotonic()
    samples, n = [], 0
    calm_since = None
    # Where something declared was drawn while it moved: its pixels are not compared.
    ignore = []

    def since():
        return time.monotonic() - (ended[0] if ended else t0)
    while acting.is_alive() or since() < most:
        n += 1
        f = win.call("frames")
        uns = []
        for u in win.call("unsettled"):
            if declared(u, moving):
                ignore.append(grown(u["bounds"], scale))
            elif not scrolling or u.get("opacity", 1.0) < 0.999 or u.get("exiting"):
                uns.append(u)
        p = win.shot(f"{name}-{n:03}")
        samples.append({"t": round((time.monotonic() - t0) * 1000), "frame": f - f0, "unsettled": uns, "shot": p})
        if uns:
            calm_since = None
        elif calm_since is None:
            calm_since = time.monotonic()
        elif time.monotonic() - calm_since >= still and n >= 3 and since() >= least and not acting.is_alive():
            break
    acting.join()
    held = _watching.pop("held", [])
    _watching.clear()
    if failed:
        raise failed[0]
    win.call("idle", timeout=5)
    settled = win.shot(f"{name}-settled")
    ignore += rects(win, moving, scale)
    bad, elements, kept, wrong = [], {}, [], []
    for i, s in enumerate(samples):
        old = difference(s["shot"], before, ignore)[0] == 0
        diff = difference(s["shot"], settled, ignore)
        # A click's own state, the picture it rested on while held or between clicks.
        own = not old and diff[0] > 0 and any(difference(s["shot"], h, ignore)[0] == 0 for h in held)
        between = not old and diff[0] > 0 and not own and not scrolling
        for u in s["unsettled"]:
            k = u.get("id") or u.get("path")
            e = elements.setdefault(k, {"samples": 0, "min_opacity": 1.0, "moved": False, "path": u.get("path")})
            e["samples"] += 1
            e["min_opacity"] = min(e["min_opacity"], round(u.get("opacity", 1.0), 3))
            e["moved"] = e["moved"] or "target" in u
        wrong.append(bool(s["unsettled"] or between))
        if wrong[-1]:
            bad.append({"t": s["t"], "frame": s["frame"], "unsettled": len(s["unsettled"]),
                        "between": {"pixels": diff[0], "box": diff[1], "max": diff[2]} if between else None})
            kept.append({"sample": i + 1, "t": s["t"], "frame": s["frame"], "unsettled": s["unsettled"],
                         "between": bad[-1]["between"], "shot": s["shot"],
                         "previous": samples[i - 1]["shot"] if i else before, "settled": settled})
    # A sample's picture is kept when it broke the rule, or, with `keep`, comes just before one
    # that did.
    for i, s in enumerate(samples):
        if not wrong[i] and not (keep and i + 1 < len(samples) and wrong[i + 1]):
            os.remove(s["shot"])
    if not bad:
        for p in (before, settled, *held):
            os.remove(p)
    # The elements that moved, outermost first (a fading container lists every element in it).
    tops = sorted(elements.items(), key=lambda kv: len((kv[1]["path"] or "").split("/")))
    if bad:
        # Everything seen, beside the pictures kept.
        with open(os.path.join(win.out, f"{name}.json"), "w") as f:
            json.dump({"samples": [{k: v for k, v in s.items() if k != "shot"} for s in samples], "elements": elements}, f, indent=1)
    return {"ok": not bad, "samples": len(samples), "bad_samples": len(bad), "bad": bad[:6], **({"kept": kept} if keep else {}),
            "frames_seen": samples[-1]["frame"] if samples else 0,
            "elements": len(elements), "outermost": [{"id": k, **v} for k, v in tops[:6]]}
