#!/usr/bin/env python3
"""Lists change in one frame (T044; the owner, 2026-12-16: no list animation for now): every kind
of list (plain keyed children of a scrolling view, the virtual list, the template list, List,
Table, Sidebar) with rows added (top, middle, end), removed, moved (a keyed reorder) and moved
from one group to another, and the lists remounted (a new parent) or given a new key; each change
at rest and while the list glides from a flick. The test app is test/app/lists.tsx.

Every drawn frame from the action until the window is idle records each row as drawn (place,
opacity, scale, leaving, name; `KIT_WATCH_DRAWN`). The rule, for every frame:

- every row drawn is opaque, at its own scale, not leaving, and shows its own content (its name
  is the one its key has);
- the rows drawn are the list before the change or the list after it, each row in its place in
  that list; every row of that list that the viewport shows is drawn, and no other row is;
- a row's place is judged in the content, with the scroll added back (the renderer reports how
  far scrolling carries each element): the content's origin is the same in every frame, so
  rows that slide together (all of them shifting while the list is not scrolled) are caught;
- once a frame shows the list after the change, no later frame shows the list before it.

And with no change (`lists.side.fling`, `.bar-drag`, `lists.tmpl.fling`, `.bar-drag`): a fast
flick and a drag of the scroll bar through the list keep the same rule in every frame, so a row
built only as it nears the viewport is never missing from a frame that shows its place.

So the first frame that shows the change shows every row at its final place, and later frames
differ only by the scroll. Linux, in the headless session (tests/lib/session.sh):

    python3 packages/components/test/lists.py       # after building test/app/lists.tsx

Each check prints PASS or FAIL with what it saw; the exit status is the number of failures."""
import os, re, statistics, sys, time

HERE = os.path.dirname(os.path.abspath(__file__))
KIT = os.path.abspath(os.path.join(HERE, "..", "..", ".."))
sys.path.insert(0, os.path.join(KIT, "tests", "lib"))
sys.path.insert(0, HERE)
from kitapp import App, centre, pointer  # noqa: E402
# The row added and then removed (`remove-new`) is the case a growth stack used to hold open.
from behaviour import check, failures  # noqa: E402

N = 40
# Each kind: its viewport's test id, whether its order has the group headers as rows (the plain
# list and the template list draw them as rows of the same height), and whether it shows the
# groups at all (the sidebar's headers are its own, of their own height).
KINDS = {
    "plain": {"viewport": "plain-scroll", "heads": True, "grouped": True},
    "virt": {"viewport": "virt", "heads": False, "grouped": False},
    "tmpl": {"viewport": "tmpl", "heads": True, "grouped": True},
    "list": {"viewport": "list-list", "heads": False, "grouped": False},
    "table": {"viewport": "table-list", "heads": False, "grouped": False},
    "side": {"viewport": "side-list", "heads": False, "grouped": True},
}
# The control: rows that ask for motion (`layout`, `enter-fade exit-fade`). The check must see
# it move or fade, or it would pass anything.
CONTROL = {"viewport": "ctrl-scroll", "heads": True, "grouped": True}
CONTROL_OPS = ("add-top", "remove", "move")
ROW = re.compile(r"^([a-z]+)-([in]\d+)$")


