#!/usr/bin/env python3
"""The blur cross-fade (src/crossFade.tsx; T318), read from drawn frames of
test/app/crossFade.tsx: texts and an element that change in place, between two words each.

Every frame the window draws records the layers, their boxes and their neighbors (the backend's
frame recorder, KIT_WATCH_DRAWN, read through the inspect request `lists`). A layer is
`<box>-<n>`, n counting the changes shown. The checks:

- `cross-fade.first-render`: a cross-fade mounted after the app's first frame, in an animated
  batch, is drawn at rest from its first frame: no layer fades, moves or leaves.
- `cross-fade.in-place`: a change ("Short" to "A much longer title") draws the old layer leaving
  and the new one arriving at once, crossing (a frame where both are partly drawn); the leaving
  layer stays where it stood in every frame, and the arriving one starts at the same place.
- `cross-fade.blur.leaving`, `.entering`, `.rest`: the leaving layer is drawn blurred in some
  frame, never more than 12 points, and not while it is still whole; the arriving one blurred
  while it fades in, sharp at the end; once settled nothing is blurred. `.trail`: the blur trails
  the fade (`blur-trail-3`, as the animated number's): in every frame of the change, each layer
  is drawn with its radius by size (an eighth of its smaller side, within 2 and 12 points) times
  (1 - opacity) cubed, within a quarter of a point. Printed: the blur at opacity 0.25, 0.5, 0.75.
- `cross-fade.resize.animated`: the box takes the new length on a spring, so the word after it
  slides (drawn at two places or more between its two rests); `.instant`: with resize instant it
  jumps (never drawn between them).
- `cross-fade.follow.*` (T532): what surrounds a cross-fade whose size changes follows it when its
  author gives the surrounding box the same spring (the core's rule: an element with no curve takes
  its parent's or a direct child's, nothing further). In a row centered in a 320 point box and
  given `motion-resize`, the row and the word on each side of the text, and the word after a box
  given the spring between the text and its row, each move on the text's curve, frame by frame:
  in every frame, the share of its way it has gone is within 0.1 of the share of its way the
  text's box has grown, and at least two frames are between its rests. Without the spring
  (`.today.*`) the same numbers are printed and not judged: the row and what is in it jump.
- `cross-fade.align`: in a 320 point box, the arriving text starts at the box's start, is
  centered in it, or ends at its end, in every frame of a change.
- `cross-fade.keeps.*` (T545): a text whose box is only as wide as it, centered in a 320 point bar
  (a window's title; `.center`) or at the end of one (`.end`), the box at once or on a spring
  (`.spring`), changed to a longer text and back (`.longer`, `.shorter`). In every frame, the
  middle (or the end) of every text drawn, the leaving one and the arriving one, is within half a
  point of the bar's. Printed: the farthest each strays. `.seeded.*`: the centered one with no
  `align` must stray by more than 10 points: the check sees the fault.
- `cross-fade.element`: an element keyed by contentKey (a square, then a card twice as wide):
  the two layers cross, and the word after it slides.
- `cross-fade.flood`, `.every-frame`: 200 changes in a second, and one every 16 ms: a change during
  a cross-fade is held until it ends and then the latest is shown (T342), so at most two layers
  are seen in any frame (one leaving, one arriving: drawn at more than 5% opacity) and at most
  three drawn at all (the renderer's fade ends on a spring's tail, a few ms after the duration,
  when the next change may start); the stream ends on its last text, named by it, with one layer
  at rest. `.readable`: in every frame from the first change until the last has settled, the
  most opaque layer is drawn at 0.45 or more: about half, the floor where two fades cross (see
  FLOOR; lowest drawn 0.50, T342), where starting every change at once left the box under half
  in 53 of 68 frames. Printed: how many changes were shown, and the lowest and the median of the
  most opaque layer.
- `cross-fade.truncate.*` (T547): a text longer than its row (200 points) stays inside it and
  fades at its end, with no class from its author. `.rest`: at rest the text is cut to the row,
  and the row's picture is the picture of the same text in a plain text that shrinks and
  truncates (at most 1% of its pixels differ). `.long`, `.shorter`, `.longer`: in every frame of
  a change to another long text, to a short one and back to a long one, every text drawn (both
  layers) is inside the row; at rest a long text fills the row and a short one is whole.
  The cross-fade's box, and in `.long.tail`, `.shorter.tail`, `.longer.tail` a fixed 24 point box
  at the end of a row holding the same text (a header's title and its button), pass the row's end
  by no more than 0.25 pt: their spring, `motion-resize`, has no bounce (D229; until T291 it was
  one that passed its rest by 0.63% of its way). `.long.seeded`, `.longer.seeded`: the same row
  with the cross-fade's box kept from shrinking (shrink-0, as before T547) passes that bound: the
  check sees the fault.
- `cross-fade.quick.latest`, `.continues`, `.layers`, `.width` (T342): three changes 60 ms apart,
  inside one fade, as quick presses make (see `quick`). Printed frame by frame.
- `cross-fade.leak`: 500 changes, one every 2 ms: the app's tree has as many nodes after as before,
  and each box draws one layer, at rest.
- `cross-fade.label`: assistive technology sees the box named by the new text while the old one
  still fades out, and the old text nowhere in the tree (the leaving layer is not in it); `.live`: a live box is a status,
  named by the latest text after a stream.
- `cross-fade.settled`: after a change has settled, the line's picture is byte for byte the
  picture of the same text drawn from nothing.
- `cross-fade.reduced`: with reduced motion asked for (the inspect request `reduced_motion`), a
  change fades and nothing is drawn blurred.

Not checked here: right-to-left (the layout does not map it yet; `start` and `end` are the left and
right edges), and the motion on a GPU (the workflow draws with the software painter).

    python3 cross_fade.py   # in the headless session (tests/lib/session.sh). Linux only."""
