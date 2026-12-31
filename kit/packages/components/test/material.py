"""An app's window on our compositor asks for the material behind its chrome (T530, the framework's
half of the material protocol; docs/protocol.md, "The window's material"; the compositor's half
is desktop/compositor/src/material.rs and src/blur.rs). The compositor, headless with its test
input, at scale 1 and 2; in it the components' app window (test/app/appWindow.tsx, the unified
layout) opened with `--title-bar hidden`, read back through the app's inspect interface (`window`:
the rectangles told and the compositor's answer; `node`: the frame's resolved fill) and the
compositor's control socket (`material`: what it draws):

- the frame, marked `isWindowMaterial` by WindowFrame, is told as the window's whole rectangle,
  and the compositor blurs it (one material seen);
- with the compositor's blur on, the window is translucent: the frame's fill is the material's
  tint (`translucent:bg-material`), not opaque;
- the compositor turns its blur off (`set_material`): the app is told, and the frame's fill is the
  opaque form (`bg-chrome`); on again, translucent again;
- the window resized: the rectangle told follows, and sampled frames of the material's new part
  show no stale pixels (each the same as at rest);
- the rectangle is told with the frame that draws the material there, from the window's opening on
  and through the resize, never after it (the app's count of those told late, `late`, stays 0): a
  frame late, the new part shows what is behind the window not blurred.

Who paints the chrome (T815): where the compositor takes it (version 2 of the protocol), the app
tells it the frame's fill and leaves it unpainted, and the compositor paints it, tinted by the
wallpaper's color:
- the fill told is the frame's own, in the translucent form and in the opaque one, in light and in
  dark, and the screen shows it: in the opaque form, that very color;
- with a wallpaper's color given by the check, the screen shows the tones of the design's note
  (kit/docs/proposals/wallpaper-tint.md), and what the app tells and is told does not change;
- the window resized in the opaque form: the rectangle told with its frame there too, no hole;
- a panel pushed on a curve paints its own while it moves (no fill told), and the compositor paints
  it again once it is at rest: every frame shows the panel or what is beside it, never a hole.

What the chrome shows (over a window of two flat colors, red at the start and blue at the end, in
light and in dark): the color behind each of its ends, which nothing of ours may lie over (the
backend's own background under the frame hid the blur from every app until this was judged: the
tint was over that background, not over the blur, and every other check here passed); the same
after small repaints on it (a button of the bar pressed and let go); from the first frame that has
the window's content, never the opaque form first; and so for a panel of material, beside which the
framework's own background is where the app paints nothing.

What is opaque (the window opens with alpha on our compositor, and says what is opaque itself):
- translucent, the whole window the material: the compositor holds no opaque region for it;
- the opaque form (the blur off): none either, as the compositor paints it (above);
- the divided layout (no material): the whole window less its corners, and a material window
  wholly behind it costs no blur while it stays there (its picture is kept, not made again);
- a panel of material that jumps 200 points in one frame, beside parts declared opaque: no frame
  shows a stale or dark pixel where it lands, and its rectangle is told with that frame.

A window opened again: an app that runs without a window has its window closed and opened again,
KEPT_CLOSES times in one process, and each window is shaped and blurred as the first. The backend
matches its objects to the window by the surface's address and by the surface being alive, since an
address may be used again; matched by address alone, this case passed too (12 closes), so it does
not show that fault.

Then the same app in the session's compositor, which has no such protocol: nothing is asked
(`window`'s `material` is null) and the frame is the opaque form.

The compositor's binary as for the painter's check (painter.py): KIT_COMPOSITOR, or
target/compositor/rouge-compositor; without one an UNJUDGED line, except on arm64 in the workflow,
where a missing one is a FAIL.

Linux:

    python3 packages/components/test/material.py     # after building test/app/appWindow.tsx

A picture of the screen is the compositor's last composed frame, and the app's own report (its
`window` and `node` answers) is a step ahead of it: the app reports a state once it has drawn and
committed that frame, and the compositor composes it at its next frame (paced to the refresh, after
any blur), so a picture taken at once may still show the frame before. A case that judges pixels
after an app's report waits for them in the compositor's frames (`frames`, then `picture`), a few
frames at most, and never for a fixed pause: on-again-shown and the jump case's rest do.

Each check prints PASS or FAIL with what it saw; the exit status is the number of failures."""
import json, os, re, shutil, sys, tempfile, threading, time

HERE = os.path.dirname(os.path.abspath(__file__))
KIT = os.path.abspath(os.path.join(HERE, "..", "..", ".."))
sys.path.insert(0, HERE)
sys.path.insert(0, os.path.join(KIT, "tests", "lib"))
from checks import check, failures  # noqa: E402
from kitapp import App  # noqa: E402
from pixels import png_rows  # noqa: E402
from compositor import COMPOSITOR, ask, wait_for  # noqa: E402
from shape import BUNDLE, APP_SIZE, OUTPUT, open_app, start, stop  # noqa: E402
from kitapp import find  # noqa: E402


