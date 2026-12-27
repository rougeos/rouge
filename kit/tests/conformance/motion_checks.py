"""The conformance groups of motion (run.py): motion, enter-delay, and first-frame
(first_frame.py)."""
import math, os, subprocess, time

from kitapp import App, NODE, RUN, find, ids, centre, pointer  # noqa: E402
from verdicts import check, results


def t_motion():
    """Motion from app code (tests/conformance/motion/main.tsx): a change the app's own code
    makes, on an element with a transition or spring class, animates: what is drawn passes
    through values between the start and the end, and reaches the end. Elements that ask for no
    motion land at once; the first render, an appearance switch and rows a virtual list brings
    in while scrolling land at once. Sampled with the inspect interface's `drawn`."""
    kit = os.path.abspath(os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", ".."))
    bundle = os.path.join(RUN, "motion.mjs")
    subprocess.run([NODE, os.path.join(kit, "packages", "cli", "node", "cli.mjs"), "build", "--entry", "tests/conformance/motion/main.tsx",
                    "--out", bundle, "--css", "tests/conformance/motion/app.css"], cwd=kit, check=True, capture_output=True, timeout=120)
    a = App(bundle=bundle, size="600x800", n=5)
    ins = a.inspect

    def drawn(*ids):
        return ins.call("drawn", ids=list(ids))

    def run(press, ids, span=0.8):
        """Press (or call), then sample what is drawn for `ids` for `span` seconds."""
        t0 = time.time()
        press()
        out = []
        while time.time() - t0 < span:
            out.append((round((time.time() - t0) * 1000), drawn(*ids)))
        ins.idle(5)
        out.append(("end", drawn(*ids)))
        return out

    def series(samples, id, f):
        return [(t, None if d[id] is None else round(f(d[id]), 3)) for t, d in samples]

    def between(xs, lo, hi):
        """Values strictly between the start and the end, with some margin."""
        m = (hi - lo) * 0.03
        return [x for _, x in xs if x is not None and lo + m < x < hi - m]

    w = lambda d: d["bounds"][2]
    y = lambda d: d["bounds"][1]
    try:
        a.wait_first_frame()
        a.wait_sockets()
        # First render: an element with an entrance, present from the first frame, is drawn whole.
        first = drawn("at-start")["at-start"]
        check("motion.first-render", first and first["opacity"] == 1 and not first["moving"], first)
        ins.call("appearance", dark=False)
        ins.idle(5)

        # Sampling is timed by this script, so a busy machine can leave a gap of a hundred
        # milliseconds between samples and miss a short motion. A scenario whose checks fail
        # with such a gap in its first 300 ms is played again (up to three times); a failure
        # with dense samples is reported at once.
        def dense(samples):
            ts = [t for t, _ in samples if t != "end" and t <= 300]
            return len(ts) > 2 and max(b - a_ for a_, b in zip(ts, ts[1:])) < 50

        def tried(scenario, tries=3):
            for i in range(tries):
                results, sampled = scenario()
                if all(ok for _, ok, _ in results) or i == tries - 1 or all(dense(s) for s in sampled):
                    break
            for name, ok, seen in results:
                check(name, ok, dict(seen, attempts=i + 1))

        state = {"wide": False, "open": False}

        def toggled():
            if state["wide"]:
                a.action("toggle")
                ins.idle(5)
            s = run(lambda: a.action("toggle"), ["tween", "spring", "plain", "fader", "follower"])
            state["wide"] = True
            tw, sp, pl = series(s, "tween", w), series(s, "spring", w), series(s, "plain", w)
            # The sibling the tween pushes moves with it, instead of jumping to where it ends up.
            fx = series(s, "follower", lambda d: d["bounds"][0])
            x1 = fx[-1][1]
            gap = x1 - tw[-1][1]  # the follower's x minus the tween's width, at rest
            mids = between(tw, 40, 240)
            op, sc = series(s, "fader", lambda d: d["opacity"]), series(s, "fader", lambda d: d["scale"])
            return [
                ("motion.sibling-follows", len(between(fx, x1 - 200, x1)) >= 2 and all(abs(f[1] - (t[1] + gap)) < 1.5 for f, t in zip(fx, tw)),
                 {"follower_x": fx[:10] + fx[-1:]}),
                ("motion.transition", len(mids) >= 2 and all(b >= a_ - 0.01 for a_, b in zip(mids, mids[1:])) and tw[-1][1] == 240,
                 {"tween_width": tw[:12] + tw[-1:]}),
                ("motion.spring", len(between(sp, 40, 240)) >= 2 and sp[-1][1] == 240, {"spring_width": sp[:12] + sp[-1:]}),
                ("motion.none-asked-lands-at-once", not between(pl, 40, 240) and pl[-1][1] == 240, {"plain_width": pl[:4] + pl[-1:]}),
                ("motion.paint", len(between(op, 0.2, 1.0)) >= 2 and len(between(sc, 1.0, 1.1)) >= 2 and op[-1][1] == 0.2 and sc[-1][1] == 1.1,
                 {"opacity": op[:10] + op[-1:], "scale": sc[:10] + sc[-1:]}),
            ], [s]
        tried(toggled)

        # A spring that gets a new target mid-flight keeps going from where it is (and with its
        # velocity) instead of jumping to either end.
        def retargeted():
            if not state["wide"]:
                a.action("toggle")
                ins.idle(5)
            a.action("toggle")  # back to narrow
            time.sleep(0.12)
            before = w(drawn("spring")["spring"])
            s = run(lambda: a.action("toggle"), ["spring"])  # wide again, mid-flight
            state["wide"] = True
            sp = series(s, "spring", w)
            # The press takes a moment to land, so `before` is context only. Kept velocity shows
            # as the width going on shrinking for a while after the new (wider) target lands,
            # then turning; a jump or a restart would show as a sample at either end or a step
            # of half the travel. Only the first 250 ms count, where the turn happens.
            mid = [x for t, x in sp[:-1] if t < 250]
            steps = [abs(b - a_) for a_, b in zip(mid, mid[1:])]
            return [("motion.retarget", bool(mid) and 40 < before < 240 and mid[0] not in (40.0, 240.0) and min(mid) < mid[0]
                     and max(steps, default=0) < 100 and sp[-1][1] == 240,
                     {"before": round(before, 1), "after": sp[:8] + sp[-1:], "largest_step": round(max(steps, default=0), 1)})], [s]
        tried(retargeted)

        # A curve that leaves 0..1 plays exactly (T147): 250 ms of cubic-bezier(0.34, 1.4, 0.64,
        # 1) passes each end by 5.3% of the travel (10.6 px of 200) and is at rest by 250 ms,
        # growing and shrinking alike. A spring of the same overshoot would still be moving.
        def overshoot():
            out, sampled = [], []
            for wide in (True, False):
                if state["wide"] == wide:
                    a.action("toggle")
                    ins.idle(5)
                # From rest at the other end: a turn that starts while the last one is still
                # moving reverses it, on a shorter way with a smaller overshoot.
                start = 40 if wide else 240
                for _ in range(50):
                    if w(drawn("overshoot")["overshoot"]) == start:
                        break
                    time.sleep(0.05)
                time.sleep(0.1)
                s = run(lambda: a.action("toggle"), ["overshoot"], span=0.6)
                state["wide"] = wide
                ov = [(t, x) for t, x in series(s, "overshoot", w) if x is not None]
                end = 240 if wide else 40
                past = max(x - 240 for _, x in ov) if wide else max(40 - x for _, x in ov)
                out.append((f"motion.overshoot-{'grow' if wide else 'shrink'}", 6 <= past <= 12 and ov[-1][1] == end,
                            {"past_the_end": round(past, 2), "width": [p for i, p in enumerate(ov) if i == 0 or p[1] != ov[i - 1][1]]}))
                sampled.append(s)
            return out, sampled
        tried(overshoot)

        # A change made by a timer, with no input in the window when it lands.
        def timed():
            s = run(lambda: a.action("timer"), ["timed"], span=0.9)
            tm = series(s, "timed", w)
            lo, hi = sorted([tm[0][1], tm[-1][1]])
            after = [(t - 300, d) for t, d in s if t != "end" and t >= 300]
            return [("motion.from-a-timer", len(between(tm, lo, hi)) >= 2 and (lo, hi) == (40.0, 240.0),
                     {"timed_width": [x for x in tm if x[1] not in (lo, hi)][:10] + tm[-1:]})], [after]
        tried(timed)

        # Enter and exit: the popup scales and fades in, then fades out and is removed; a
        # second element leaves on the design's ease-in curve.
        def opened():
            if state["open"]:
                a.action("open")
                ins.idle(5)
            s = run(lambda: a.action("open"), ["popup"], span=0.5)
            state["open"] = True
            op, sc = series(s, "popup", lambda d: d["opacity"]), series(s, "popup", lambda d: d["scale"])
            return [("motion.enter", len(between(op, 0, 1)) >= 2 and len(between(sc, 0.9, 1.0)) >= 1 and op[-1][1] == 1,
                     {"opacity": op[:10] + op[-1:], "scale": sc[:10]})], [s]
        tried(opened)

        def closed():
            if not state["open"]:
                a.action("open")
                ins.idle(5)
            s = run(lambda: a.action("open"), ["popup", "ease-in-exit"], span=0.5)
            state["open"] = False
            op = series(s, "popup", lambda d: d["opacity"])
            exiting = [t for t, d in s if d["popup"] and d["popup"]["exiting"]]
            # `transition duration-200 ease-in exit-fade`: the exit plays on the exact curve,
            # slow at first: 50 to 90 ms after it starts (a quarter to under half of the way), an
            # ease-in fade (0.4, 0, 1, 1) has done at most about a third, where an ease-out one
            # would have done most of it.
            ei = series(s, "ease-in-exit", lambda d: d["opacity"])
            t0 = next((t for t, x in ei if x is not None and x < 0.999), None)
            early = [x for t, x in ei if t0 is not None and t != "end" and x is not None and 50 <= t - t0 <= 90]
            return [
                ("motion.exit", len(between(op, 0, 1)) >= 2 and bool(exiting) and op[-1][1] is None, {"opacity": op[:10] + op[-1:]}),
                ("motion.exit-ease-in", len(between(ei, 0, 1)) >= 2 and ei[-1][1] is None and bool(early) and min(early) > 0.55,
                 {"opacity": ei[:14] + ei[-1:], "50_to_90ms_in": early}),
            ], [s]
        tried(closed)

        # Added in an animated commit without an entrance: drawn whole from its first frame.
        s = run(lambda: a.action("add-plain"), ["added"], span=0.4)
        seen = [d["added"] for _, d in s if d["added"]]
        check("motion.no-entrance-appears-whole", seen and all(d["opacity"] == 1 and d["bounds"] == d["target"] for d in seen),
              {"first_seen": seen and seen[0]})

        # Layout: a row inserted above moves the rows below; removed, they close up.
        s = run(lambda: a.action("insert"), ["item-a", "item-new"], span=0.6)
        ya = series(s, "item-a", y)
        y1 = ya[-1][1]  # one row (20 points) lower than where it was
        check("motion.layout", len(between(ya, y1 - 20, y1)) >= 2 and ya[0][1] < y1, {"item_a_y": ya[:10] + ya[-1:]})
        a.action("insert")
        ins.idle(5)

        # The appearance switch lands at once, even on an element with a transition: no colour
        # between the light and the dark one is ever drawn.
        light_fill = drawn("swatch")["swatch"]["fill"]
        s = run(lambda: ins.call("appearance", dark=True), ["swatch"], span=0.5)
        fills = [d["swatch"]["fill"] for _, d in s]
        check("motion.appearance-lands-at-once", light_fill == "#ff0000ff" and set(fills) <= {"#ff0000ff", "#0000ffff"} and fills[-1] == "#0000ffff",
              {"before": light_fill, "fills_drawn_after": sorted(set(fills))})
        ins.call("appearance", dark=False)
        ins.idle(5)

        # A pressed control never changes size or place and never pops on release: with a real
        # pointer held down then released, frame by frame, its bounds and scale stay put while its
        # colour changes (press-plain: only active:bg-*; press-transition: the same with a
        # transition class). The press also changes app state, as a control's does.
        def pixel(pid, d):
            """The colour drawn at the middle of the element, from the backend's own snapshot."""
            from PIL import Image
            path = os.path.join(RUN, "motion-press.png")
            ins.call("snapshot", path=path)
            im = Image.open(path).convert("RGB")
            b = d["bounds"]
            k = im.size[0] / 600  # the window is 600 points wide
            return "#%02x%02x%02x" % im.getpixel((int((b[0] + b[2] / 2) * k), int((b[1] + b[3] / 2) * k)))

        for pid in ("press-plain", "press-transition"):
            x, yy = centre(a, pid)
            pointer("move", int(x), int(yy))
            time.sleep(0.2)
            rest = drawn(pid)[pid]
            before_px = pixel(pid, rest)
            count0 =(find(a.tree(), "counter") or {}).get("label")
            seen, t0 = [], time.time()
            pointer("down")
            while time.time() - t0 < 0.35:
                seen.append(("down", round((time.time() - t0) * 1000), drawn(pid)[pid]))
            held = pixel(pid, rest)
            pointer("up")
            t1 = time.time()
            while time.time() - t1 < 0.5:
                seen.append(("up", round((time.time() - t1) * 1000), drawn(pid)[pid]))
            ins.idle(5)
            after = pixel(pid, rest)
            moved = [(p, t, d["bounds"], d["target"], d["scale"]) for p, t, d in seen
                     if d["bounds"] != rest["bounds"] or d["target"] != rest["bounds"] or d["scale"] != rest["scale"] or d["moving"]]
            # The press landed: the app's state changed (the press colour is painted by the
            # renderer as a state, which `drawn` does not report).
            count1 = (find(a.tree(), "counter") or {}).get("label")
            check(f"motion.press-stays-put.{pid}", not moved and count1 != count0 and held != before_px and after == before_px,
                  {"rest": [rest["bounds"], rest["scale"]], "samples": len(seen), "moved": moved[:4], "count": [count0, count1],
                   "colour_at_rest_held_released": [before_px, held, after]})
            ins.idle(5)

        # Pressed and released colours change at once (owner: the pressed state is not
        # animated): with a real pointer held down, every frame drawn from the first one after
        # the press has the full pressed colour, and every frame from the first one after the
        # release has the rest colour; no colour in between, in either direction. Frames are the
        # backend's own snapshots, taken back to back.
        def frames_after(action, pid, rest, ms):
            action()
            out, t0 = [], time.time()
            while time.time() - t0 < ms / 1000:
                out.append(pixel(pid, rest))
            return out

        for pid in ("press-plain", "press-transition"):
            x, yy = centre(a, pid)
            pointer("move", int(x), int(yy))
            time.sleep(0.2)
            ins.idle(5)
            rest = drawn(pid)[pid]
            rest_px = pixel(pid, rest)
            down = frames_after(lambda: pointer("down"), pid, rest, 300)
            pressed_px = down[-1]
            up = frames_after(lambda: pointer("up"), pid, rest, 300)
            ins.idle(5)
            # The first snapshot may still be the frame before the event reached the app (the
            # pointer goes through the compositor); after the first change, nothing but the end.
            def clean(seq, before, after):
                i = next((k for k, c in enumerate(seq) if c != before), len(seq))
                return i <= 2 and all(c == after for c in seq[i:])
            check(f"motion.press-instant.{pid}", pressed_px != rest_px and clean(down, rest_px, pressed_px) and clean(up, pressed_px, rest_px),
                  {"rest": rest_px, "pressed": pressed_px, "down": down[:8], "up": up[:8], "frames": [len(down), len(up)]})

        # Rows a virtual list brings in while scrolling do not play their entrance or fly in:
        # the React list, and the template list whose rows the core builds (docs/lists.md).
        for list_id, prefix, name in (("vlist", "v-", "virtual-rows-land"), ("tlist", "t-", "template-rows-land")):
            x, yy = centre(a, list_id)
            pointer("move", int(x), int(yy))
            before = set(ids(a.tree(), prefix))
            for _ in range(30):
                pointer("scroll", 10)
            # While the list glides, every row is drawn short of its resting place by the same
            # distance; a row that flew in on its own would be off by more than the others.
            t0, fresh, off = time.time(), {}, []
            while time.time() - t0 < 1.0:
                now = ids(a.tree(), prefix)
                new = [k for k in now if k not in before]
                if not new:
                    continue
                got = drawn(*now)
                glide = [d["target"][1] - d["bounds"][1] for k, d in got.items() if d and k in before]
                for k in new:
                    d = got.get(k)
                    if d and k not in fresh:
                        fresh[k] = d
                    if d and glide:
                        off.append(abs((d["target"][1] - d["bounds"][1]) - glide[0]))
            faded = {k: d for k, d in fresh.items() if d["opacity"] < 1 or d["exiting"]}
            check(f"motion.{name}", len(fresh) > 0 and not faded and max(off, default=0) < 1,
                  {"new_rows": len(fresh), "faded": list(faded.items())[:3], "largest_offset_from_glide": round(max(off, default=0), 2)})

        # A record the app inserts: its row appears whole and in place at once, its entrance
        # class notwithstanding (D62: no entrance motion on list rows by default).
        a.inspect.call("scroll", id="tlist", y=0)
        ins.idle(3)
        # (`target` leaves out the list's scroll offset, which the renderer's scroll anchoring
        # changes when a row is inserted above the visible ones; so the row is judged by being
        # drawn whole at first sight and never moving after.)
        a.action("t-insert")
        t0, frames = time.time(), []
        while time.time() - t0 < 0.8:
            d = drawn("t--2001", "t-0")
            if d.get("t--2001"):
                frames.append(d)
        ins.idle(3)
        end = drawn("t--2001", "t-0")
        still = all(f[k]["bounds"] == end[k]["bounds"] for f in frames for k in ("t--2001", "t-0") if f.get(k) and end.get(k))
        whole = all(f["t--2001"]["opacity"] == 1 and f["t--2001"]["scale"] == 1 for f in frames)
        check("motion.template-insert-lands", len(frames) > 0 and still and whole,
              {"samples": len(frames), "first": frames[0] if frames else None, "end": end})

        # At its top, a list shows a row inserted first (as a Mac table does); scrolled away, it
        # keeps the rows in view where they are (docs/lists.md, "Inserting at the top").
        def offset(list_id):
            return next((l["offset"] for l in ins.call("lists")["lists"] if l["id"] == list_id), None)
        box = drawn("tlist")["tlist"]
        top = {"offset": offset("tlist"), "new_y": end["t--2001"] and end["t--2001"]["bounds"][1], "list_y": box["bounds"][1]}
        check("lists.insert-at-top-shows", top["offset"] == 0 and top["new_y"] == top["list_y"], top)
        a.inspect.call("scroll", id="tlist", y=400)
        ins.idle(3)
        seen = drawn("t-22")["t-22"]
        a.action("t-insert")
        ins.idle(3)
        after = drawn("t-22")["t-22"]
        away = {"offset_before": 400, "offset_after": offset("tlist"), "t-22_before": seen and seen["bounds"][1], "t-22_after": after and after["bounds"][1]}
        check("lists.insert-above-keeps-view", seen is not None and after is not None and seen["bounds"][1] == after["bounds"][1], away)
    finally:
        a.stop()


def t_enter_delay():
    """An entrance that starts a set time after its element appears (`enter-delay-*`, T744;
    tests/conformance/motion/delay.tsx), read from every frame the window draws (the backend's
    frame recorder, KIT_WATCH_DRAWN):

    - `enter-delay.on-time`: the fade starts within one frame (at 60 Hz) of the 40 ms asked,
      while the app's thread is busy for 120 ms, because the renderer keeps the time;
    - `enter-delay.a-timer-is-late`: the same content put there by the app's own 40 ms timer is
      not within that frame, so the check above can tell one from the other;
    - `enter-delay.takes-its-place`: what is beside it stands where it ends up from the first
      frame, and nothing of the element is seen before its time;
    - `enter-delay.removed-unseen`: removed while it waits, it goes without being drawn;
    - `enter-delay.keeps-focus`: given the focus while it waits, it has it then and at the end;
    - `enter-delay.scroll-area`: a scroll area waits too, though what enters is the wrapper that
      holds its scroll bar; `.scroll-area-curve`: and it fades on its own motion class (0.4 s),
      not on the renderer's spring of 0.3 s, as it did until T291;
    - `enter-delay.reduced`: with reduced motion the wait stays and the entrance is a fade alone.

    And the standard entrance and exit by their names (T1596), read in the same way:

    - `standard-motion.plain`, `.blur`: `enter-standard` and `exit-standard`, and the two with
      `-blur`. In on a spring of 0.25 s and out on one of 0.2 s, from and back to 96% of the size,
      with no blur, or with one of 5 points (an eighth of the 40 of its smaller side) that goes
      with the fade;
    - `standard-motion.plain.ends`, `.blur.ends`: at most two frames are drawn after a way's end,
      where what is left of it cannot be seen (1/512: 0.34 s in, 0.27 s out; T1696);
    - `standard-motion.reduced`: with reduced motion both only fade, in and out.

    The start is worked out from each frame's opacity, on the spring it fades on (the standard's
    Appear: 0.25 s, no bounce). So it does not depend on which frames the machine drew."""
    kit = os.path.abspath(os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", ".."))
    bundle = os.path.join(RUN, "motion-delay.mjs")
    subprocess.run([NODE, os.path.join(kit, "packages", "cli", "node", "cli.mjs"), "build", "--entry", "tests/conformance/motion/delay.tsx",
                    "--out", bundle, "--css", "tests/conformance/motion/app.css"], cwd=kit, check=True, capture_output=True, timeout=120)
    a = App(bundle=bundle, size="420x240", n=5, env={"KIT_WATCH_DRAWN": "edge,late,next"})
    ins = a.inspect
    ASKED, FRAME = 40, 1000 / 60

    def recorded(act, since="edge", presents=True):
        """The frames drawn while `act` runs: (ms since the first one that draws `since`, nodes);
        with `presents`, one more is asked for at the end."""
        ins.idle(5)
        time.sleep(0.2)
        ins.call("lists", record=True)
        act()
        ins.idle(5)
        if presents:
            ins.present()
        frames = [(f["at"], f["nodes"]) for f in ins.call("lists", record=False).get("drawn") or []]
        t0 = next((t for t, n in frames if since in n), None)
        return [(round(t - t0, 1), n) for t, n in frames if t0 is not None and t >= t0]

    def shown(case, span=0.7):
        def act():
            a.action(f"show-{case}")
            time.sleep(span)
        frames = recorded(act)
        a.action(f"show-{case}")
        return frames

    def opacity(frames):
        return [(t, round(n["late"]["opacity"], 3) if "late" in n else None) for t, n in frames]

    def since_start(p):
        """How long (ms) a spring of 0.25 s with no bounce takes to go `p` of its way."""
        lo, hi = 0.0, 40.0
        for _ in range(60):
            x = (lo + hi) / 2
            lo, hi = (x, hi) if 1 - (1 + x) * math.exp(-x) < p else (lo, x)
        return lo / (2 * math.pi / 0.25) * 1000

    def started(frames):
        """When the fade began, the median over the frames that are well inside it."""
        at = sorted(t - since_start(p) for t, p in opacity(frames) if p is not None and 0.05 < p < 0.95)
        return round(at[len(at) // 2], 1) if at else None

    def duration(op):
        """The duration (s) of the spring with no bounce that the fade is on: the slope of the
        time each frame was drawn over the time a spring of 0.25 s takes to get as far."""
        at = [(since_start(p), t) for t, p in op if p is not None and 0.05 < p < 0.95]
        if len(at) < 4:
            return None
        mx, mt = sum(x for x, _ in at) / len(at), sum(t for _, t in at) / len(at)
        return round(0.25 * sum((x - mx) * (t - mt) for x, t in at) / sum((x - mx) ** 2 for x, _ in at), 3)

    def standard(case):
        """The frames of a case coming and those of it going, each (ms, opacity, scale, blur), and
        when every frame of each way was drawn (ms), with the case in it or not."""
        def press():
            a.action(f"show-{case}")
            time.sleep(0.6)
        ways = recorded(press, presents=False), recorded(press, since="late", presents=False)
        return [[(t, n["late"]["opacity"], n["late"]["scale"], n["late"]["blur"]) for t, n in frames if "late" in n] for frames in ways], [[t for t, _ in frames] for frames in ways]

    def standard_verdict(case, radius):
        (coming, going), drawn = standard(case)
        took = [duration([(t, p) for t, p, _, _ in coming]), duration([(t, 1 - p) for t, p, _, _ in going])]
        parts = [f for f in coming + going if 0.02 < f[1] < 0.98]
        # The blur to three quarters of a point, as near as the frames come to it beside a scale (T203).
        off = [[round(x, 3) for x in f] for f in parts if abs(f[2] - (0.96 + 0.04 * f[1])) > 0.004 or abs(f[3] - radius * (1 - f[1])) > (0.75 if radius else 0)]
        # Half the 0.05 s between the two ways, so that one taken for the other fails.
        timed = all(d is not None and abs(d - asked) < 0.025 for d, asked in zip(took, (0.25, 0.2)))
        check(f"standard-motion.{case}", timed and not off, {"springs_s": took, "asked_s": [0.25, 0.2], "frames_part_way": len(parts), "widest_blur": max((f[3] for f in parts), default=None), "off_t_opacity_scale_blur": off[:8]})
        ends = [since_start(1 - 1 / 512) * asked / 0.25 for asked in (0.25, 0.2)]
        after = [[t for t in ts if t > end] for ts, end in zip(drawn, ends)]
        check(f"standard-motion.{case}.ends", all(len(ts) > 4 for ts in drawn) and all(len(ts) <= 2 for ts in after),
              {"ends_ms": [round(e) for e in ends], "frames": [len(ts) for ts in drawn], "after_the_end": [len(ts) for ts in after], "last_ms": [ts[-1] if ts else None for ts in drawn]})

    def seen(frames):
        return {"started_ms": started(frames), "asked_ms": ASKED, "opacity": opacity(frames)[:14]}

    try:
        a.wait_first_frame()
        a.wait_sockets()
        frames = shown("delay")
        s = started(frames)
        check("enter-delay.on-time", s is not None and abs(s - ASKED) <= FRAME, seen(frames))
        early = [(t, p) for t, p in opacity(frames) if t < ASKED - FRAME and p]
        places = {n["next"]["rect"][0] for _, n in frames if "next" in n}
        check("enter-delay.takes-its-place", bool(frames) and all("late" in n for _, n in frames) and len(places) == 1 and not early,
              {"places_of_the_next": sorted(places), "seen_early": early, "frames": len(frames)})
        frames = shown("timer")
        s = started(frames)
        check("enter-delay.a-timer-is-late", s is not None and s - ASKED > FRAME, seen(frames))

        def gone_early():
            a.action("show-wait")
            time.sleep(0.2)
            a.action("show-wait")
            time.sleep(0.8)
        frames = recorded(gone_early)
        waited = [p for _, p in opacity(frames) if p is not None]
        check("enter-delay.removed-unseen", bool(waited) and max(waited) == 0 and find(a.tree(), "late") is None, {"opacity": opacity(frames)})

        def focus():
            n = find(a.tree(), "late")
            return n is not None and "focused" in (n.get("states") or [])
        a.action("show-wait")
        time.sleep(0.2)
        waiting = {"opacity": ins.call("drawn", ids=["late"])["late"]["opacity"], "focused": focus()}
        time.sleep(1.0)
        whole = {"opacity": ins.call("drawn", ids=["late"])["late"]["opacity"], "focused": focus()}
        check("enter-delay.keeps-focus", waiting == {"opacity": 0, "focused": True} and whole == {"opacity": 1, "focused": True},
              {"waiting": waiting, "whole": whole})
        a.action("show-wait")

        op = opacity(shown("scroll"))
        first = next((t for t, p in op if p), None)
        check("enter-delay.scroll-area", first is not None and first >= 200 - FRAME and op[-1][1] == 1, {"first_seen_ms": first, "asked_ms": 200, "opacity": op[:20]})
        d = duration(op)
        check("enter-delay.scroll-area-curve", d is not None and 0.35 <= d <= 0.45, {"spring_s": d, "asked_s": 0.4, "the_renderers_own_s": 0.3})

        standard_verdict("plain", 0)
        standard_verdict("blur", 5)

        ins.call("reduced_motion", on=True)
        frames = shown("delay")
        still = {f"{case}.{way}": fs for case in ("plain", "blur") for way, fs in zip(("in", "out"), standard(case)[0])}
        ins.call("reduced_motion", on=None)
        moved = {k: [f for f in fs if f[1] > 0 and (f[2] != 1 or f[3] > 0)][:4] for k, fs in still.items()}
        faded = {k: sum(1 for f in fs if 0.02 < f[1] < 0.98) for k, fs in still.items()}
        check("standard-motion.reduced", all(faded.values()) and not any(moved.values()), {"frames_part_way": faded, "scaled_or_blurred": {k: v for k, v in moved.items() if v}})
        op = opacity(frames)
        first = next((t for t, p in op if p), None)
        scales = {n["late"]["scale"] for _, n in frames if n.get("late", {}).get("opacity")}
        check("enter-delay.reduced", first is not None and first >= ASKED - FRAME and op[-1][1] == 1 and scales == {1},
              {"first_seen_ms": first, "scales": sorted(scales), "opacity": op[:14]})
    finally:
        a.stop()


def t_first_frame():
    """The first frame is the settled frame (D70): every canvas entry of the components and the
    prototypes, switched to by a press in the sidebar, draws no frame that fades, slides or grows
    on the way to its settled picture (tests/conformance/first_frame.py; docs/backend.md, "Motion")."""
    import first_frame
    first_frame.run(check)