import json, os, re, sys, time

HERE = os.path.dirname(os.path.abspath(__file__))
KIT = os.path.abspath(os.path.join(HERE, "..", "..", ".."))
sys.path.insert(0, os.path.join(KIT, "tests", "lib"))
from kitapp import App, find  # noqa: E402
import caret as C  # noqa: E402

OUT = os.path.join(KIT, "tests", "results", "cross-fade")
LAST = "Last of the stream"
# The lowest the most opaque layer may be drawn in a stream (cross-fade.flood.readable): see there.
FLOOR = 0.45
failures = []


def check(name, ok, seen):
    print(("PASS " if ok else "FAIL ") + name + ("" if ok else f": {json.dumps(seen)[:1500]}"), flush=True)
    if not ok:
        failures.append(name)


def record(a, act, settle=0.9):
    """The frames drawn while `act` runs and the motion settles: a list of (ms, {id: node})."""
    a.inspect.idle(5)
    time.sleep(0.2)
    a.inspect.call("lists", record=True)
    time.sleep(0.05)
    act()
    time.sleep(settle)
    a.inspect.idle(5)
    # One more frame, drawn even with nothing changed: the last frame is the settled one.
    a.inspect.present()
    run = a.inspect.call("lists", record=False)
    return [(f["at"], f["nodes"]) for f in run.get("drawn") or []]


def press(a, id):
    a.action(id, "press")


def settle(a, s=0.5):
    a.inspect.idle(5)
    time.sleep(s)


def layers(frame, box):
    """The layers of `box` drawn in a frame: {id: node}."""
    return {k: v for k, v in frame.items() if re.fullmatch(re.escape(box) + r"-\d+", k)}


def inked(frame, box):
    return {k: v for k, v in layers(frame, box).items() if v["opacity"] > 0.01}


def seen_layers(frame, box):
    """The layers of `box` that a reader can see in a frame: drawn at more than 5% opacity."""
    return {k: v for k, v in layers(frame, box).items() if v["opacity"] > 0.05}


def is_settled(frame, box):
    """Whether the frame draws one layer of `box`, whole."""
    ids = sorted(layers(frame, box), key=layer_n)
    return bool(ids) and frame[ids[-1]]["opacity"] > 0.99 and len(ids) == 1


def xs_of(frames, id):
    return [round(f[id]["rect"][0], 2) for _, f in frames if id in f]


def between(xs):
    """The places drawn strictly between the first and the last one."""
    if not xs:
        return []
    lo, hi = min(xs[0], xs[-1]), max(xs[0], xs[-1])
    return [x for x in xs if lo + 0.5 < x < hi - 0.5]


def count_nodes(node):
    return 1 + sum(count_nodes(c) for c in node.get("children", [])) if isinstance(node, dict) else 0


def strings_in(node, out=None):
    """Every string value in the tree (names, texts, values), in one list."""
    out = [] if out is None else out
    if isinstance(node, dict):
        for v in node.values():
            strings_in(v, out)
    elif isinstance(node, list):
        for v in node:
            strings_in(v, out)
    elif isinstance(node, str):
        out.append(node)
    return out


def label_of(a, id):
    n = find(a.tree(), id)
    return n and n.get("label")