# The window's own background in light (kit_core::theme::window_background).
BACKGROUND = (0xF4, 0xF5, 0xF8)
# How many times the kept app's window is closed and opened again.
KEPT_CLOSES = 6


def alpha(fill):
    """The alpha of a `#rrggbb` or `#rrggbbaa` fill, 0 to 1 (None if it is not one)."""
    if not isinstance(fill, str) or not fill.startswith("#") or len(fill) not in (7, 9):
        return None
    return int(fill[7:9], 16) / 255 if len(fill) == 9 else 1.0


def plain(fill):
    """A fill as `#rrggbb`, or `#rrggbbaa` when it is not opaque; None if it is not one color."""
    if alpha(fill) is None:
        return None
    return fill[:7].lower() if alpha(fill) == 1.0 else fill.lower()


def told_fill(m):
    """The background the app tells the compositor to paint."""
    return plain(m.get("fill"))


def rgb(fill):
    return tuple(int(fill[i:i + 2], 16) for i in (1, 3, 5))


def state(a):
    """The material as the app last told it ({"rects", "drawn"}), and the frame's fill."""
    m = a.inspect.call("window").get("material") or {}
    fill = (a.inspect.call("node", id="win").get("style") or {}).get("fill")
    return m, fill


def close(c, ref):
    """Two pixels within the comparison's bound (4 a channel)."""
    return max(abs(c[k] - ref[k]) for k in range(3)) <= 4


def region_area(rects):
    """The area of a committed opaque region (["add"|"sub", x, y, w, h], adds only here)."""
    if not rects:
        return 0
    return sum(w * h if op == "add" else -w * h for op, x, y, w, h in rects)


def window(ctl):
    """The mapped windows, the one behind first (the focused one, the last opened, is in front)."""
    ws = [w for w in ask(ctl, {"cmd": "windows"}).get("windows", []) if w.get("mapped")]
    return sorted(ws, key=lambda w: bool(w.get("focused")))


