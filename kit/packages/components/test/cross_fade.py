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
  while it fades in, sharp at the end; once settled nothing is blurred.
- `cross-fade.resize.animated`: the box takes the new length on a spring, so the word after it
  slides (drawn at two places or more between its two rests); `.instant`: with resize instant it
  jumps (never drawn between them).
- `cross-fade.align`: in a 320 point box, the arriving layer starts at the box's start, is
  centered in it, or ends at its end, in every frame of a change.
- `cross-fade.element`: an element keyed by contentKey (a square, then a card twice as wide):
  the two layers cross, and the word after it slides.
- `cross-fade.flood`, `.every-frame` (wait, the default): 200 changes in a second, and one every
  16 ms: at most two layers are seen in any frame (one leaving, one arriving: drawn at more than 5%
  opacity) and at most three drawn at all (the renderer's fade ends on a spring's tail, a few ms
  after the duration, when the next change may start), the stream ends on its last text, named by
  it, with one layer at rest. Printed: how many changes were shown.
- `cross-fade.interrupt`: the same flood with every change at once: it ends on the last text with
  one layer, and the layers drawn in one frame stay under the bound the exit's length gives (one
  per change during an exit, plus two). Printed: the most layers in one frame.
- `cross-fade.quick.latest-at-once`, `.continues`, `.width` (T342): three changes 60 ms apart,
  inside one fade, as quick presses make: the last content is drawn within 180 ms of the first
  change's, a leaving layer goes on from where it was and never comes back, and the box ends at
  the last content's width. Printed frame by frame for the default, for interrupt and for wait.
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
import json, math, os, re, sys, time

HERE = os.path.dirname(os.path.abspath(__file__))
KIT = os.path.abspath(os.path.join(HERE, "..", "..", ".."))
sys.path.insert(0, os.path.join(KIT, "tests", "lib"))
from kitapp import App, find  # noqa: E402

OUT = os.path.join(KIT, "tests", "results", "cross-fade")
LAST = "Last of the stream"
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


def quick(pre, frames, box, judged):
    """Three changes 60 ms apart, inside one fade (c-quick), read frame by frame for `box`. Prints
    every frame; when `judged`, checks what a reader must see under quick changes:
    `.latest-at-once`: the last content's layer is drawn within 180 ms of the first change's layer
    (the two changes after it come 60 and 120 ms later), not held until a fade ends;
    `.continues`: a layer that leaves goes on from the opacity it had (no cut, no jump), never
    brightens while it leaves, and no layer comes back to full opacity once it has faded;
    `.width`: the box ends at the last content's width."""
    k = max((layer_n(i) for i in layers(pre[-1][1], box)), default=0) if pre else 0
    t0 = frames[0][0] if frames else 0
    rows = []
    for t, f in frames:
        ls = layers(f, box)
        rows.append([round(t - t0), round(f.get(box, {}).get("rect", [0, 0, 0])[2], 1),
                     {i.rsplit("-", 1)[1]: [round(v["opacity"], 2), round(v.get("blur", 0), 1), "x" if v["exiting"] else "e"] for i, v in sorted(ls.items())}])
    print(f"MEASURE cross-fade.quick.{box}: [ms, box width, {{layer: [opacity, blur, e(ntering or at rest) / x(leaving)]}}] " + json.dumps(rows), flush=True)
    new_ids = sorted({i for _, f in frames for i in layers(f, box) if layer_n(i) > k}, key=layer_n)
    if not new_ids:
        check(f"cross-fade.quick.{box}", False, "no new layer drawn")
        return
    first_at = lambda i: next(t for t, f in frames if i in f)
    gap = first_at(new_ids[-1]) - first_at(new_ids[0])
    most = max(len(seen_layers(f, box)) for _, f in frames)
    print(f"MEASURE cross-fade.quick.{box}: layers made {len(new_ids)}, the last drawn {round(gap)} ms after the first, most seen in one frame {most}", flush=True)
    if not judged:
        return
    check("cross-fade.quick.latest-at-once", gap <= 180, {"ms": round(gap), "layers": new_ids})
    faults = []
    for i in {i for _, f in frames for i in layers(f, box)}:
        series = [(t, f[i]) for t, f in frames if i in f]
        was_full, faded = False, False
        for (t1, p), (t2, n) in zip(series, series[1:]):
            if n["exiting"] and not p["exiting"] and abs(n["opacity"] - p["opacity"]) > 0.1:
                faults.append([i, round(t2 - t0), "cut", round(p["opacity"], 2), round(n["opacity"], 2)])
            if n["exiting"] and p["exiting"] and n["opacity"] > p["opacity"] + 0.01:
                faults.append([i, round(t2 - t0), "brightens", round(p["opacity"], 2), round(n["opacity"], 2)])
            was_full = was_full or p["opacity"] > 0.99
            faded = faded or (was_full and n["opacity"] < 0.95)
            if faded and n["opacity"] > 0.99:
                faults.append([i, round(t2 - t0), "full again"])
    check("cross-fade.quick.continues", not faults, faults[:8])
    last = frames[-1][1]
    width, end = last.get(box, {}).get("rect", [0, 0, 0])[2], last.get(new_ids[-1], {}).get("rect", [0, 0, -1])[2]
    check("cross-fade.quick.width", abs(width - end) <= 0.5 and list(layers(last, box)) == [new_ids[-1]], {"box": width, "last layer": end, "drawn": list(layers(last, box))})