def snapshot(a, id, name):
    path = os.path.join(OUT, name)
    a.inspect.call("snapshot", path=path, id=id)
    with open(path, "rb") as f:
        return f.read()


def exit_ms(frames, id):
    """How long `id` was drawn leaving: from the first frame that draws it leaving to the last."""
    at = [t for t, f in frames if id in f and f[id]["exiting"] and f[id]["opacity"] > 0.01]
    return (at[-1] - at[0]) if at else None


def layer_n(id):
    return int(id.rsplit("-", 1)[1])


def quick(a, pre, frames):
    """Three changes 60 ms apart, inside one fade (c-quick: "Quick one", "Quick two, a longer one",
    "Quick three"), read frame by frame for `cf`. Prints every frame, and checks what the owner chose
    (T342: a change during a cross-fade is held until it ends, then the latest is shown):
    `.latest`: two layers are made, the first change's and the last's (the middle one is skipped),
    the last drawn at its own width within 330 ms of the first (the fade is 250 ms; measured 260 to
    269 on the workflow's runners), and the box is named by the last text;
    `.continues`: a layer that leaves is not cut short (it does not drop below what it showed),
    never brightens while it leaves, and no layer comes back to full opacity once it has faded;
    `.layers`: at most two seen in any frame (one leaving, one arriving: over 5% opacity);
    `.width`: the box ends at the last content's width, with one layer."""
    box, name = "cf", "cross-fade.quick"
    k = max((layer_n(i) for i in layers(pre[-1][1], box)), default=0) if pre else 0
    t0 = frames[0][0] if frames else 0
    rows = []
    for t, f in frames:
        ls = layers(f, box)
        rows.append([round(t - t0), round(f.get(box, {}).get("rect", [0, 0, 0])[2], 1),
                     {i.rsplit("-", 1)[1]: [round(v["opacity"], 2), round(v.get("blur", 0), 1), "x" if v["exiting"] else "e", round(v["rect"][2], 1)] for i, v in sorted(ls.items())}])
    print(f"MEASURE {name}: [ms, box width, {{layer: [opacity, blur, e(ntering or at rest) / x(leaving), width]}}] " + json.dumps(rows), flush=True)
    new_ids = sorted({i for _, f in frames for i in layers(f, box) if layer_n(i) > k}, key=layer_n)
    if not new_ids:
        check(name, False, "no new layer drawn")
        return
    last = frames[-1][1]
    final_w = last.get(new_ids[-1], {}).get("rect", [0, 0, -1])[2]
    first = next(t for t, f in frames if any(i in f for i in new_ids))
    shown_at = next((t for t, f in frames if new_ids[-1] in f and abs(f[new_ids[-1]]["rect"][2] - final_w) <= 0.5), None)
    gap = (shown_at - first) if shown_at is not None else None
    most = max(len(seen_layers(f, box)) for _, f in frames)
    label = label_of(a, box)
    print(f"MEASURE {name}: layers made {len(new_ids)}, the last content drawn {gap if gap is None else round(gap)} ms after the first change, most seen in one frame {most}, named {label!r}", flush=True)
    check(f"{name}.latest", len(new_ids) == 2 and gap is not None and gap <= 330 and label == "Quick three", {"layers": new_ids, "ms": gap, "label": label})
    check(f"{name}.layers", most <= 2, {"most seen": most})
    faults = []
    for i in {i for _, f in frames for i in layers(f, box)}:
        series = [(t, f[i]) for t, f in frames if i in f]
        was_full, faded = False, False
        for (t1, p), (t2, n) in zip(series, series[1:]):
            # Cut short: a layer that starts to leave drops below what it showed. (It may show more
            # than in the frame before: its entrance went on until it was taken away, and a loaded
            # machine draws frames 30 to 40 ms apart, seen 0.02 then 0.25 in T342.)
            if n["exiting"] and not p["exiting"] and n["opacity"] < p["opacity"] - 0.1:
                faults.append([i, round(t2 - t0), "cut", round(p["opacity"], 2), round(n["opacity"], 2)])
            # An exit starts from the opacity drawn, and may rise by a hundredth or two in its
            # first frames (measured 0.02, T342): more is a fault.
            if n["exiting"] and p["exiting"] and n["opacity"] > p["opacity"] + 0.03:
                faults.append([i, round(t2 - t0), "brightens", round(p["opacity"], 2), round(n["opacity"], 2)])
            was_full = was_full or p["opacity"] > 0.99
            faded = faded or (was_full and n["opacity"] < 0.95)
            if faded and n["opacity"] > 0.99:
                faults.append([i, round(t2 - t0), "full again"])
    check(f"{name}.continues", not faults, faults[:8])
    width = last.get(box, {}).get("rect", [0, 0, 0])[2]
    check(f"{name}.width", abs(width - final_w) <= 0.5 and list(layers(last, box)) == [new_ids[-1]], {"box": width, "last layer": final_w, "drawn": list(layers(last, box))})