def run(scale, work):
    name = f"kit-material-{scale}"
    comp, log, log_path, rt, ctl = start(scale, work, name)
    tag = f"material.scale-{scale}"
    a = None
    try:
        a = open_app(40 + scale, rt, name)
        w, h = (int(v) for v in APP_SIZE.split("x"))

        def settled(want_drawn, want_w=w):
            def ready():
                a.inspect.idle(3)
                m, fill = state(a)
                ok = m.get("drawn") is want_drawn and m.get("rects") == [[0, 0, want_w, h, 0]]
                return (m, fill) if ok and (alpha(fill) == 1.0) is (not want_drawn) else None
            return wait_for(ready, 10, 0.2)

        got = settled(True)
        m, fill = got or state(a)

        def planned():
            # The app tells its rectangles after a frame; the compositor draws them with the
            # next commit.
            c = ask(ctl, {"cmd": "material"})
            st = c.get("stats") or {}
            # Blurred and admitted: given a part, not wholly covered (an opaque window would be).
            return c if st.get("materials") == 1 and st.get("kept", 0) >= 1 and st.get("admitted") == 1 and st.get("blurs", 0) >= 1 else None
        comp_side = wait_for(planned, 5, 0.1) or ask(ctl, {"cmd": "material"})
        check(f"{tag}.told", got is not None and m.get("rects") == [[0, 0, w, h, 0]],
              {"material": m, "window": [w, h]})
        check(f"{tag}.translucent", got is not None and alpha(fill) is not None and alpha(fill) < 1,
              {"fill": fill, "drawn": m.get("drawn")})
        stats = comp_side.get("stats") or {}
        check(f"{tag}.drawn", comp_side.get("drawn") is True and stats.get("materials") == 1 and stats.get("kept", 0) >= 1
              and stats.get("admitted") == 1 and stats.get("blurs", 0) >= 1,
              {"compositor": comp_side})
        check(f"{tag}.fill-told", plain(fill) is not None and told_fill(m) == plain(fill) and (comp_side.get("fill") or {}).get("fills") == 1,
              {"told": m.get("fill"), "frame": fill, "compositor": comp_side.get("fill")})
        win = (window(ctl) or [{}])[0]
        check(f"{tag}.opaque-none", not win.get("opaque") and m.get("opaque") == [],
              {"compositor": win.get("opaque"), "told": m.get("opaque")})

        ask(ctl, {"cmd": "set_material", "on": False})
        got = settled(False)
        m, fill = got or state(a)
        check(f"{tag}.off-opaque", got is not None and alpha(fill) == 1.0, {"fill": fill, "material": m})
        # The chrome is the compositor's to paint: no pixel of the app's there is opaque.
        win = wait_for(lambda: (lambda v: v if v and not v.get("opaque") else None)((window(ctl) or [None])[0]), 5, 0.1) or (window(ctl) or [{}])[0]
        check(f"{tag}.off-opaque-region", not win.get("opaque") and m.get("opaque") == [],
              {"compositor": win.get("opaque"), "told": m.get("opaque")})
        # The material's band at the top (above the controls' center, clear of them and of the
        # search), at a point of the window's width and of the width it is resized to.
        win = (window(ctl) or [{}])[0]
        x0, y0 = win.get("x", 0), win.get("y", 0)
        points = [(x0 + 300, y0 + 3), (x0 + w + 40, y0 + 3)]

        def px(rows, p):
            X, Y = round(p[0] * scale), round(p[1] * scale)
            return tuple(rows[Y][X * 4:X * 4 + 3]) if 0 <= Y < len(rows) and 0 <= X * 4 < len(rows[Y]) else None

        def shown():
            """The compositor's frames drawn so far, and the band's pixel in the last of them."""
            f = ask(ctl, {"cmd": "frames"})["frames"]["drawn"]
            return f, px(png_rows(ask(ctl, {"cmd": "picture"})["png"]), points[0])
        # The opaque form's pixel: the frame's fill as the app reports it while the blur is off.
        opaque_px = rgb(fill) if isinstance(fill, str) and len(fill) >= 7 else None

        def screen(want):
            """The band's pixel once it is `want` (within 1), or as it stays."""
            wait_for(lambda: (lambda c: c is not None and max(abs(p - q) for p, q in zip(c, want)) <= 1)(shown()[1]), 5, 0.05)
            return shown()[1]
        # In the opaque form the screen has no other color in it: the compositor paints the very
        # fill told, and with a wallpaper's color the tone the design's note gives for it.
        for look, tones in (("dark", ("#181818", (0x26, 0x12, 0x0C))), ("light", ("#e5e5e5", (0xFC, 0xDD, 0xD4)))):
            a.inspect.call("appearance", dark=look == "dark")
            m, fill = wait_for(lambda: (lambda s: s if plain(s[1]) == tones[0] == told_fill(s[0]) else None)(state(a)), 5, 0.05) or state(a)
            bare = screen(rgb(tones[0]))
            before = a.inspect.call("window")
            ask(ctl, {"cmd": "set_tint", "color": "#ba6047"})
            tinted = screen(tones[1])
            after = a.inspect.call("window")
            ask(ctl, {"cmd": "set_tint", "color": None})
            back = screen(rgb(tones[0]))
            near = all(c is not None and max(abs(p - q) for p, q in zip(c, want)) <= 1 for c, want in ((bare, rgb(tones[0])), (tinted, tones[1]), (back, rgb(tones[0]))))
            check(f"{tag}.painted-{look}", near and told_fill(m) == tones[0] and before == after,
                  {"told": m.get("fill"), "screen": bare, "tinted": tinted, "want": tones[1], "back": back, "app_unchanged": before == after})
        # Wider and back, in the opaque form: told with its frame, so no frame has a hole.
        a.inspect.call("resize", width=w + 80, height=h)
        wide = settled(False, w + 80)
        a.inspect.call("resize", width=w, height=h)
        m = (settled(False) or state(a))[0]
        check(f"{tag}.off-resized", wide is not None and m.get("late") == 0 and told_fill(m) == "#e5e5e5", {"material": m})

        ask(ctl, {"cmd": "set_material", "on": True})
        got = settled(True)
        m, fill = got or state(a)
        check(f"{tag}.on-again", got is not None and alpha(fill) < 1, {"fill": fill, "material": m})

        # The screen shows the tint again with no other input: the frames the compositor draws
        # after the app reports the translucent form, until the band's pixel is not the opaque
        # one; at most 10 frames, or 3 s if it draws none (a frame that never comes is the fault).
        f0, first = shown()
        trace, t0 = [(0, first)], time.time()
        while opaque_px is not None and trace[-1][1] is not None and close(trace[-1][1], opaque_px) and trace[-1][0] < 10 and time.time() - t0 < 3:
            time.sleep(0.01)
            f, p = shown()
            if f != f0 + trace[-1][0] or p != trace[-1][1]:
                trace.append((f - f0, p))
        tinted = opaque_px is not None and trace[-1][1] is not None and not close(trace[-1][1], opaque_px)
        print(f"NOTE {tag}.on-again-shown: the opaque pixel {opaque_px}; first read {first}; frames after the report, pixel: "
              f"{trace} in {time.time() - t0:.3f} s", flush=True)
        check(f"{tag}.on-again-shown", tinted, {"opaque": opaque_px, "trace": trace})
        # At rest: the tint, as the screen shows it (the event above, never a pause).
        at_rest = png_rows(ask(ctl, {"cmd": "picture"})["png"])
        ref = px(at_rest, points[0])
        a.inspect.call("resize", width=w + 80, height=h)
        samples = [png_rows(ask(ctl, {"cmd": "picture"})["png"]) for _ in range(4)]
        got = settled(True, w + 80)
        m, _ = got or state(a)
        check(f"{tag}.resized", got is not None, {"material": m, "asked": [w + 80, h]})
        settled_rows = png_rows(ask(ctl, {"cmd": "picture"})["png"])
        seen = [px(r, p) for r in samples + [settled_rows] for p in points]
        # A point of the new part is outside the window until the resize lands: the sample then
        # shows the desktop, which is not stale. Stale is a material pixel unlike the one at rest.
        stale = [c for c in seen if c is not None and ref is not None and max(abs(c[k] - ref[k]) for k in range(3)) > 4
                 and c != px(at_rest, points[1])]
        check(f"{tag}.resized-no-stale", ref is not None and not stale, {"at_rest": ref, "seen": seen})
        check(f"{tag}.with-its-frame", m.get("late") == 0, {"material": m})
    except Exception as e:  # noqa: BLE001
        check(f"{tag}.ran", False, repr(e))
    finally:
        if a:
            a.stop()
        stop(comp, log, log_path, f"compositor-material-{scale}.log")


