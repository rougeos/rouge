"""What is drawn between an action and the picture it settles on, for the checks that a change's
first frame is its settled frame (D70; docs/backend.md, "Motion").

From the action until the window is idle, the window is sampled as fast as the inspect interface
answers (every 30 to 60 ms on the build machine): its picture (`snapshot`), the elements not at
rest (`unsettled`: entering, leaving, or with any change playing), and the frame counter. An entrance, exit or move of the design's lasts 150 ms or more, nine
frames at 60 Hz, so it cannot fall between two samples. The rule each sample must keep:

- nothing is unsettled, except what is declared as moving on purpose (a caret, a spinner, and
  everywhere the overlay scroll bar);
- its picture is the picture before the action or the settled picture, nothing in between,
  outside where the declared elements were drawn.

The renderer's own clock cannot be held in a window (its virtual clock is for headless runs), so
samples are in wall time; each says which frame it saw.

Used by tests/conformance/first_frame.py (every canvas entry) and the prototypes' behaviour checks.
Linux, in the headless session (tests/lib/session.sh)."""
import json, os, subprocess, time

from kitapp import centre, line_call, pointer

INPUT = os.path.join(os.path.dirname(os.path.abspath(__file__)), "input.sh")


# Input that returns as soon as it is sent (the behaviour checks' helpers wait after it, which
# would let an entrance play before the first sample).
def key(*names):
    subprocess.run([INPUT, "key", *names], check=True, timeout=10)


def typed(text):
    subprocess.run([INPUT, "type", text], check=True, timeout=10)


def click(a, id, count=1):
    x, y = centre(a, id)
    pointer("move", int(x), int(y))
    for _ in range(count):
        pointer("click")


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


def watch(win, act, name, moving=(), scale=1.0, most=3.0, still=0.25, least=0.0, scrolling=False, keep=False):
    """Runs `act` and samples the window until it has been idle and settled for `still` s (at
    least `least` s, for a change that comes later on its own, at most `most` s). Returns a
    summary: the samples that broke the rule, by kind, and the elements seen unsettled with
    their lowest opacity and whether they moved.

    `scrolling`: the action scrolls, so content moves on purpose and the pictures in between are
    not compared; an element drawn partly transparent (a row fading in as it enters) still
    breaks the rule.

    `keep`: the summary also lists, under `kept`, each sample that broke the rule with the paths
    of its picture, of the picture sampled just before it (the one before the action, for the
    first sample) and of the settled one, which are left on disk for the caller to keep."""
    before = win.shot(f"{name}-before")
    f0 = win.call("frames")
    act()
    t0 = time.monotonic()
    samples, n = [], 0
    calm_since = None
    # Where something declared was drawn while it moved: its pixels are not compared.
    ignore = []
    while time.monotonic() - t0 < most:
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
        elif time.monotonic() - calm_since >= still and n >= 3 and time.monotonic() - t0 >= least:
            break
    win.call("idle", timeout=5)
    settled = win.shot(f"{name}-settled")
    ignore += rects(win, moving, scale)
    bad, elements, kept, wrong = [], {}, [], []
    for i, s in enumerate(samples):
        old = difference(s["shot"], before, ignore)[0] == 0
        diff = difference(s["shot"], settled, ignore)
        between = not old and diff[0] > 0 and not scrolling
        for u in s["unsettled"]:
            k = u.get("id") or u.get("path")
            e = elements.setdefault(k, {"samples": 0, "min_opacity": 1.0, "moved": False, "path": u.get("path")})
            e["samples"] += 1
            e["min_opacity"] = min(e["min_opacity"], round(u.get("opacity", 1.0), 3))
            e["moved"] = e["moved"] or "target" in u
        wrong.append(bool(s["unsettled"] or between) or (keep and i == 1))  # TEMPORARY: forced failure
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
        for p in (before, settled):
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