def truncate(a):
    """cross-fade.truncate.*: see the header."""
    # A text longer than its row: inside it, faded at its end, at rest and in every frame of a
    # change (T547).
    # The texts drawn, strictly. The box and what follows it are judged against their spring's own
    # overshoot (past_end).
    def outside(frames, which="texts"):
        out = []
        for t, f in frames:
            row = f.get("ct-box")
            if not row:
                continue
            r0, r1 = row["rect"][0], row["rect"][0] + row["rect"][2]
            for k, n in f.items():
                if (k == "ct") if which == "box" else (k.startswith("ct-") and k.endswith("-text") and n["opacity"] > 0.01):
                    x0, x1 = n["rect"][0], n["rect"][0] + n["rect"][2]
                    if x0 < r0 - 0.5 or x1 > r1 + 0.5:
                        out.append([round(t), k, round(x0, 1), round(x1, 1), round(r0, 1), round(r1, 1)])
        return out
    def shown_width(frames):
        last = frames[-1][1] if frames else {}
        texts = [(k, n) for k, n in last.items() if k.startswith("ct-") and k.endswith("-text") and not n["exiting"]]
        return round(texts[-1][1]["rect"][2], 1) if texts else None
    settle(a)
    frames = record(a, lambda: None, 0.1)
    w = shown_width(frames)
    p1, p2 = os.path.join(OUT, "truncate-crossfade.png"), os.path.join(OUT, "truncate-plain.png")
    a.inspect.call("snapshot", path=p1, id="ct-box")
    a.inspect.call("snapshot", path=p2, id="ct-ref")
    (w1, h1, r1), (w2, h2, r2) = C.read_png(p1), C.read_png(p2)
    differ = sum(1 for y in range(min(h1, h2)) for x in range(min(w1, w2)) if max(abs(r1[y][x][i] - r2[y][x][i]) for i in range(3)) > 8) if (w1, h1) == (w2, h2) else -1
    seen = {"text width": w, "outside": outside(frames)[:6], "pixels differing from a plain truncated text": differ, "of": w1 * h1}
    print(f"MEASURE cross-fade.truncate.rest: {json.dumps(seen)}", flush=True)
    check("cross-fade.truncate.rest", w is not None and 170 <= w <= 200.5 and not seen["outside"] and 0 <= differ <= 0.01 * w1 * h1, seen)
    for name, is_long in (("long", True), ("shorter", False), ("longer", True)):
        frames = record(a, lambda: press(a, "c-long"))
        w, out = shown_width(frames), outside(frames)
        both = sum(1 for _, f in frames if sum(1 for k, n in f.items() if k.startswith("ct-") and k.endswith("-text") and n["opacity"] > 0.01) == 2)
        box = past_end(frames, "ct-box", "ct")
        seen = {"frames": len(frames), "with both texts": both, "outside": out[:6], "text width at rest": w, "the box": box}
        print(f"MEASURE cross-fade.truncate.{name}: {json.dumps(seen)}", flush=True)
        fits = w is not None and (170 <= w <= 200.5 if is_long else w < 120)
        check(f"cross-fade.truncate.{name}", both > 0 and not out and fits and box["within"], seen)
        # The header's case: a title and, at the row's end, a fixed 24 point box (ctb-tail), which
        # follows the text's box on its spring. Neither passes the row's end by more than that
        # spring's own overshoot; the seeded case, the same row with the cross-fade's box kept from
        # shrinking (className shrink-0, as before T547), must pass it by far more.
        for case, id, must in (("tail", "ctb", True), ("seeded", "ctx", False)):
            seen = past_end(frames, f"{id}-box", f"{id}-tail")
            print(f"MEASURE cross-fade.truncate.{name}.{case}: {json.dumps(seen)}", flush=True)
            if case == "tail" or is_long:
                check(f"cross-fade.truncate.{name}.{case}", seen["within"] == must and seen["frames"] > 0, seen)


# How far a box may pass its row's end, in points: the frame's reading alone, as the spring it
# moves on (motion-resize) has no bounce.
PAST_END = 0.25