def run_divided(scale, work):
    """A window with no material in front of one with material: opaque but its corners, and the
    one behind costs no blur while it is hidden."""
    name = f"kit-material-divided-{scale}"
    comp, log, log_path, rt, ctl = start(scale, work, name)
    tag = f"material.divided.scale-{scale}"
    apps = []
    try:
        w, h = (int(v) for v in APP_SIZE.split("x"))
        behind = open_app(60 + scale, rt, name)
        apps.append(behind)
        wait_for(lambda: (ask(ctl, {"cmd": "material"}).get("stats") or {}).get("blurs", 0) >= 1, 10, 0.1)
        front = open_app(70 + scale, rt, name, {"APP_WINDOW_LAYOUT": "divided"})
        apps.append(front)
        front.inspect.idle(3)
        ws = window(ctl)
        check(f"{tag}.two", len(ws) == 2, {"windows": len(ws)})
        if len(ws) == 2:
            back_w, front_w = ws[0], ws[1]
            if (front_w["x"], front_w["y"]) != (back_w["x"], back_w["y"]):
                # Over it exactly: dragged by its bar, where nothing of the bar's own is.
                ask(ctl, {"cmd": "test_drag", "x": front_w["x"] + 300, "y": front_w["y"] + 20,
                          "to_x": back_w["x"] + 300, "to_y": back_w["y"] + 20})
                wait_for(lambda: (lambda v: (v[1]["x"], v[1]["y"]) == (v[0]["x"], v[0]["y"]))(window(ctl)), 5, 0.1)
            radius = 18

            def region():
                v = window(ctl)
                return v if len(v) == 2 and region_area(v[1].get("opaque")) == w * h - 4 * radius * radius else None
            ws = wait_for(region, 5, 0.1) or window(ctl)
            check(f"{tag}.opaque", region_area(ws[1].get("opaque")) == w * h - 4 * radius * radius,
                  {"opaque": ws[1].get("opaque"), "want_area": w * h - 4 * radius * radius,
                   "told": front.inspect.call("window").get("material")})
            # The material behind costs no blur while it is hidden and nothing behind it changes:
            # its picture is kept, not made again, over frames drawn. (The compositor gives no part
            # only to a material that one opaque rectangle in front covers whole; a window's
            # opaque region leaves its corners out, so the one behind keeps its part and its
            # picture: desktop/compositor/README.md, "Security notes", "The material".)
            st0 = ask(ctl, {"cmd": "material"}).get("stats") or {}
            t = ask(ctl, {"cmd": "bench", "frames": 20}).get("ms") or []
            st = ask(ctl, {"cmd": "material"}).get("stats") or {}
            check(f"{tag}.occludes", st.get("materials") == 1 and st.get("blurs") == st0.get("blurs") and st.get("failed") == 0
                  and (ws[0]["x"], ws[0]["y"]) == (ws[1]["x"], ws[1]["y"]),
                  {"stats": st, "before": st0, "frames": len(t), "back": [ws[0]["x"], ws[0]["y"]], "front": [ws[1]["x"], ws[1]["y"]]})
            print(f"NOTE {tag}: frames with the material window behind it: {sorted(t)[len(t) // 2] if t else None} ms (median of {len(t)})", flush=True)
    except Exception as e:  # noqa: BLE001
        check(f"{tag}.ran", False, repr(e))
    finally:
        for a in apps:
            a.stop()
        stop(comp, log, log_path, f"compositor-material-divided-{scale}.log")