def main():
    os.makedirs(OUT, exist_ok=True)
    bundle = os.path.join(HERE, "app", "dist", "crossFade.mjs")
    watch = ",".join(f"{b},{b}-*" for b in ("cf", "ci", "cx", "cw", "cl", "ce", "cm", "ca-start", "ca-center", "ca-end"))
    a = App(bundle=bundle, size="720x760", env={"KIT_WATCH_DRAWN": watch})
    try:
        a.wait_first_frame()
        a.wait_sockets()
        settle(a, 0.4)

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
        # The box's size: on a spring (the word after slides) or at once (it jumps).
        xs = xs_of(frames, "cf-after")
        check("cross-fade.resize.animated", len(xs) > 1 and abs(xs[-1] - xs[0]) > 20 and len(between(xs)) >= 2, {"from": xs[:1], "to": xs[-1:], "between": len(between(xs))})
        xs = xs_of(frames, "ci-after")
        check("cross-fade.resize.instant", len(xs) > 1 and abs(xs[-1] - xs[0]) > 20 and not between(xs), {"from": xs[:1], "to": xs[-1:], "between": between(xs)[:6]})
        # Alignment in a wider box, in every frame of the change.
        off = {}
        for align in ("start", "center", "end"):
            box = find(a.tree(), f"ca-{align}-box")["bounds"]
            for _, f in frames:
                n = f.get(f"ca-{align}-1")
                if not n or n["exiting"]:
                    continue
                x, w = n["rect"][0], n["rect"][2]
                want = {"start": box[0], "center": box[0] + (box[2] - w) / 2, "end": box[0] + box[2] - w}[align]
                if abs(x - want) > 0.5:
                    off.setdefault(align, []).append([round(x, 2), round(want, 2)])
        seen = {al: bool(any(f"ca-{al}-1" in f for _, f in frames)) for al in ("start", "center", "end")}
        check("cross-fade.align", all(seen.values()) and not off, {"seen": seen, "off": {k: v[:4] for k, v in off.items()}})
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

        # Three changes inside one fade: the default is judged; interrupt and wait are measured.
        settle(a)
        pre = record(a, lambda: None, 0.1)
        frames = record(a, lambda: press(a, "c-quick"), 1.0)
        for box in ("cf", "cx", "cw"):
            quick(pre, frames, box, box == "cf")
        press(a, "c-next")
        settle(a)

        # Streams of changes: wait (the default) and interrupt.
        nodes_before = count_nodes(a.tree())
        exit_len = None
        for name, button in (("flood", "c-flood"), ("every-frame", "c-frames")):
            frames = record(a, lambda: press(a, button), 1.8)
            most = max((len(seen_layers(f, "cf")) for _, f in frames), default=0)
            drawn = max((len(inked(f, "cf")) for _, f in frames), default=0)
            three = [{k: round(v["opacity"], 3) for k, v in inked(f, "cf").items()} for _, f in frames if len(inked(f, "cf")) > 2]
            shown = len({k for _, f in frames for k in layers(f, "cf")})
            last = frames[-1][1] if frames else {}
            at_rest = [k for k, v in layers(last, "cf").items() if not v["exiting"]]
            print(f"MEASURE cross-fade.{name}: frames {len(frames)}, layers drawn {shown}, most seen in one frame {most} (opacity over 0.05), most drawn {drawn}; frames with three {three[:6]}; interrupt: most {max((len(inked(f, 'cx')) for _, f in frames), default=0)}", flush=True)
            check(f"cross-fade.{name}", most <= 2 and drawn <= 3 and label_of(a, "cf") == LAST and len(layers(last, "cf")) == 1 and len(at_rest) == 1,
                  {"most": most, "label": label_of(a, "cf"), "last frame": {k: [round(v["opacity"], 2), v["exiting"]] for k, v in layers(last, "cf").items()}})
            if name == "flood":
                exit_len = max((exit_ms(frames, k) or 0) for k in {k for _, f in frames for k in layers(f, "cx")})
                bound = math.ceil(exit_len / 5) + 2 if exit_len else None
                cx_most = max((len(inked(f, "cx")) for _, f in frames), default=0)
                print(f"MEASURE cross-fade.interrupt: exit {exit_len} ms, most layers in one frame {cx_most}, bound {bound}", flush=True)
                check("cross-fade.interrupt", bool(bound) and cx_most <= bound and label_of(a, "cx") == LAST and len(layers(last, "cx")) == 1,
                      {"most": cx_most, "bound": bound, "label": label_of(a, "cx"), "last": list(layers(last, "cx"))})
                check("cross-fade.live", (find(a.tree(), "cl") or {}).get("role") == "status" and label_of(a, "cl") == LAST,
                      {"role": (find(a.tree(), "cl") or {}).get("role"), "label": label_of(a, "cl")})
            press(a, "c-next")
            settle(a)

        # No leak: 500 changes leave the tree as it was.
        frames = record(a, lambda: press(a, "c-many"), 2.5)
        settle(a)
        nodes_after = count_nodes(a.tree())
        last = frames[-1][1] if frames else {}
        per_box = {b: len(layers(last, b)) for b in ("cf", "ci", "cx", "cl")}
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