def past_end(frames, row_id, id):
    """How far `id`'s end passes `row_id`'s end, in any frame, against PAST_END."""
    rows = [(f[id]["rect"][0] + f[id]["rect"][2], f[row_id]["rect"][0] + f[row_id]["rect"][2]) for _, f in frames if id in f and row_id in f]
    if not rows:
        return {"frames": 0, "within": False}
    travel = abs(rows[-1][0] - rows[0][0])
    past = max(e - r for e, r in rows)
    return {"frames": len(rows), "travel": round(travel, 1), "most past the row's end": round(past, 2), "bound": PAST_END, "within": past <= PAST_END}


# How far a text may stray from the point it keeps, in points: a place drawn on a whole pixel.
KEEPS = 0.5


def keeps(a, frames, way):
    """cross-fade.keeps.*: see the header. `way` is longer or shorter."""
    for name, id, share in (("center", "ck-center", 0.5), ("center.spring", "ck-center-spring", 0.5), ("end", "ck-end", 1), ("end.spring", "ck-end-spring", 1), ("seeded", "ck-seeded", 0.5)):
        x, _, w, _ = find(a.tree(), f"{id}-bar")["bounds"]
        want = x + w * share
        strays, both, path = {"leaving": 0, "arriving": 0}, 0, []
        for t, f in frames:
            texts = {k: n for k, n in f.items() if re.fullmatch(re.escape(id) + r"-\d+-text", k) and f.get(k[:-5], n)["opacity"] > 0.01}
            states = {"leaving" if f.get(k[:-5], n)["exiting"] else "arriving": n["rect"][0] + n["rect"][2] * share - want for k, n in texts.items()}
            both += len(states) == 2
            path.append([round(t - frames[0][0]), {k: round(v, 2) for k, v in states.items()}])
            for k, v in states.items():
                strays[k] = max(strays[k], abs(v), key=abs)
        seen = {"frames": len(frames), "with both texts": both, "strays by": {k: round(v, 2) for k, v in strays.items()}}
        print(f"MEASURE cross-fade.keeps.{name}.{way}: {json.dumps(seen)}", flush=True)
        if name == "seeded":
            check(f"cross-fade.keeps.{name}.{way}", both > 0 and strays["leaving"] > 10, seen)
        else:
            check(f"cross-fade.keeps.{name}.{way}", both > 0 and max(strays.values()) <= KEEPS, {**seen, "path": path[:12]})