def run_jump(scale, work):
    """A panel of material that jumps 200 points in one frame over a part declared opaque: every
    sampled frame shows, in the newly covered strip, the content as it was or the material as it
    is at rest; nothing stale, nothing dark."""
    name = f"kit-material-jump-{scale}"
    comp, log, log_path, rt, ctl = start(scale, work, name)
    tag = f"material.jump.scale-{scale}"
    a = None
    try:
        a = open_app(80 + scale, rt, name, {"APP_WINDOW_LAYOUT": "jump"})
        a.inspect.idle(3)
        win = (window(ctl) or [{}])[0]
        x0, y0 = win.get("x", 0), win.get("y", 0)

        # Pictures of a part only (the control's `rect`), so that frames are sampled quickly: the
        # window from (100, 140) to (460, 340) in its points.
        box = (100, 140, 360, 200)

        def shot():
            r = [round((x0 + box[0]) * scale), round((y0 + box[1]) * scale), round(box[2] * scale), round(box[3] * scale)]
            return png_rows(ask(ctl, {"cmd": "picture", "rect": r})["png"])

        def px(rows, x, y):
            X, Y = round((x - box[0]) * scale), round((y - box[1]) * scale)
            return tuple(rows[Y][X * 4:X * 4 + 3])

        def told_opaque():
            m = a.inspect.call("window").get("material") or {}
            return m if m.get("drawn") and m.get("opaque") else None
        m = wait_for(told_opaque, 10, 0.1) or (a.inspect.call("window").get("material") or {})
        # At rest as the screen shows it: the app's report comes before the compositor draws the
        # frame it committed, so the panel is waited for in the compositor's frames (at most 10,
        # or 3 s), never a pause: until it is not the content's colour.
        f0 = ask(ctl, {"cmd": "frames"})["frames"]["drawn"]

        def at_rest():
            rows = shot()
            if not close(px(rows, 140, 230), px(rows, 340, 230)):
                return rows
            return None if ask(ctl, {"cmd": "frames"})["frames"]["drawn"] - f0 < 10 else rows
        rest = wait_for(at_rest, 3, 0.01) or shot()
        panel, content = px(rest, 140, 230), px(rest, 340, 230)
        check(f"{tag}.declared", bool(m.get("opaque")) and panel != content, {"material": m, "panel": panel, "content": content})
        f0 = ask(ctl, {"cmd": "frames"})["frames"]["drawn"]
        a.inspect.act("win-new")
        bad, frames_seen, n, t_end = [], set(), 0, time.time() + 1.5
        while time.time() < t_end:
            f = ask(ctl, {"cmd": "frames"})["frames"]["drawn"]
            rows = shot()
            n += 1
            frames_seen.add(f)
            for x in (250, 300, 340, 400, 430):
                for y in (200, 230, 260, 290):
                    c = px(rows, x, y)
                    if all(max(abs(c[k] - ref[k]) for k in range(3)) > 4 for ref in (content, panel)):
                        bad.append({"frame": f, "at": [x, y], "pixel": c})
        moved = px(shot(), 340, 230)
        check(f"{tag}.no-stale", not bad and max(abs(moved[k] - panel[k]) for k in range(3)) <= 4,
              {"bad": bad[:12], "n_bad": len(bad), "pictures": n, "frames": sorted(frames_seen)[:30], "since": f0, "panel": panel, "content": content, "after": moved})
        after = a.inspect.call("window").get("material") or {}
        check(f"{tag}.with-its-frame", after.get("late") == 0 and after.get("rects") != m.get("rects"), {"before": m, "after": after})
    except Exception as e:  # noqa: BLE001
        check(f"{tag}.ran", False, repr(e))
    finally:
        if a:
            a.stop()
        stop(comp, log, log_path, f"compositor-material-jump-{scale}.log")


def glide_judge(panel, content, bare, fill):
    """A judge of one picture of `run_glide` ({x: pixel}, 8 points apart): None, or what is wrong.
    In order: what is beside the panel, the panel over its whole width, what is beside it. `bare`:
    the display with no window; `fill`: the panel's background as told (#rrggbbaa).

    The panel's color is its fill over the blur, or over the bare display where the blur, told a
    frame late while it moves, is not yet. Between two pixels, its smooth edge meets the smooth
    edge of what is beside it, and the two let a part of what is behind through (at most 1 / 4a,
    for a fill of opacity a): one sample a side may be that, computed, and nothing else."""
    a, tone = int(fill[7:9], 16) / 255, [int(fill[k:k + 2], 16) for k in (1, 3, 5)]
    over = lambda top, share, under: [t * share + u * (1 - share) for t, u in zip(top, under)]
    blur = [(p - t * a) / (1 - a) for p, t in zip(panel, tone)]
    panels = (panel, over(tone, a, bare))
    edges = [e for f in (k / 100 for k in range(101)) for b in (blur, bare)
             for e in (over(tone, a * f, over(content, 1 - f, b)), over(content, 1 - f, over(tone, a * f, b)))]

    def kind(c):
        if close(c, content):
            return "c"
        return "p" if any(close(c, p) for p in panels) else "e" if any(close(c, e) for e in edges) else "x"

    def judge(s):
        kinds = "".join(kind(c) for c in s.values())
        found = re.fullmatch(r"c+e?(p+)e?c+", kinds)
        if found and 23 <= len(found[1]) <= 25:
            return None
        return {"kinds": kinds, "pixels": {x: c for x, c in s.items() if not close(c, content) and not close(c, panel)}}
    return judge