# The app's changes (test/app/lists.tsx, OPS), on the order as two groups.
def initial():
    return {"a": [f"i{i}" for i in range(N // 2)], "b": [f"i{i}" for i in range(N // 2, N)], "added": 0}


def move_in(xs, frm, to):
    xs = list(xs)
    k = xs.pop(frm)
    xs.insert(min(to, len(xs)), k)
    return xs


def apply(op, d):
    a, b, n = list(d["a"]), list(d["b"]), d["added"]
    if op == "add-top":
        a.insert(0, f"n{n}"); n += 1
    elif op == "add-mid":
        a.insert(12, f"n{n}"); n += 1
    elif op == "add-end":
        b.append(f"n{n}"); n += 1
    elif op == "remove":
        a = [k for i, k in enumerate(a) if i not in (1, 12)]
        b = [k for i, k in enumerate(b) if i != len(b) - 3]
    elif op == "remove-new":
        a = [k for k in a if not k.startswith("n")]
        b = [k for k in b if not k.startswith("n")]
    elif op == "move":
        al = move_in(move_in(a + b, 1, 14), 25, 3)
        a, b = al[:len(a)], al[len(a):]
    elif op == "regroup":
        x = a.pop(2)
        y = b.pop(3)
        a.insert(4, y)
        b.insert(0, x)
    return {"a": a, "b": b, "added": n}


def name(k):
    return f"New {k[1:]}" if k.startswith("n") else f"Item {k[1:]}"


def spec(kind):
    return CONTROL if kind == "ctrl" else KINDS[kind]


def slots(kind, d):
    """Each row's slot (its row index, headers counted where they are rows) and group (0, 1)."""
    out = {}
    heads = spec(kind)["heads"]
    s = 1 if heads else 0
    for k in d["a"]:
        out[k] = (s, 0); s += 1
    s += 1 if heads else 0
    for k in d["b"]:
        out[k] = (s, 1); s += 1
    return out


class Geometry:
    """A kind's row height and the extra space before the second group (the sidebar's header),
    read from a frame of the initial order at rest."""
    def __init__(self, kind, frame):
        rows = {m.group(2): v for id, v in frame.items() if (m := ROW.match(id)) and m.group(1) == kind}
        sl = slots(kind, initial())
        # Places in the content (the drawn place plus what scrolling takes away), so that a frame
        # read part way down the list serves too.
        ys = sorted((sl[k][0], v["rect"][1] + (v.get("scrolled") or [0, 0])[1], sl[k][1]) for k, v in rows.items() if k in sl)
        self.both = len({g for _, _, g in ys}) == 2
        steps = [(y2 - y1) / (s2 - s1) for (s1, y1, g1), (s2, y2, g2) in zip(ys, ys[1:]) if g1 == g2]
        self.h = statistics.median(steps) if steps else 28.0
        base = [y - s * self.h for s, y, g in ys]
        a = [b for b, (_, _, g) in zip(base, ys) if g == 0]
        b = [b for b, (_, _, g) in zip(base, ys) if g == 1]
        self.gap = (statistics.median(b) - statistics.median(a)) if a and b and spec(kind)["grouped"] else 0.0

    def place(self, sl):
        s, g = sl
        return s * self.h + g * self.gap


def judge(kind, frames, before, after, geo):
    """The rule above, for one kind over the recorded frames. Returns (ok, details)."""
    vp_id = spec(kind)["viewport"]
    states = {"before": slots(kind, before), "after": slots(kind, after)}
    bad, seen, offsets, scrolls, last_state = [], [], [], [], None
    for i, f in enumerate(frames):
        rows = {m.group(2): v for id, v in f.items() if (m := ROW.match(id)) and m.group(1) == kind}
        vp = (f.get(vp_id) or {}).get("rect")
        # Where each row sits in the content: its drawn place plus what scrolling takes away.
        content = {k: v["rect"][1] + (v.get("scrolled") or [0, 0])[1] for k, v in rows.items()}
        scroll = statistics.median((v.get("scrolled") or [0, 0])[1] for v in rows.values()) if rows else 0
        if not rows or not vp:
            bad.append((i, "no rows drawn" if vp else "no viewport"))
            continue
        for k, v in rows.items():
            if v.get("opacity", 1) < 0.999 or abs(v.get("scale", 1) - 1) > 1e-3 or v.get("exiting"):
                bad.append((i, k, "faded, scaled or leaving", round(v.get("opacity", 1), 3), round(v.get("scale", 1), 3), v.get("exiting")))
            if v.get("label") != name(k):
                bad.append((i, k, "shows", v.get("label")))
        top, bottom = vp[1], vp[1] + vp[3]
        visible = {k: v for k, v in rows.items() if v["rect"][1] >= top - 0.5 and v["rect"][1] + v["rect"][3] <= bottom + 0.5}
        matches, why = {}, {}
        for st in ("after", "before"):
            sl = states[st]
            known = [k for k in rows if k in sl]
            if not known:
                why[st] = "no row of it drawn"
                continue
            off = statistics.median(content[k] - geo.place(sl[k]) for k in known)
            astray = [k for k in known if abs(content[k] - geo.place(sl[k]) - off) > 0.5]
            if astray:
                why[st] = ("rows off their place", astray[:4])
                continue
            # Every row this order puts fully in the viewport is drawn there, and no other.
            want = {k for k, s in sl.items() if top - 0.5 <= geo.place(s) + off - scroll and geo.place(s) + off - scroll + geo.h <= bottom + 0.5}
            if want != set(visible):
                why[st] = ("missing", sorted(want - set(visible))[:4], "extra", sorted(set(visible) - want)[:4])
                continue
            matches[st] = off
        if not matches:
            bad.append((i, "neither order", why))
            continue
        # A frame the change does not show in the viewport (a row added below it) matches both.
        st = "after" if "after" in matches else "before"
        if len(matches) == 1:
            if last_state == "after" and st == "before":
                bad.append((i, "back to the order before", why))
            last_state = st
        seen.append(st if len(matches) == 1 else "either")
        offsets.append({k: round(v, 1) for k, v in matches.items()})
        scrolls.append(round(scroll, 1))
    changed = next((i for i, s in enumerate(seen) if s == "after"), next((i for i, s in enumerate(seen) if s == "either"), None))
    moving = len(set(scrolls[changed:])) > 1 if changed is not None else False
    # The content's origin never moves: a row slid, or the rows slid together, if it does. (A
    # frame that matches both orders, a change it does not show, holds if either keeps it.)
    if offsets:
        end = offsets[-1].get("after", offsets[-1].get("before"))
        slid = [(i, o) for i, o in enumerate(offsets) if all(abs(v - end) > 0.5 for v in o.values())]
        if slid:
            bad.append(("content moved", slid[:4], "ends at", end))
    return not bad, {"frames": len(frames), "first_after": changed, "scrolling_after": moving, "moved": len(set(scrolls)) > 1, "scroll": scrolls[:1] + scrolls[-1:], "bad": bad[:5]}


def record(a, act, settle=0.6):
    a.inspect.call("lists", record=True)
    act()
    a.inspect.call("idle", timeout=5)
    time.sleep(settle)
    rec = a.inspect.call("lists", record=False) or {}
    return [f["nodes"] for f in rec.get("drawn", [])]


ONLY = re.compile(sys.argv[sys.argv.index("--only") + 1]) if "--only" in sys.argv else None


def wanted(name):
    return ONLY is None or ONLY.search(name)


def main():
    watch = ",".join(f"{k}-*" for k in (*KINDS, "ctrl")) + ",virt,tmpl"
    a = App(bundle=os.path.join(HERE, "app", "dist", "lists.mjs"), size="1340x360", env={"KIT_WATCH_DRAWN": watch})
    try:
        a.wait_first_frame()
        a.wait_sockets()
        a.inspect.idle(5)
        time.sleep(0.5)
        frames = record(a, lambda: None, settle=0.2) or record(a, lambda: a.inspect.act("do-reset"))
        geos = {k: Geometry(k, frames[-1]) for k in (*KINDS, "ctrl")}
        # The sidebar's header is its own height, read from rows of both groups. A list fills only
        # what is near its viewport (the renderer fills its overscan lazily since its base of
        # 2026-12-21, T042), so a list showing only the first group is read again scrolled to where
        # the groups meet, and put back.
        for k in KINDS:
            if spec(k)["grouped"] and not spec(k)["heads"] and not geos[k].both:
                # The frames of the scroll itself: a frame recorded at rest after it may not come.
                vp, y = spec(k)["viewport"], (N // 2 - 4) * geos[k].h
                more = record(a, lambda: a.inspect.call("scroll", id=vp, y=y), settle=0.6)
                both = [g for g in (Geometry(k, f) for f in more) if g.both]
                if both:
                    geos[k] = both[-1]
                a.inspect.call("scroll", id=spec(k)["viewport"], y=0)
                a.inspect.idle(5)
                time.sleep(0.3)
        print("geometry: " + ", ".join(f"{k} row {g.h:g} gap {g.gap:g}" for k, g in geos.items()), flush=True)

        def reset():
            a.inspect.act("do-reset")
            a.inspect.idle(5)
            for k in (*KINDS, "ctrl"):
                a.inspect.call("scroll", id=spec(k)["viewport"], y=0)
            a.inspect.idle(5)
            time.sleep(0.3)

        ops = ["add-top", "add-mid", "add-end", "remove", "remove-new", "move", "regroup", "remount", "rekey"]
        # Done before the change, not checked: `remove-new` removes rows that were added first.
        before_ops = {"remove-new": ("add-top", "add-mid")}

        def prepare(op):
            d = initial()
            for b in before_ops.get(op, ()):
                a.inspect.act(f"do-{b}")
                a.inspect.idle(5)
                d = apply(b, d)
            time.sleep(0.6 if op in before_ops else 0)
            return d
        # At rest: one change, every kind at once.
        for op in ops:
            if not any(wanted(f"lists.{k}.{op}.rest") for k in KINDS):
                continue
            reset()
            d0 = prepare(op)
            d1 = apply(op, d0) if op not in ("remount", "rekey") else d0
            fr = record(a, lambda: a.inspect.act(f"do-{op}"))
            for k in KINDS:
                ok, det = judge(k, fr, d0, d1, geos[k])
                check(f"lists.{k}.{op}.rest", ok, det)
            if op in CONTROL_OPS:
                ok, det = judge("ctrl", fr, d0, d1, geos["ctrl"])
                check(f"lists.control.{op}.caught", not ok, det)
        # While gliding: a flick on one list, then the change.
        for k in KINDS:
            for op in ops:
                if not wanted(f"lists.{k}.{op}.glide"):
                    continue
                reset()
                d0 = prepare(op)
                d1 = apply(op, d0) if op not in ("remount", "rekey") else d0
                x, y = centre(a, KINDS[k]["viewport"])

                def flick():
                    # Over the list's viewport (a move to where the pointer already is sends
                    # nothing; the window keeps the pointer's place even if it lost focus, T071).
                    pointer("move", int(x), int(y))
                    pointer("swipe", 360, 6, 8)
                    time.sleep(0.12)
                    a.inspect.act(f"do-{op}")
                fr = record(a, flick, settle=1.2)
                ok, det = judge(k, fr, d0, d1, geos[k])
                if not det["moved"]:
                    det["note"] = "the flick did not move the list"
                elif not det["scrolling_after"]:
                    # The flick had stopped before the change: not the case asked.
                    det["note"] = "not gliding at the change"
                check(f"lists.{k}.{op}.glide", ok and det["scrolling_after"], det)
        # At speed, no change (T042): a list builds the rows near its viewport as it scrolls (the
        # renderer fills its overscan on demand), so a fast flick and a drag of the scroll bar
        # through the sidebar and the template list must show every row the viewport holds, in
        # its place, in every frame: no frame with a row or a header missing.
        for k in ("side", "tmpl"):
            vp = KINDS[k]["viewport"]
            for how in ("fling", "bar-drag"):
                if not wanted(f"lists.{k}.{how}"):
                    continue
                reset()
                d0 = initial()
                x, y = centre(a, vp)
                w, h = frames[-1][vp]["rect"][2:] if vp in frames[-1] else (0, 0)

                def fast():
                    pointer("move", int(x), int(y))
                    if how == "fling":
                        pointer("swipe", 120, 4, 6)
                        return
                    # The overlay bar shows on a scroll; its thumb starts at the track's top.
                    pointer("scroll", 1)
                    time.sleep(0.2)
                    bx, by = int(x + w / 2 - 5), int(y - h / 2 + 12)
                    pointer("move", bx, by)
                    pointer("down")
                    for i in range(1, 13):
                        pointer("move", bx, int(by + i * (h - 24) / 12))
                    pointer("up")
                fr = record(a, fast, settle=1.2)
                ok, det = judge(k, fr, d0, d0, geos[k])
                check(f"lists.{k}.{how}", ok and det["moved"], det)
    finally:
        a.stop()
    print(f"{len(failures)} failures", flush=True)
    sys.exit(len(failures))


if __name__ == "__main__":
    main()