def main():
    os.makedirs(OUT, exist_ok=True)
    bundle = os.path.join(HERE, "app", "dist", "crossFade.mjs")
    watch = ",".join(f"{b},{b}-*" for b in ("cf", "ci", "cl", "cc", "ccs", "cw", "cws", "ct", "ctb", "ctx", "ce", "cm", "ca-start", "ca-center", "ca-end", "ck-center", "ck-center-spring", "ck-end", "ck-end-spring", "ck-seeded"))
    a = App(bundle=bundle, size="1080x1120", env={"KIT_WATCH_DRAWN": watch})
    try:
        a.wait_first_frame()
        a.wait_sockets()
        settle(a, 0.4)
        # CROSS_FADE_ONLY=truncate CROSS_FADE_ROUNDS=n: the truncation checks alone, n times (to
        # read them at a few processor counts, T547).
        if os.environ.get("CROSS_FADE_ONLY") == "truncate":
            for _ in range(int(os.environ.get("CROSS_FADE_ROUNDS", "1"))):
                truncate(a)
            return len(failures)

        # The first render: mounted in an animated batch, drawn at rest.
        frames = record(a, lambda: press(a, "cm-show"), 0.6)
        cm = [layers(f, "cm") for _, f in frames if layers(f, "cm")]
        places = {round(v["rect"][0], 2) for f in cm for v in f.values()}
        faded = [[k, v["opacity"], v["exiting"]] for f in cm for k, v in f.items() if v["opacity"] < 0.999 or v["exiting"]]
        check("cross-fade.first-render", bool(cm) and len(places) == 1 and not faded, {"frames": len(cm), "places": sorted(places), "faded": faded[:8]})

        # A change: the two layers cross, the old where it stood, the new at the same place.
        pre = record(a, lambda: None, 0.1)
        rest = pre[-1][1].get("cf-0") if pre else None
        frames = record(a, lambda: press(a, "c-next"))
        old = [f["cf-0"] for _, f in frames if "cf-0" in f and f["cf-0"]["exiting"]]
        new = [f["cf-1"] for _, f in frames if "cf-1" in f]
        crossing = [[round(f["cf-0"]["opacity"], 2), round(f["cf-1"]["opacity"], 2)] for _, f in frames
                    if "cf-0" in f and "cf-1" in f and 0.05 < f["cf-0"]["opacity"] < 0.95 and 0.05 < f["cf-1"]["opacity"] < 0.95]
        stood = rest and rest["rect"][:2]
        moved = [o["rect"][:2] for o in old if stood and (abs(o["rect"][0] - stood[0]) > 0.5 or abs(o["rect"][1] - stood[1]) > 0.5)]
        start = new and new[0]["rect"][0]
        check("cross-fade.in-place", bool(old) and bool(new) and bool(crossing) and not moved and stood is not None and abs(start - stood[0]) <= 0.5,
              {"leaving frames": len(old), "arriving frames": len(new), "crossing": crossing[:6], "stood": stood, "moved": moved[:6], "arrives at": start})
        print("MEASURE cross-fade.change: [leaving opacity/blur] " + " ".join(f"{o['opacity']:.2f}/{o.get('blur', 0):.2f}" for o in old)
              + " | [arriving] " + " ".join(f"{n['opacity']:.2f}/{n.get('blur', 0):.2f}" for n in new), flush=True)
        print(f"MEASURE cross-fade.exit: the leaving layer drawn for {exit_ms(frames, 'cf-0')} ms", flush=True)
        most = max((o.get("blur", 0) for o in old), default=0)
        whole = [o.get("blur", 0) for o in old if o["opacity"] > 0.999 and o.get("blur", 0) > 0.01]
        check("cross-fade.blur.leaving", 0.3 < most <= 12.01 and not whole, {"most": most, "blurred while whole": whole[:6]})
        fading_in = [n.get("blur", 0) for n in new if n["opacity"] < 0.95]
        check("cross-fade.blur.entering", any(b > 0.1 for b in fading_in) and bool(new) and new[-1].get("blur", 0) == 0,
              {"while fading in": fading_in[:8], "last": new[-1].get("blur") if new else None})
        last = frames[-1][1] if frames else {}
        blurred = {k: v.get("blur") for k, v in last.items() if v.get("blur", 0) > 0}
        check("cross-fade.blur.rest", bool(last) and not blurred, blurred)
        fading = [n for n in old + new if 0.001 < n["opacity"] < 0.999]
        radius = lambda n: min(12.0, max(2.0, min(n["rect"][2], n["rect"][3]) / 8))
        trail = lambda n: radius(n) * (1 - n["opacity"]) ** 3
        off = [[round(n["opacity"], 3), round(n.get("blur", 0), 3), round(trail(n), 3)] for n in fading if abs(n.get("blur", 0) - trail(n)) > 0.25]
        near = lambda o: min(fading, key=lambda n: abs(n["opacity"] - o), default=None)
        seen = {str(o): (lambda n: n and [round(n["opacity"], 2), round(n.get("blur", 0), 2), round(trail(n), 2)])(near(o)) for o in (0.25, 0.5, 0.75)}
        print(f"MEASURE cross-fade.trail: [opacity, blur, radius x (1 - opacity)^3] at fixed moments {json.dumps(seen)}", flush=True)
        check("cross-fade.blur.trail", len(fading) >= 3 and not off, {"off": off[:8], "frames": len(fading)})
        # The box's size: on a spring (the word after slides) or at once (it jumps).
        xs = xs_of(frames, "cf-after")
        check("cross-fade.resize.animated", len(xs) > 1 and abs(xs[-1] - xs[0]) > 20 and len(between(xs)) >= 2, {"from": xs[:1], "to": xs[-1:], "between": len(between(xs))})
        # What surrounds it follows its size when given the same spring (T532), frame by frame on
        # the text's curve; without it, today's jump, printed and not judged.
        def follow(box, id, i):
            """How `id`'s rect[i] (0: x, 2: width) goes its way against the growth of `box`'s width."""
            rows = [(f[box]["rect"][2], f[id]["rect"][i]) for _, f in frames if box in f and id in f]
            if len(rows) < 2:
                return {"frames": len(rows)}, False
            (w0, v0), (w1, v1) = rows[0], rows[-1]
            gaps = [abs((v - v0) / (v1 - v0) - (w - w0) / (w1 - w0)) for w, v in rows] if abs(v1 - v0) > 5 and abs(w1 - w0) > 5 else []
            first = next((round((v - v0) / (v1 - v0), 2) for w, v in rows if abs(v - v0) > 0.5), None) if abs(v1 - v0) > 5 else None
            seen = {"way": round(v1 - v0, 1), "between": len(between([v for _, v in rows])), "largest gap to the text": round(max(gaps), 2) if gaps else None, "share of the way in its first move": first}
            return seen, bool(gaps) and max(gaps) <= 0.1 and seen["between"] >= 2
        for half, (row, box, wrap) in (("", ("ccs", "ccs", "cws")), (".today", ("cc", "cc", "cw"))):
            for name, (b, id, i) in {
                "row": (box, f"{row}-row", 2),
                "before": (box, f"{row}-before", 0),
                "after": (box, f"{row}-after", 0),
                "box-between": (wrap, f"{wrap}-after", 0),
            }.items():
                seen, ok = follow(b, id, i)
                print(f"MEASURE cross-fade.follow{half}.{name}: {json.dumps(seen)}", flush=True)
                if not half:
                    check(f"cross-fade.follow.{name}", ok, seen)
        # The word after the text in its own row (T318's case), by the same measure: printed.
        seen, _ = follow("cf", "cf-after", 0)
        print(f"MEASURE cross-fade.follow.sibling: {json.dumps(seen)}", flush=True)
        xs = xs_of(frames, "ci-after")
        check("cross-fade.resize.instant", len(xs) > 1 and abs(xs[-1] - xs[0]) > 20 and not between(xs), {"from": xs[:1], "to": xs[-1:], "between": between(xs)[:6]})
        # Alignment in a wider box, in every frame of the change.
        off = {}
        for align in ("start", "center", "end"):
            box = find(a.tree(), f"ca-{align}-box")["bounds"]
            for _, f in frames:
                n = f.get(f"ca-{align}-1-text")
                if not n or f[f"ca-{align}-1"]["exiting"]:
                    continue
                x, w = n["rect"][0], n["rect"][2]
                want = {"start": box[0], "center": box[0] + (box[2] - w) / 2, "end": box[0] + box[2] - w}[align]
                if abs(x - want) > 0.5:
                    off.setdefault(align, []).append([round(x, 2), round(want, 2)])
        seen = {al: bool(any(f"ca-{al}-1" in f for _, f in frames)) for al in ("start", "center", "end")}
        check("cross-fade.align", all(seen.values()) and not off, {"seen": seen, "off": {k: v[:4] for k, v in off.items()}})
        # What a text keeps through a change, when its box is only as wide as it: longer, then
        # shorter.
        keeps(a, frames, "longer")
        keeps(a, record(a, lambda: press(a, "c-next")), "shorter")
        press(a, "c-next")
        settle(a)
        # The name: the new text as soon as the tree changes, while the old text still fades out,
        # and the old text nowhere in the tree (every box here shows the same text).
        press(a, "c-next")
        t0, tree = time.monotonic(), a.tree()
        while (find(tree, "cf") or {}).get("label") != "Short" and time.monotonic() - t0 < 0.2:
            tree = a.tree()
        waited = round((time.monotonic() - t0) * 1000)
        old_text = strings_in(tree).count("A much longer title")
        print(f"MEASURE cross-fade.label: the new name read {waited} ms after the press; the cross-fade lasts about 250 ms", flush=True)
        check("cross-fade.label", (find(tree, "cf") or {}).get("label") == "Short" and old_text == 0 and waited < 200,
              {"label": (find(tree, "cf") or {}).get("label"), "old text in the tree": old_text, "ms": waited})
        settle(a)

        # Settled: the same picture as the same text drawn from nothing.
        changed = snapshot(a, "cf", "settled-changed.png")
        press(a, "c-fresh")
        settle(a, 0.3)
        fresh = snapshot(a, "cf", "settled-fresh.png")
        check("cross-fade.settled", changed == fresh, {"bytes": [len(changed), len(fresh)]})

        # An element of another size.
        frames = record(a, lambda: press(a, "c-element"))
        both = [1 for _, f in frames if len(inked(f, "ce")) == 2]
        xs = xs_of(frames, "ce-after")
        check("cross-fade.element", bool(both) and len(between(xs)) >= 2, {"frames with both": len(both), "after": [xs[:1], xs[-1:]], "between": len(between(xs))})

        truncate(a)

        # Three changes inside one fade.
        settle(a)
        pre = record(a, lambda: None, 0.1)
        frames = record(a, lambda: press(a, "c-quick"), 1.0)
        quick(a, pre, frames)
        press(a, "c-next")
        settle(a)

        # Streams of changes: each shows a change at a time, held until the fade in progress ends,
        # and stays readable in every frame (T342); they end on the latest.
        nodes_before = count_nodes(a.tree())
        for name, button in (("flood", "c-flood"), ("every-frame", "c-frames")):
            frames = record(a, lambda: press(a, button), 1.8)
            box = "cf"
            most = max((len(inked(f, box)) for _, f in frames), default=0)
            seen = max((len(seen_layers(f, box)) for _, f in frames), default=0)
            shown = len({k for _, f in frames for k in layers(f, box)})
            last = frames[-1][1] if frames else {}
            at_rest = [k for k, v in layers(last, box).items() if not v["exiting"]]
            # In each frame from the first change until the last has settled, the most opaque
            # layer: a frame where it is under FLOOR is a faint or blank box. Its floor is where
            # one fade crosses the other. The arriving layer rises on the fade's curve e(t) and the
            # leaving one falls on s * (1 - e(t)) from s, the opacity it had when the change came,
            # so the two meet at s / (1 + s) whatever the curve, and no frame can show the most
            # opaque layer lower than that. A held change starts when the fade before has run its
            # duration, its layer at about 0.98 on the spring's tail (cross-fade.change): a floor
            # of about 0.495, drawn as 0.50 and 0.51 at the lowest (T342), once under 0.5. FLOOR
            # 0.45 is a starting opacity of 0.82; starting every change at once was under half in
            # 53 of 68 frames, median 0.03.
            tops = [max((v["opacity"] for v in layers(f, box).values()), default=0) for _, f in frames]
            start = next((n for n, (_, f) in enumerate(frames) if len(layers(f, box)) > 1), len(frames))
            end = next((n for n in range(start, len(frames)) if is_settled(frames[n][1], box)), len(frames))
            run = tops[start:end]
            faint = sum(1 for t in run if t < FLOOR)
            print(f"MEASURE cross-fade.{name}: frames {len(frames)}, changes shown {shown}, most drawn in one frame {most}, most seen (over 5% opacity) {seen}; while it runs ({len(run)} frames) the most opaque layer is under half in {sum(1 for t in run if t < 0.5)} and under {FLOOR} in {faint}, lowest {round(min(run), 2) if run else None}, median {round(sorted(run)[len(run) // 2], 2) if run else None}", flush=True)
            check(f"cross-fade.{name}", seen <= 2 and most <= 3 and label_of(a, box) == LAST and len(layers(last, box)) == 1 and len(at_rest) == 1,
                  {"most seen": seen, "most drawn": most, "label": label_of(a, box), "last frame": {k: [round(v["opacity"], 2), v["exiting"]] for k, v in layers(last, box).items()}})
            check(f"cross-fade.{name}.readable", len(run) > 0 and faint == 0, {"frames": len(run), f"under {FLOOR}": faint, "lowest": round(min(run), 2) if run else None})
            if name == "flood":
                check("cross-fade.live", (find(a.tree(), "cl") or {}).get("role") == "status" and label_of(a, "cl") == LAST,
                      {"role": (find(a.tree(), "cl") or {}).get("role"), "label": label_of(a, "cl")})
            press(a, "c-next")
            settle(a)

        # No leak: 500 changes leave the tree as it was.
        frames = record(a, lambda: press(a, "c-many"), 2.5)
        settle(a)
        nodes_after = count_nodes(a.tree())
        last = frames[-1][1] if frames else {}
        per_box = {b: len(layers(last, b)) for b in ("cf", "ci", "cl")}
        check("cross-fade.leak", nodes_after == nodes_before and all(v == 1 for v in per_box.values()),
              {"nodes before": nodes_before, "after": nodes_after, "layers drawn": per_box})

        # Reduced motion: a fade, no blur.
        a.inspect.call("reduced_motion", on=True)
        try:
            settle(a)
            frames = record(a, lambda: press(a, "c-next"))
            ops = sorted({round(v["opacity"], 2) for _, f in frames for v in layers(f, "cf").values() if v["opacity"] < 0.999})
            blurs = sorted({round(v.get("blur", 0), 2) for _, f in frames for v in layers(f, "cf").values() if v.get("blur", 0) > 0})
            print(f"MEASURE cross-fade.reduced: frames {len(frames)}, opacities {ops[:12]}", flush=True)
            check("cross-fade.reduced", any(0.05 < o < 0.95 for o in ops) and not blurs, {"opacities": ops[:12], "blurs": blurs[:12]})
        finally:
            a.inspect.call("reduced_motion", on=None)
    finally:
        a.stop()
    return len(failures)


if __name__ == "__main__":
    sys.exit(main())