def run_glide(scale, work):
    """A panel of material pushed 200 points on a curve: it paints its own background on the way
    and the compositor paints it at rest. Every picture shows the whole panel, painted once
    (`glide_judge`), and some of them show it on its way."""
    name = f"kit-material-glide-{scale}"
    comp, log, log_path, rt, ctl = start(scale, work, name)
    tag = f"material.glide.scale-{scale}"
    a = None
    try:
        a = open_app(150 + scale, rt, name, {"APP_WINDOW_LAYOUT": "glide"})
        a.inspect.idle(3)
        win = (window(ctl) or [{}])[0]
        x0, y0 = win.get("x", 0), win.get("y", 0)
        box = (0, 200, 480, 40)

        def shot():
            r = [round((x0 + box[0]) * scale), round((y0 + box[1]) * scale), round(box[2] * scale), round(box[3] * scale)]
            rows = png_rows(ask(ctl, {"cmd": "picture", "rect": r})["png"])
            y = round(20 * scale)
            return {x: tuple(rows[y][round(x * scale) * 4:round(x * scale) * 4 + 3]) for x in range(4, 476, 8)}

        def told():
            return a.inspect.call("window").get("material") or {}
        m = wait_for(lambda: (lambda m: m if m.get("fill") and m.get("opaque") else None)(told()), 10, 0.05) or told()
        # At rest as the screen shows it: the panel at (40, 195), 200 wide.
        rest = wait_for(lambda: (lambda s: s if not close(s[140], s[340]) else None)(shot()), 3, 0.02) or shot()
        panel, content = rest[140], rest[340]
        check(f"{tag}.rest", bool(m.get("fill")) and m.get("rects") == [[40, 195, 200, 120, 0]] and panel != content,
              {"material": m, "panel": panel, "content": content})
        # At the top, clear of the screen's corner: that is black (T431).
        bare = tuple(png_rows(ask(ctl, {"cmd": "picture", "rect": [100, 2, 1, 1]})["png"])[0][:3])
        judge = glide_judge(panel, content, bare, m.get("fill") or "#f2f2f2d6")
        # Pressed beside the sampling: the press may be answered only once the window has moved.
        fills, stopped, t0, pressed = [], threading.Event(), time.time(), []

        def press():
            a.inspect.act("win-new")
            pressed.append(round(time.time() - t0, 3))

        def watch():
            while not stopped.is_set():
                f = told().get("fill")
                if not fills or fills[-1][1] != f:
                    fills.append([round(time.time() - t0, 3), f])
        watcher, presser = threading.Thread(target=watch), threading.Thread(target=press)
        bad, moving, n = [], set(), 0
        watcher.start()
        presser.start()
        try:
            while time.time() < t0 + (pressed[0] if pressed else 5) + 1.5:
                at, s = round(time.time() - t0, 3), shot()
                n += 1
                if wrong := judge(s):
                    bad.append({"s": at, **wrong})
                first = next((x for x, c in s.items() if close(c, panel)), None)
                if first is not None and 48 < first < 236:
                    moving.add(first)
        finally:
            stopped.set()
            watcher.join()
            presser.join()
        m = wait_for(lambda: (lambda m: m if m.get("fill") and m.get("rects") == [[240, 195, 200, 120, 0]] else None)(told()), 5, 0.05) or told()
        after = shot()
        check(f"{tag}.no-hole", not bad and bool(moving), {"bad": bad[:4], "n_bad": len(bad), "pictures": n, "seen_on_its_way": sorted(moving), "panel": panel, "content": content, "bare": bare,
                                                             "press_answered_s": pressed, "fill_told_s": fills[:12]})
        check(f"{tag}.its-own-on-the-way", any(f is None for _, f in fills) and bool(m.get("fill")) and close(after[340], panel) and close(after[140], content),
              {"told_on_the_way": fills[:12], "after": m, "screen": [after[140], after[340]]})
    except Exception as e:  # noqa: BLE001
        check(f"{tag}.ran", False, repr(e))
    finally:
        if a:
            a.stop()
        stop(comp, log, log_path, f"compositor-material-glide-{scale}.log")


