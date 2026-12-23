"""The conformance groups of scrolling (run.py): scroll-replay, scroll-bar, mac-list (mac_list.py), pan-both."""
import json, os, subprocess

from verdicts import check, known_or_check, not_judged


def t_scroll_replay():
    """Our scrolling physics (a native Mac list's, the default) against AppKit's, gesture by
    gesture: each fixture in tests/data/scroll holds the scroll events an NSScrollView received
    for a gesture and the offsets it drew (tests/bench/scroll_fixture.py, docs/scrolling.md). The
    same events go through our physics headless (crates/backend-rune/examples/scroll_trace.rs,
    KIT_SCROLL_TRACE or target/release/examples/scroll_trace). AppKit draws 20 ms behind its
    events (measured on a drag, APPKIT_LAG) and in whole points at scale 1 (an offset rounded
    towards zero), so at every frame it drew after the fingers lifted, ours (aligned within a
    frame of that lag) must round to what it drew within half a point, with the same resting
    place within half a point and the deepest stretch within a point.

    A fixture with "place": "crossing" is a glide that runs into the top: the momentum AppKit
    was sent in the VM is scripted and its launch there is not a real trackpad's, so ours is
    started where its own glide reaches the top at the speed AppKit's reached it with (from
    AppKit's last frames before it), and the frames compared are those from each side's crossing:
    the stretch and the return a glide makes at an end. "place": "rest" starts ours where its
    glide comes to rest exactly at the top, and "expect" states where ours must rest and how deep
    it may stretch. A fixture with "flicks" holds real flicks on a native list (native_flicks)."""
    import glob, tempfile
    kit = os.path.abspath(os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", ".."))
    tool = os.environ.get("KIT_SCROLL_TRACE") or os.path.join(kit, "target", "release", "examples", "scroll_trace")
    if not os.path.exists(tool):
        check("scroll.replay", False, {"error": f"no {tool}: cargo build --release -p kit-backend-rune --example scroll_trace"})
        return
    lead = 0.1  # scroll_trace posts the first event 0.1 s into its trace
    APPKIT_LAG = 0.020
    FAR = 14000.0  # a start with room to glide either way

    def ours_at(s, t):
        t += lead
        for i in range(1, len(s)):
            if s[i][0] >= t:
                (t0, y0), (t1, y1) = s[i - 1], s[i]
                return y0 + (y1 - y0) * (t - t0) / (t1 - t0) if t1 > t0 else y1
        return s[-1][1]

    def trace(fx, start):
        with tempfile.NamedTemporaryFile("w", suffix=".json", delete=False) as f:
            json.dump({"name": fx["name"], "start": start, "events": fx["events"]}, f)
        r = subprocess.run([tool, f.name, "120"], capture_output=True, text=True, timeout=60)
        os.unlink(f.name)
        return json.loads(r.stdout)["samples"]

    for path in sorted(glob.glob(os.path.join(kit, "tests", "data", "scroll", "*.json"))):
        fx = json.load(open(path))
        if "flicks" in fx:
            native_flicks(tool, fx)
            default_launch(tool, fx)
            continue
        lift = max((e["t"] for e in fx["events"] if e["phase"] in (4, 8)), default=0.0)
        place, start, placed = fx.get("place"), fx["start"], {}
        if place in ("crossing", "rest"):
            # Ours from far away, toward the top: where its glide is as fast as AppKit's at the
            # crossing (or at rest), counted from the start, is where the top goes.
            far = trace(fx, FAR)
            moved = [(t, y) for t, y in far if t - lead >= lift]
            if place == "crossing":
                ak = fx["appkit"]
                # AppKit's speed where it crosses: its last three frames before the top give two
                # speeds, carried on to the moment it reaches the top (its glide is slowing).
                i = next(i for i, (t, y) in enumerate(ak) if t >= lift and y <= 0)
                (t1, y1), (t2, y2), (t3, y3) = ak[i - 3:i]
                v12, v23 = (y1 - y2) / (t2 - t1), (y2 - y3) / (t3 - t2)
                t_top = t3 + y3 / v23
                v_ak = v23 + (v23 - v12) / ((t3 - t1) / 2) * (t_top - (t2 + t3) / 2)
                at = next(((t, y) for (t, y), (t2, y2) in zip(moved, moved[1:]) if (y - y2) / (t2 - t) <= v_ak), moved[-1])
                placed = {"appkit_speed": round(v_ak), "at": round(at[0] - lead - lift, 3)}
            else:
                at = moved[-1]
            start = FAR - at[1]
            placed["start"] = round(start, 1)
        s = trace(fx, start)
        if "expect" in fx:
            # No AppKit recording: what ours must do (where it rests, how deep it stretches).
            want = fx["expect"]
            got = {"end": round(s[-1][1], 2), "stretch": round(min(0, min(y for _, y in s)), 2)}
            ok = abs(got["end"] - want["end"]) <= 0.5 and abs(got["stretch"] - want["stretch"]) <= 1.0
            check(f"scroll.replay.{fx['name']}", ok, {"placed": placed, "ours": got, "expected": want})
            continue
        ak = fx["appkit"]
        def off(y, v):
            # How far ours (v) is from the interval of true offsets AppKit's whole point y shows.
            lo, hi = (y - 1, y) if y <= 0 else (y, y + 1)
            if y == 0:
                lo, hi = -1, 1
            return 0.0 if lo - 0.5 < v <= hi + 0.5 else (v - hi if v > hi else v - lo)
        # The shape, not the latency: the best alignment within a frame of AppKit's lag (each
        # side's own frame timing moves its curve by up to a frame; latency is measured apart).
        # Compared after the fingers lift; a mouse wheel has no fingers, so every frame.
        base, since = APPKIT_LAG, lift
        if place == "crossing":
            ak_cross = next((t for t, y in ak if t >= lift and y <= 0), None)
            our_cross = next((t - lead for t, y in s if t - lead >= lift and y <= 0), None)
            if ak_cross is not None and our_cross is not None:
                base, since = ak_cross - our_cross, ak_cross
            else:
                since = float("inf")  # no crossing on one side: resting place and stretch only
        best = None
        for shift in (base + k / 1000 for k in range(-17, 18)):
            after = [(t, y, ours_at(s, t - shift)) for t, y in ak if t >= since]
            w = max(after, key=lambda x: abs(off(x[1], x[2]))) if after else None
            score = sum(abs(off(y, v)) for _, y, v in after)
            if best is None or score < best[0]:
                best = (score, w, shift)
        worst = best[1]
        end_diff = s[-1][1] - ak[-1][1]
        stretch_ak = min(0, min(y for _, y in ak))
        stretch_ours = min(0, min(y for _, y in s))
        ok = abs(end_diff) <= 0.5 and abs(stretch_ours - stretch_ak) <= 1.0 and (worst is None or off(worst[1], worst[2]) == 0.0)
        known_or_check(f"scroll.replay.{fx['name']}", ok, {**({"placed": placed} if placed else {}),
            "end": [round(s[-1][1], 2), ak[-1][1]], "stretch": [round(stretch_ours, 2), stretch_ak],
            "worst_after_lift": worst and {"t": worst[0], "appkit": worst[1], "ours": round(worst[2], 2)},
            "aligned_ms": round(best[2] * 1000)}, fx.get("known"))


def native_flicks(tool, fx):
    """Flicks of a real trackpad on a native list (tests/bench/scroll_native_flicks.py; the
    AppKit reference's recordings of the owner's hands, 2026-12-16 and 17): each flick's finger
    events, with their own timestamps, go through our physics headless, and our glide is compared
    with the offsets the native list drew for them, from its first glide frame to where it stopped
    (the system's momentum ending, the next touch, or an end of the list). The native list's
    drawing lag and its offset at the lift are not ours to match, so ours is aligned to its path
    by the best shift (up to 60 ms) and offset, and the rms of what is left is compared with the
    path's length: the median under 2%, and no more than a tenth of the flicks over 5%. Traced
    with the default launch (the fitted one, the owner's choice in T080), with nothing set. Also
    reported, and the median held within 10%: the distance ours covers over the native list's
    glide (the same span of time, aligned as above) against the distance it drew. Its
    launch was 0.51 of ours before the launch was fitted (median rms 36% of the path). Until
    2026-12-17 this check compared our glide with the system's momentum events (owner-flicks:
    start, distance, time and speed at 0.25 s against the momentum macOS sent), which a native
    list does not draw."""
    import tempfile, statistics
    lead, fps = 0.1, 240
    rel, out, dist = [], [], []
    for fl in fx["flicks"]:
        with tempfile.NamedTemporaryFile("w", suffix=".json", delete=False) as f:
            json.dump({"name": fx["name"], "start": fx["start"], "events": fl["events"]}, f)
        env = dict(os.environ)
        env.pop("SCROLL_LAUNCH", None)  # the default launch
        r = subprocess.run([tool, f.name, str(fps)], capture_output=True, text=True, timeout=60, env=env)
        os.unlink(f.name)
        s = json.loads(r.stdout)["samples"]
        sign = 1 if sum(-e["dy"] for e in fl["events"]) > 0 else -1
        y_lift = next(y for t, y in s if t - lead >= fl["lift"])
        ours = [(t - lead, (y - y_lift) * sign) for t, y in s]

        def at(t):
            for i in range(1, len(ours)):
                if ours[i][0] >= t:
                    (t0, y0), (t1, y1) = ours[i - 1], ours[i]
                    return y0 + (y1 - y0) * (t - t0) / (t1 - t0)
            return ours[-1][1]
        native = fl["native"]["frames"]
        best = None
        for k in range(-10, 61):
            d = [at(t - k / 1000) - y for t, y in native]
            mean = sum(d) / len(d)
            rms = (sum((x - mean) ** 2 for x in d) / len(d)) ** 0.5
            if best is None or rms < best[0]:
                best = (rms, k)
        path = native[-1][1] - native[0][1]
        rel.append(best[0] / max(path, 1.0))
        k = best[1] / 1000
        dist.append((at(native[-1][0] - k) - at(native[0][0] - k)) / max(path, 1.0))
        out.append([round(path), round(best[0], 1)])
    med = statistics.median(rel)
    over = sum(1 for v in rel if v > 0.05)
    dmed = statistics.median(dist)
    dworst = max(dist, key=lambda v: abs(v - 1))
    ok = med <= 0.02 and over <= len(rel) // 10 and abs(dmed - 1) <= 0.1
    check(f"scroll.replay.{fx['name']}", ok, {"flicks": len(rel), "median rms / path": round(med, 4), "over 5%": over,
                                             "worst": round(max(rel), 3),
                                             "distance, ours / native": {"median": round(dmed, 3), "worst": round(dworst, 3),
                                                                         "min": round(min(dist), 3), "max": round(max(dist), 3)},
                                             "path, rms (pt)": out})


def default_launch(tool, fx):
    """The default launch is the one fitted on a native list, the owner's choice (T080,
    2026-12-18): each of the native flicks, traced with no launch set, draws exactly what the
    fitted launch draws, and not what the first one does; and the first launch, still a switch
    away in the canvas, carries a flick about 2.5 times as far after the lift (the median of the
    flicks' ratios between 2 and 3), so the switch still shows the difference the owner felt."""
    import tempfile, statistics
    lead = 0.1
    same, ratios = True, []
    for fl in fx["flicks"]:
        with tempfile.NamedTemporaryFile("w", suffix=".json", delete=False) as f:
            json.dump({"name": fx["name"], "start": fx["start"], "events": fl["events"]}, f)
        def run(launch):
            env = dict(os.environ)
            env.pop("SCROLL_LAUNCH", None)
            if launch:
                env["SCROLL_LAUNCH"] = launch
            r = subprocess.run([tool, f.name, "240"], capture_output=True, text=True, timeout=60, env=env)
            return json.loads(r.stdout)["samples"]
        try:
            d, native, chosen = run(None), run("native"), run("chosen")
        finally:
            os.unlink(f.name)
        same = same and d == native and d != chosen
        after = lambda s: abs(s[-1][1] - next(y for t, y in s if t - lead >= fl["lift"]))
        ratios.append(after(chosen) / max(after(native), 1.0))
    med = statistics.median(ratios)
    check("scroll.launch.default", same and 2.0 <= med <= 3.0,
          {"default is the fitted launch": same, "first launch's glide / the fitted one's": {
              "median": round(med, 2), "min": round(min(ratios), 2), "max": round(max(ratios), 2)}})


def t_scroll_bar():
    """The overlay scroll bar every scrolling element draws, from pictures of the canvas's
    "Scroll bar" entry (tests/lib/scroll_bar.py; kit/docs/scrolling.md)."""
    import scroll_bar
    scroll_bar.run(check, not_judged)


def t_mac_list():
    """Our scrolling, with a native Mac list's physics (the default): headless against the
    formulas it is made from, and drawn in the canvas's "Glide and stretch"
    (tests/conformance/mac_list.py; kit/docs/scrolling.md, "As a native Mac list"), when a lift
    glides (tests/lib/scroll_lift.py), and a lift past an end against a native list's
    (tests/lib/scroll_edge.py), and snap points under reduced motion (tests/lib/scroll_reduced.py)."""
    import mac_list
    import scroll_edge
    import scroll_lift
    import scroll_reduced
    kit = os.path.abspath(os.path.join(os.path.dirname(__file__), "..", ".."))
    tool = os.environ.get("KIT_SCROLL_TRACE") or os.path.join(kit, "target", "release", "examples", "scroll_trace")
    mac_list.run(check, tool, kit)
    scroll_lift.run(check, tool, kit)
    scroll_edge.run(check, tool, kit)
    scroll_reduced.run(check, tool, kit)
    mac_list.drawn(check)


def t_pan_both():
    """Panning a view that scrolls both ways, locked and free, headless against AppKit's
    (tests/lib/pan_both.py; kit/docs/scrolling.md, "Both ways"), and free panning at the edges
    (tests/lib/pan_edges.py), and one behavior for a view that scrolls one way and one that pans
    both ways, and content that fits (tests/lib/pan_same.py)."""
    import pan_both
    import pan_edges
    import pan_same
    kit = os.path.abspath(os.path.join(os.path.dirname(__file__), "..", ".."))
    tool = os.environ.get("KIT_SCROLL_TRACE") or os.path.join(kit, "target", "release", "examples", "scroll_trace")
    pan_both.run(check, tool, kit)
    pan_edges.run(check, tool, kit)
    pan_same.run(check, tool, kit)