def run_behind(scale, work):
    """The chrome shows what is behind the window: red under its start, blue under its end. With
    the design's tint and saturation (D226) the two channels differ by about 40 to 50 in light and
    50 in dark; a tint over anything of ours differs by none."""
    name = f"kit-material-behind-{scale}"
    comp, log, log_path, rt, ctl = start(scale, work, name)
    tag = f"material.behind.scale-{scale}"
    apps = []

    def pixels(points):
        """The pixels at `points` (the output's points), all of one picture: of their box only
        (the control's `rect`), so that a wait looks often."""
        at = [(round(x * scale), round(y * scale)) for x, y in points]
        left, top = min(x for x, _ in at), min(y for _, y in at)
        size = [max(x for x, _ in at) - left + 1, max(y for _, y in at) - top + 1]
        rows = png_rows(ask(ctl, {"cmd": "picture", "rect": [left, top, *size]})["png"])
        return [tuple(rows[y - top][(x - left) * 4:(x - left) * 4 + 3]) for x, y in at]

    def shows(ends):
        """The pixel at each end is of the color behind it."""
        start_px, end_px = ends
        return start_px[0] - start_px[2] >= 20 and end_px[2] - end_px[0] >= 20
    try:
        w = int(APP_SIZE.split("x")[0])
        behind = open_app(90 + scale, rt, name, {"APP_WINDOW_LAYOUT": "colors"}, size=f"{OUTPUT[0]}x{OUTPUT[1]}")
        apps.append(behind)
        a = open_app(100 + scale, rt, name)
        apps.append(a)
        ask(ctl, {"cmd": "test_motion", "x": 5, "y": 5})
        ws = window(ctl)
        back, front = (ws + [{}, {}])[:2]
        x0, y0 = front.get("x", 0), front.get("y", 0)
        middle = back.get("x", 0) + back.get("width", 0) / 2
        # Each end is far enough from the line between the colors for the blur to hold one only.
        check(f"{tag}.placed", len(ws) == 2 and x0 + 130 <= middle <= x0 + w - 130, {"windows": ws})

        def ends():
            return pixels([(x0 + 30, y0 + 3), (x0 + w - 30, y0 + 3)])
        for look in ("light", "dark"):
            a.inspect.call("appearance", dark=look == "dark")
            a.inspect.idle(3)
            dark = look == "dark"

            def shown():
                e = ends()
                return e if shows(e) and (max(e[0]) < 128) == dark else None
            got = wait_for(shown, 5, 0.05)
            e = got or ends()
            check(f"{tag}.{look}", got is not None, {"over_red": e[0], "over_blue": e[1], "material": state(a)[0]})

        # Small repaints: the bar's button pressed and let go, which draws that part of the chrome
        # again. Its pixels are then what they were: nothing left from the frames before.
        x, y, bw, bh = find(a.tree(), "win-new")["bounds"]
        box = [(x0 + x + i, y0 + y + j) for i in range(-4, int(bw) + 4, 2) for j in range(-4, int(bh) + 4, 2)]

        def worst():
            """The largest difference of a channel from what the part was."""
            return max(abs(c[k] - r[k]) for c, r in zip(pixels(box), before) for k in range(3))
        before, pressed = pixels(box), 0
        press = {"cmd": "test_button", "x": x0 + x + bw / 2, "y": y0 + y + bh / 2}
        for _ in range(4):
            ask(ctl, {**press, "state": "press"})
            pressed += wait_for(lambda: worst() > 4, 2, 0.05) is not None
            ask(ctl, {**press, "state": "release"})
            ask(ctl, {"cmd": "test_motion", "x": 5, "y": 5})
            a.inspect.idle(3)
        back_to = wait_for(lambda: worst() <= 4, 3, 0.05) is not None
        check(f"{tag}.repainted", pressed == 4 and back_to, {"pressed": pressed, "worst": worst()})

        # The window opened again, where it was: each frame the compositor draws, by its number,
        # and the chrome's two ends in it, until they hold still. From the first frame with the
        # window's content (one before it may be empty, our background alone: T590) they are what
        # they are at rest: never the opaque form, never the tint over a backdrop not blurred yet.
        a.inspect.call("appearance", dark=False)
        a.inspect.idle(3)
        rest = wait_for(lambda: (lambda e: e if shows(e) and min(e[0]) > 128 else None)(ends()), 5, 0.05) or ends()
        a.stop()
        apps.remove(a)
        red, blue = (0xC0, 0x20, 0x40), (0x20, 0x40, 0xC0)
        wait_for(lambda: all(close(c, r) for c, r in zip(ends(), (red, blue))), 5, 0.05)
        seen, stopped = [], threading.Event()

        def watch():
            while not stopped.is_set():
                f = ask(ctl, {"cmd": "frames"})["frames"]["drawn"]
                e = ends()
                if (not seen or seen[-1][1] != e) and ask(ctl, {"cmd": "frames"})["frames"]["drawn"] == f:
                    seen.append((f, e))
        watcher = threading.Thread(target=watch)
        watcher.start()
        try:
            a = open_app(120 + scale, rt, name)
            apps.append(a)
            settled = wait_for(lambda: all(close(c, r) for c, r in zip(ends(), rest)), 5, 0.02)
            time.sleep(0.3)  # what may still change after it is in place
        finally:
            stopped.set()
            watcher.join()
        there = [(f, e) for f, e in seen if not all(close(c, r) for c, r in zip(e, (red, blue)))]
        while there and all(close(c, BACKGROUND) for c in there[0][1]):
            there.pop(0)
        wrong = [(f, e) for f, e in there if not all(close(c, r) for c, r in zip(e, rest))]
        check(f"{tag}.first-frame", settled is not None and bool(there) and not wrong,
              {"at_rest": rest, "wrong": wrong[:6], "frames": seen[:12]})

        # A panel of material (200 by 120 at (40, 195)): it shows the red behind it, and the
        # parts beside it do not, painted by the app (`jump`) or by nobody (`bare`: the window's
        # ordinary background, which is also where the window is declared opaque).
        for mode in ("jump", "bare"):
            a.stop()
            apps.remove(a)
            a = open_app((110 if mode == "jump" else 130) + scale, rt, name, {"APP_WINDOW_LAYOUT": mode})
            apps.append(a)
            ws = window(ctl)
            x0, y0 = ws[-1]["x"], ws[-1]["y"]

            def panel():
                return pixels([(x0 + 100, y0 + 255), (x0 + 20, y0 + 255), (x0 + 340, y0 + 255), (x0 + 320, y0 + 380)])

            def panel_shown():
                c = panel()
                beside = all(close(p, BACKGROUND) for p in c[1:]) if mode == "bare" else close(c[1], c[2]) and abs(c[1][0] - c[1][2]) <= 4
                return c if c[0][0] - c[0][2] >= 20 and beside else None
            got = wait_for(panel_shown, 5, 0.05)
            c = got or panel()
            told = wait_for(lambda: (a.inspect.call("window").get("material") or {}).get("opaque"), 5, 0.05)
            check(f"{tag}.panel-{mode}", len(ws) == 2 and got is not None and bool(told),
                  {"panel": c[0], "beside": c[1:], "opaque": told})
    except Exception as e:  # noqa: BLE001
        check(f"{tag}.ran", False, repr(e))
    finally:
        for a in apps:
            a.stop()
        stop(comp, log, log_path, f"compositor-material-behind-{scale}.log")


def run_kept(scale, work):
    """An app that runs without a window: its window closed and opened again in one process."""
    name = f"kit-material-kept-{scale}"
    comp, log, log_path, rt, ctl = start(scale, work, name)
    tag = f"material.kept.scale-{scale}"
    a, seen = None, []
    try:
        folder = os.path.join(work, name + "-app")
        os.mkdir(folder)
        with open(os.path.join(folder, "package.json"), "w") as f:
            json.dump({"name": "material-kept", "private": True, "kit": {"id": "com.rougeos.test.MaterialKept", "runsWithoutWindow": True}}, f)
        a = open_app(140 + scale, rt, name, {"APP_WINDOW_LAYOUT": "kept"}, cwd=folder)

        def as_wanted():
            """The one window, not seen before, shaped and its material blurred."""
            if a.p.poll() is not None:
                return "ended"
            ws = window(ctl)
            if len(ws) != 1 or ws[0]["id"] in seen or not ws[0].get("shape"):
                return None
            stats = ask(ctl, {"cmd": "material"}).get("stats") or {}
            return ws[0]["id"] if stats.get("materials") == 1 and stats.get("admitted") == 1 else None
        for _ in range(KEPT_CLOSES + 1):
            got = wait_for(as_wanted, 5, 0.02)
            if not isinstance(got, int):
                break
            seen.append(got)
            if len(seen) <= KEPT_CLOSES:
                ask(ctl, {"cmd": "close", "id": got})
        check(f"{tag}.reopened", len(seen) == KEPT_CLOSES + 1 and a.p.poll() is None,
              {"windows": seen, "wanted": KEPT_CLOSES + 1, "exit": a.p.poll(), "now": window(ctl),
               "app": open(a.err_path, errors="replace").read()[-600:]})
    except Exception as e:  # noqa: BLE001
        check(f"{tag}.ran", False, repr(e))
    finally:
        if a:
            a.stop()
        stop(comp, log, log_path, f"compositor-material-kept-{scale}.log")


def run_elsewhere():
    """The session's compositor, which has no material protocol: nothing asked, opaque."""
    a = None
    try:
        a = App(bundle=BUNDLE, size=APP_SIZE, n=50, painter="cpu", cwd=KIT, args=("--title-bar", "hidden"))
        a.wait_first_frame(30)
        a.wait_sockets()
        a.inspect.idle(3)
        m = a.inspect.call("window").get("material")
        fill = (a.inspect.call("node", id="win").get("style") or {}).get("fill")
        check("material.elsewhere.unchanged", m is None and alpha(fill) == 1.0, {"material": m, "fill": fill})
    except Exception as e:  # noqa: BLE001
        check("material.elsewhere.ran", False, repr(e))
    finally:
        if a:
            a.stop()


def main():
    if not os.access(COMPOSITOR, os.X_OK):
        where = os.path.relpath(COMPOSITOR, KIT)
        if os.path.exists(os.path.join(KIT, "target", "compositor", "required")):
            check("material.compositor", False, f"no compositor at {where}, and this run must have one (arm64 in the workflow)")
            return len(failures)
        print(f"UNJUDGED material: SKIPPED, no compositor at {where} (KIT_COMPOSITOR; the kit workflow builds it with every run of kit's jobs, T437)")
        return 0
    if not os.path.exists(BUNDLE):
        check("material.app", False, f"no bundle at {os.path.relpath(BUNDLE, KIT)} (behaviour.sh builds it)")
        return len(failures)
    work = tempfile.mkdtemp(prefix="kit-material-", dir="/tmp")
    try:
        for scale in (1, 2):
            run(scale, work)
            run_divided(scale, work)
            run_jump(scale, work)
            run_glide(scale, work)
            run_behind(scale, work)
        run_kept(1, work)
        run_elsewhere()
    finally:
        shutil.rmtree(work, ignore_errors=True)
    return len(failures)


if __name__ == "__main__":
    sys.exit(main())
