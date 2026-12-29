"""The desktop's painter against our compositor (T258 stage 2, docs/painter.md): the compositor
(desktop/compositor, headless, with its test input) starts test/app/painter.tsx as a shell
process; pieces are shown with its control socket's `test_piece` and read back from its picture,
at scale 1 and 2:

- the painter names its set, and the compositor switches to it;
- a band is the painter's (a title "edge"): blue with a red top edge 1 point deep (one row of
  pixels at scale 1, two at scale 2), navy in the dark;
- each button is its own color, a pressed one grey; a title has ink on white;
- a cursor is drawn (its hotspot within it);
- a shadow answered with a corner the protocol forbids is refused on our side (`badNumbers`), a
  piece whose `paint` throws is answered failed, and the painter goes on: no protocol error, one
  start of the painter all along;
- a set named while serving: the compositor switches to it; five at once: the fifth in ten seconds
  refused on our side, with no protocol error.

Then the desktop's own painter (../desktop/apps/shell-painter), started as the shell starts it, at scale 1
and 2: it names its set; the light line on the window's edge is one ring, on every side and round
every corner, clear inside and outside it (T828); the three controls are the accent, each a step
darker, and grey when inactive; a title has ink; none of its pieces is refused; its shadows, asked exactly as the compositor asks them for a
window (`test_shadow`: the compositor's own size for the radius and the scale, not a copy of it
here), are all accepted, active and inactive, light and dark, at our frame's radius and a kit
app's, with the line of the window's edge on the curve of its corner (T622), and with no "could not paint" (T329: the active one reached 104 points in light then, and a
limit of 48 had refused it on the image; 59 points in both appearances since T155); they have
the design's strength beside and under the window, and go out until nothing of it is left (T832); a shadow asked larger is painted dark under the box; our
cursors (T312): over nothing the pointer is the set's arrow, its tip (the hot spot) at the
pointer, black inside with its white edge (the compositor's built-in arrow is the other way
round), and a cursor shown by name is painted. Its resident
size is reported with the C library's defaults and with MALLOC_MMAP_THRESHOLD_ set (stage 4's
memory decision).

The compositor's binary: KIT_COMPOSITOR, or target/compositor/rouge-compositor (the kit workflow's
`compositor (arm64)` job builds it with every run of kit's jobs, and the behaviour job puts it
there). Without one, the part prints an UNJUDGED line (listed in the run's summary, never a
pass), except where the workflow leaves `required` beside it (every arm64 job, T437): there a
missing one is a FAIL.

Linux:

    python3 packages/components/test/painter.py     # after building test/app/painter.tsx and ../desktop/apps/shell-painter

Each check prints PASS or FAIL with what it saw; the exit status is the number of failures."""
import json, math, os, shutil, signal, socket, struct, subprocess, sys, tempfile, time, zlib

HERE = os.path.dirname(os.path.abspath(__file__))
KIT = os.path.abspath(os.path.join(HERE, "..", "..", ".."))
sys.path.insert(0, HERE)
sys.path.insert(0, os.path.join(KIT, "tests", "lib"))
from pixels import png_rows, pixel, near  # noqa: E402,F401
from compositor import SIZE, COMPOSITOR, ask, wait_for, start, stop, rss_of  # noqa: E402,F401
from checks import check, failures  # noqa: E402

BUNDLE = os.path.join(HERE, "app", "dist", "painter.mjs")
APP = os.path.join(KIT, "..", "desktop", "apps", "shell-painter")
APP_BUNDLE = os.path.join(APP, "dist", "app.mjs")
CLI = os.path.join(KIT, "packages", "cli", "node", "cli.mjs")
BLUE, RED, NAVY = (0x20, 0x60, 0xC0), (0xE0, 0x30, 0x30), (0x10, 0x20, 0x40)
CLOSE, MINIMIZE, GREY, BLACK = (0xE0, 0x30, 0x30), (0xE0, 0xA0, 0x20), (0x80, 0x80, 0x80), (0, 0, 0)

# kind, state, width, height (points), text, x, y, dark
BAND = (6, 0, 120, 24, "edge", 20, 20, False)
BAND_DARK = (6, 0, 120, 24, "edge", 20, 60, True)
BUTTONS = [(3, 0, 20, 20, "", 160, 20, False), (3, 4, 20, 20, "", 190, 20, False), (3, 2 * 4 + 2, 20, 20, "", 220, 20, False)]
TITLE = (6, 0, 160, 24, "Documents", 260, 20, False)
CURSOR = (7, 0, 24, 24, "default", 20, 120, False)
SHADOW = (4, 10 * 2, 100, 100, "", 60, 120, False)
RIM = (9, 8, 21, 21, "", 180, 120, False)


def show(ctl, piece):
    kind, state, w, h, text, x, y, dark = piece
    return ask(ctl, {"cmd": "test_piece", "kind": kind, "state": state, "width": w, "height": h, "text": text, "x": x, "y": y, "dark": dark})


def run(scale, work):
    name = f"kit-painter-{scale}"
    node = shutil.which("node") or "node"
    comp, log, log_path, ctl = start(scale, work, name, f"{node} {BUNDLE}")

    def text():
        return open(log_path, errors="replace").read()

    def lines(*words):
        return [l for l in text().splitlines() if all(w in l for w in words)]

    def picture():
        return png_rows(ask(ctl, {"cmd": "picture"})["png"])

    def at(rows, x, y):
        return pixel(rows, int(x * scale), int(y * scale))

    tag = f"painter.scale-{scale}"
    try:
        wait_for(lambda: os.path.exists(ctl))
        named = wait_for(lambda: lines("switched to set `kit-check`"), 20)
        check(f"{tag}.names-its-set", bool(named), (named or lines("shell process") or text().splitlines()[-8:])[:8])
        if not named:
            return

        for p in [BAND, BAND_DARK, *BUTTONS, TITLE, CURSOR]:
            r = show(ctl, p)
            if not r.get("ok"):
                check(f"{tag}.shown", False, {"piece": p, "answer": r})
        bx, by, bw = BAND[5], BAND[6], BAND[2]

        def band_drawn():
            rows = picture()
            return rows if near(at(rows, bx + bw / 2, by + 12), BLUE) else None
        rows = wait_for(band_drawn, 10) or picture()
        mid = int((bx + bw / 2) * scale)
        top = int(by * scale)
        column = [pixel(rows, mid, top + i) for i in range(scale + 2)]
        check(f"{tag}.band", all(near(c, RED) for c in column[:scale]) and near(column[scale], BLUE),
              {"top rows from its edge": column, "middle": at(rows, bx + bw / 2, by + 12)})
        check(f"{tag}.band-dark", near(at(rows, BAND_DARK[5] + 60, BAND_DARK[6] + 12), NAVY), {"middle": at(rows, BAND_DARK[5] + 60, BAND_DARK[6] + 12)})
        got = [at(rows, p[5] + 10, p[6] + 10) for p in BUTTONS]
        check(f"{tag}.buttons", near(got[0], CLOSE) and near(got[1], MINIMIZE) and near(got[2], GREY), {"close, minimize, zoom pressed": got})
        tx, ty, tw, th = TITLE[5], TITLE[6], TITLE[2], TITLE[3]
        region = [at(rows, tx + i * 0.5, ty + j) for i in range(int(tw * 2)) for j in range(4, th - 4)]
        inked = sum(1 for c in region if max(c) < 96)
        white = sum(1 for c in region if min(c) > 240)
        check(f"{tag}.title", inked > 20 and white > len(region) // 2, {"inked": inked, "white": white, "of": len(region)})
        check(f"{tag}.cursor", near(at(rows, CURSOR[5] + 12, CURSOR[6] + 12), BLACK), {"middle": at(rows, CURSOR[5] + 12, CURSOR[6] + 12)})

        # The painter's resident size once it has painted (stage 4's memory decision).
        pid = next((int(l.split("(pid ")[1].split(")")[0]) for l in lines("shell process", "started (pid")), None)
        print(f"REPORT {tag}.painter-rss-kb: {json.dumps(rss_of(pid))}")

        # Refused on our side, answered failed: the painter stays.
        show(ctl, SHADOW)
        show(ctl, RIM)
        refused = wait_for(lambda: lines("could not paint", "badNumbers"), 10)
        thrown = wait_for(lambda: lines("could not paint", "no rim on purpose"), 10)
        check(f"{tag}.refusals", bool(refused) and bool(thrown) and bool(lines("painter-check: not painted: badNumbers")),
              {"badNumbers": (refused or [""])[0][-200:], "thrown": (thrown or [""])[0][-200:]})

        # A set named while serving; then five at once. A coming set waits for every piece shown,
        # and one its painter cannot paint abandons it: the two refused pieces go first.
        ask(ctl, {"cmd": "test_piece_clear"})
        for p in [BAND, *BUTTONS, TITLE]:
            show(ctl, p)
        show(ctl, (6, 0, 160, 24, "switch", 260, 60, False))
        switched = wait_for(lambda: lines("switched to set `kit-check-2`"), 15)
        check(f"{tag}.switches-set", bool(switched), (switched or lines("painter:"))[-4:])
        show(ctl, (6, 0, 160, 24, "flood", 260, 100, False))
        flood = wait_for(lambda: lines("painter-check: refused: at most 4 sets"), 10)
        time.sleep(0.5)
        errors = lines("protocol error") + lines("too_many_hellos")
        starts = lines("shell process", "started (pid")
        check(f"{tag}.flood", bool(flood) and not errors, {"refused": (flood or [""])[0][-160:], "protocol errors": errors[:3]})
        check(f"{tag}.one-painter", len(starts) == 1 and comp.poll() is None, {"starts": len(starts), "ended": lines("shell process", "ended")[:3]})
    finally:
        stop(comp, log, log_path, f"compositor-{scale}.log")


# The desktop's painter: pieces at the compositor's geometry on main (decorations.rs).
APP_BUTTONS = [(3, b * 4 + look, 20, 20, "", 160 + 24 * i, y, False)
               for y, look in ((20, 0), (60, 3)) for i, b in enumerate(range(3))]
APP_TITLE = (6, 0, 160, 28, "Documents", 240, 20, False)
APP_CURSOR = (7, 0, 24, 24, "default", 20, 180, False)
# The window's light line at our frame's radius, as the compositor asks it (`rim_key`, frames.rs):
# twice the corner's whole curve and a pixel; here a point, which gives it one or two of them.
APP_RIM = (9, 18, 47, 47, "", 40, 100, False)
# The spinner's sheet (D202) as the compositor asks for it: 11 cells of 32 points a row, 116
# phases; the cell's drawing is the wait cursor's 28 unit box scaled to fill it, the track's
# radius 5.875 units. The piece's bound is 1012 pixels a side (11 cells of 92).
SPINNER_CELL, SPINNER_COLUMNS, SPINNER_PHASES, SPINNER_BOUND = 32, 11, 116, 1012
SPINNER_TRACK = 5.875 * 32 / 28


# The radii a window's shadow is asked for: our frame's (decorations.rs) and a kit app's window.
SHADOW_RADII = (10, 18)


def run_app(scale, work, tag, extra_env=None, judge=True):
    """The desktop's painter, started as the shell starts it; its pieces read back. With `judge`
    false, only its resident size is reported (a second run under another setting)."""
    name = f"kit-app-{scale}{'-b' if not judge else ''}"  # short: the control socket's path has a limit
    node = shutil.which("node") or "node"
    comp, log, log_path, ctl = start(scale, work, name, f"{node} {CLI} start --app {APP} --bundle {APP_BUNDLE}", extra_env)

    def text():
        return open(log_path, errors="replace").read()

    def lines(*words):
        return [l for l in text().splitlines() if all(w in l for w in words)]

    def at(rows, x, y):
        return pixel(rows, int(x * scale), int(y * scale))

    t = f"painter.app.scale-{scale}"
    try:
        wait_for(lambda: os.path.exists(ctl))
        named = wait_for(lambda: lines("switched to set `rouge-1`"), 30)
        if judge:
            check(f"{t}.names-its-set", bool(named), (named or lines("shell process") or text().splitlines()[-8:])[:8])
        if not named:
            return

        # Our arrow under the pointer (T312): the set's `default`, its hot spot (6, 4 in its
        # 24-point box) at the pointer: black inside the arrow, its white edge left of it, the
        # ground above-left of the tip. Then the pointer goes to a corner where nothing is judged.
        if judge:
            px, py = 100, 150
            ask(ctl, {"cmd": "test_motion", "x": px, "y": py})

            def arrow():
                rows = png_rows(ask(ctl, {"cmd": "picture"})["png"])
                got = {"inside": at(rows, px + 2.5, py + 5.5), "tip": at(rows, px + 0.5, py + 3.5), "edge": at(rows, px - 0.5, py + 5.5),
                       "above-left": at(rows, px - 3, py - 3), "ground": at(rows, px + 60, py + 40)}
                ok = max(got["inside"]) < 40 and max(got["tip"]) < 80 and min(got["edge"]) > 215 and near(got["above-left"], got["ground"], 6)
                return (ok, got)
            seen = wait_for(lambda: (lambda r: r if r[0] else None)(arrow()), 10) or arrow()
            check(f"{t}.cursor-under-pointer", seen[0], seen[1])
            ask(ctl, {"cmd": "test_motion", "x": SIZE[0] - 1, "y": SIZE[1] - 1})
        for p in [*APP_BUTTONS, APP_TITLE, APP_RIM]:
            r = show(ctl, p)
            if judge and not r.get("ok"):
                check(f"{t}.shown", False, {"piece": p, "answer": r})

        def drawn():
            rows = png_rows(ask(ctl, {"cmd": "picture"})["png"])
            return rows if min(at(rows, APP_BUTTONS[0][5] + 10, APP_BUTTONS[0][6] + 10)) < 200 else None
        rows = wait_for(drawn, 15) or png_rows(ask(ctl, {"cmd": "picture"})["png"])
        time.sleep(0.5)
        rows = png_rows(ask(ctl, {"cmd": "picture"})["png"])
        pid = next((int(l.split("(pid ")[1].split(")")[0]) for l in lines("shell process", "started (pid")), None)
        print(f"REPORT {t}.painter-rss-kb{'-' + tag if tag else ''}: {json.dumps(rss_of(pid))}")
        if not judge:
            return

        lum = lambda c: 0.2126 * c[0] + 0.7152 * c[1] + 0.0722 * c[2]
        sat = lambda c: max(c) - min(c)
        active = [at(rows, p[5] + 10, p[6] + 10) for p in APP_BUTTONS[:3]]
        inactive = [at(rows, p[5] + 10, p[6] + 10) for p in APP_BUTTONS[3:]]
        check(f"{t}.controls", sat(active[0]) > 40 and lum(active[0]) > lum(active[1]) > lum(active[2])
              and all(sat(c) < 16 for c in inactive),
              {"close, minimize, zoom": active, "inactive": inactive})
        tx, ty, tw, th = APP_TITLE[5], APP_TITLE[6], APP_TITLE[2], APP_TITLE[3]
        # Shown over the output's own ground: ink is what is darker than it.
        ground = at(rows, tx + 1, ty + 1)
        region = [at(rows, tx + i * 0.5, ty + j) for i in range(int(tw * 2)) for j in range(6, th - 6)]
        inked = sum(1 for c in region if sum(c) < sum(ground) - 45)
        check(f"{t}.title", 20 < inked < len(region) // 3, {"inked": inked, "of": len(region), "ground": ground})
        unpainted = lines("could not paint")
        check(f"{t}.all-painted", not unpainted, unpainted[:3])

        # The light line on the window's edge (T828): one ring, half a point wide. At the middle of
        # each side it is the first pixel in, whole at scale 2 (white at 90%), and not the second;
        # on the corners' diagonal it is where the curve is, 4.9 points in, and nothing is outside.
        rx, ry = APP_RIM[5] * scale, APP_RIM[6] * scale
        last, half = 47 * scale - 1, 47 * scale // 2
        ring = lambda i, j: pixel(rows, rx + i, ry + j)
        sides = lambda deep: [ring(half, deep), ring(half, last - deep), ring(deep, half), ring(last - deep, half)]
        diagonals = lambda deep: [ring(deep, deep), ring(last - deep, deep), ring(deep, last - deep), ring(last - deep, last - deep)]
        lit = lambda c: sum(c) - sum(ground)
        curve = [max((diagonals(d)[k] for d in range(4 * scale, 6 * scale + 1)), key=sum) for k in range(4)]
        check(f"{t}.rim", all(lit(c) > (550 if scale == 2 else 60) for c in sides(0)) and all(near(c, ground, 2) for c in sides(1) + sides(8))
              and all(lit(c) > 60 for c in curve) and all(near(c, ground, 2) for d in (*range(4 * scale - 1), 8 * scale) for c in diagonals(d)),
              {"the sides' first pixels": sides(0), "their second": sides(1), "the corners": curve, "outside the corners": diagonals(2 * scale), "ground": ground})

        # A title in the room the compositor gives it in a window `width` wide (decorations.rs:
        # from 72 to 12 before the end; T2024), in the dark so that its ink is light on the ground:
        # where its ink begins and ends, in points from the room's start.
        def inked_title(width, text, y):
            room = width - 72 - 12
            x0 = 20
            show(ctl, (6, 0, room, 28, text, x0, y, True))

            def ink():
                rows = png_rows(ask(ctl, {"cmd": "picture"})["png"])
                ground = sum(at(rows, x0 - 4, y + 14))
                cols = [c for c in range((x0 - 3) * scale, (x0 + room + 3) * scale)
                        if any(sum(pixel(rows, c, r)) > ground + 90 for r in range((y + 4) * scale, (y + 24) * scale))]
                return (cols[0] / scale - x0, (cols[-1] + 1) / scale - x0) if cols else None
            wait_for(ink, 10)
            time.sleep(0.3)
            return room, ink()

        ask(ctl, {"cmd": "test_piece_clear"})
        _, wide = inked_title(400, "Documents", 20)
        t_ink = wide[1] - wide[0] if wide else 0
        # At 160, 200, 300 and 400 wide: centered in the window where it fits so, else from the
        # room's start; whole each time.
        for i, width in enumerate((160, 200, 300, 400)):
            _, got = inked_title(width, "Documents", 20 + 40 * (i + 1))
            begins = max(0, (width - t_ink) / 2 - 72)
            check(f"{t}.title-{width}", bool(wide and got) and abs(got[0] - begins) <= 2 and abs((got[1] - got[0]) - t_ink) <= 1 / scale,
                  {"ink from, to": got, "expected from": begins, "wide": wide})
        ask(ctl, {"cmd": "test_piece_clear"})
        long_room, long = inked_title(200, "Quarterly planning notes for the design review", 20)
        # Too long for all of it: from the start of the room to its end, where it fades out.
        check(f"{t}.title-long-cut", bool(long) and 0 <= long[0] <= 2 and long_room - 16 <= long[1] <= long_room,
              {"ink from, to": long, "room": long_room})
        ask(ctl, {"cmd": "test_piece_clear"})

        # The window's shadows as the compositor asks them (its own size for the radius and the
        # scale), for the design's tokens: each painted, none refused (T329).
        before = len(lines("could not paint"))
        got = {}
        for dark in (False, True):
            for active in (True, False):
                for radius in SHADOW_RADII:
                    ask(ctl, {"cmd": "test_piece_clear"})
                    req = {"cmd": "test_shadow", "radius": radius, "active": active, "dark": dark, "x": 240, "y": 100}
                    answer = wait_for(lambda: (lambda a: a if a.get("painted") or not a.get("ok") or lines("could not paint")[before:] else None)(ask(ctl, req)), 10)
                    got[f"{'dark' if dark else 'light'} {'active' if active else 'inactive'} r{radius}"] = answer or ask(ctl, req)
        ask(ctl, {"cmd": "test_piece_clear"})
        refused = [l.split("could not paint")[1][:150] for l in lines("could not paint")][before:]
        errors = lines("protocol error")
        check(f"{t}.shadows-accepted", all(a.get("painted") for a in got.values()) and not refused and not errors and comp.poll() is None,
              {"asked": got, "refused": refused[:4], "protocol errors": errors[:3]})
        # A cursor shown by name is painted (T312): black inside the arrow, nothing refused.
        before = len(lines("could not paint"))
        asked = show(ctl, APP_CURSOR)
        cx, cy = APP_CURSOR[5], APP_CURSOR[6]
        inside = lambda: at(png_rows(ask(ctl, {"cmd": "picture"})["png"]), cx + 8.5, cy + 9.5)
        painted = wait_for(lambda: max(inside()) < 40, 10)
        check(f"{t}.cursor-painted", asked.get("ok") and bool(painted) and not lines("could not paint")[before:] and not lines("protocol error")
              and comp.poll() is None,
              {"asked": asked, "inside the arrow": inside(), "not painted": [l.split("could not paint")[1][:150] for l in lines("could not paint")][before:][:2]})

        # The line just outside the window's edge follows its corner (T622). On the corner's
        # diagonal the window's edge is 4.9 points in at radius 18 and the line begins 0.7 before
        # it; a piece with no room for the corner's whole curve has it squashed, and the line
        # ended 4 points in, off the window.
        ask(ctl, {"cmd": "test_piece_clear"})
        shadow = {"cmd": "test_shadow", "radius": 18, "active": True, "dark": False, "x": 240, "y": 100}
        # Where the window's edge is in the picture, as the painter said.
        reach = (wait_for(lambda: ask(ctl, shadow).get("reach"), 10) or 0) / scale
        diagonal = lambda pt: pixel(png_rows(ask(ctl, {"cmd": "picture"})["png"]), round((240 + reach + pt) * scale), round((100 + reach + pt) * scale))
        steps = [i / scale for i in range(2 * scale, 8 * scale)]
        line = 4 if scale == 1 else 4.5
        on_curve = wait_for(lambda: sum(diagonal(line)) < 0.93 * sum(diagonal(6)) and near(diagonal(6), diagonal(10), 2), 10)
        check(f"{t}.shadow-corner", bool(on_curve), {"line": diagonal(line), "inside": diagonal(6), "by points": [(p, diagonal(p)) for p in steps]})

        # A window's shadow has the design's strength (T832). A small box casts a weaker one when the
        # blur is wide, as the active window's is, so the compositor asks its piece with enough of
        # the window in it. Against the design's numbers (shadow-window: 18 points down, blurred
        # 41, so a deviation of 20.5; 42% black, 73% in the dark. shadow-window-inactive: 7 down,
        # blurred 17; 24% and 49%) at the middle of the window's sides, past the line. The ground
        # is dark, so a level is nearly 2%: over the top edge, where the shadow is faintest, this
        # tells a missing one only. And where the picture ends, below the window, what is left of
        # the shadow is under 2 levels of 255 over white: cut sooner, it ends in a faint line.
        phi = lambda v: 0.5 * (1 + math.erf(v / math.sqrt(2)))
        ox, out = 240 * scale, 2 * scale
        d = (out + 0.5) / scale
        for active, dark, black, down, sigma in ((True, False, 0.42, 18, 20.5), (True, True, 0.73, 18, 20.5),
                                                 (False, False, 0.24, 7, 8.5), (False, True, 0.49, 7, 8.5)):
            ask(ctl, {"cmd": "test_piece_clear"})
            # All three points on the screen: the active one's picture is taller than it, by its reach.
            y = -30 if active else 10
            oy = y * scale
            req = {"cmd": "test_shadow", "radius": 18, "active": active, "dark": dark, "x": 240, "y": y}
            answer = wait_for(lambda: (lambda a: a if a.get("painted") else None)(ask(ctl, req)), 10) or ask(ctl, req)
            side, reach = answer.get("side", 0), answer.get("reach") or 0
            mid = side // 2
            cut = 255 * black * phi((down - reach / scale) / sigma)
            where = {"beside": ((ox + reach - 1 - out, oy + mid), phi(-d / sigma)),
                     "under": ((ox + mid, oy + side - reach + out), phi((down - d) / sigma)),
                     "over": ((ox + mid, oy + reach - 1 - out), phi((-down - d) / sigma))}

            def strengths():
                rows = png_rows(ask(ctl, {"cmd": "picture"})["png"])
                return {k: (pixel(rows, *at_px), tuple(round(g * (1 - black * part)) for g in ground)) for k, (at_px, part) in where.items()}
            right = lambda seen: all(near(got, want, 2) for got, want in seen.values())
            seen = wait_for(lambda: (lambda s: s if right(s) else None)(strengths()), 5) or strengths()
            check(f"{t}.shadow-strength.{'active' if active else 'inactive'}.{'dark' if dark else 'light'}", right(seen) and cut < 2,
                  {"seen, the design's": seen, "side": side, "reach": reach, "left at the picture's end": round(cut, 2), "ground": ground})

        # Asked large enough for the token's reach (2 × (59 + 23) + 1 points, within the piece's
        # bound at both scales), the shadow is painted: dark under the window's box.
        before = len(lines("could not paint"))
        ask(ctl, {"cmd": "test_piece_clear"})
        side, sx, sy = 2 * (59 + 23) + 1, 230, -60
        shown = show(ctl, (4, 18 << 1, side, side, "", sx, sy, False))
        # The column under the box's middle, from its bottom edge down: the darkest of it.
        column = [(sx + side // 2, y) for y in range(sy + side - 59, min(SIZE[1], sy + side - 59 + 64), 4)]

        def shadowed():
            rows = png_rows(ask(ctl, {"cmd": "picture"})["png"])
            darkest = min((at(rows, x, y) for x, y in column), key=sum)
            return darkest if sum(darkest) < sum(ground) - 12 else None
        dark = wait_for(shadowed, 10)
        rows = png_rows(ask(ctl, {"cmd": "picture"})["png"])
        check(f"{t}.shadow-painted", shown.get("ok") and bool(dark) and len(lines("could not paint")) == before,
              {"darkest under the box": dark, "ground": ground, "column": [at(rows, x, y) for x, y in column][::2], "asked": shown,
               "not painted": [l.split("could not paint")[1][:150] for l in lines("could not paint")][before:]})

        # The spinner's sheet: phase 0 has the accent arc from twelve o'clock a third of a turn
        # clockwise, the track grey elsewhere; a quarter turn later (phase 29) the arc is turned by
        # 90 degrees. Sampled on the track's circle in each cell.
        ask(ctl, {"cmd": "test_piece_clear"})
        before = len(lines("could not paint"))
        side = SPINNER_CELL * SPINNER_COLUMNS
        sheet = show(ctl, (8, 0, side, side, "", 0, 0, False))

        def on_track(phase, degrees):
            row, col = divmod(phase, SPINNER_COLUMNS)
            cx, cy = (col + 0.5) * SPINNER_CELL, (row + 0.5) * SPINNER_CELL
            a = math.radians(degrees)
            return at(rows, cx + SPINNER_TRACK * math.sin(a), cy - SPINNER_TRACK * math.cos(a))

        def disc_dark():
            nonlocal rows
            rows = png_rows(ask(ctl, {"cmd": "picture"})["png"])
            return sum(at(rows, SPINNER_CELL / 2, SPINNER_CELL / 2)) < 90
        painted = wait_for(disc_dark, 10)
        quarter = SPINNER_PHASES // 4
        samples = {"phase 0 at 60": on_track(0, 60), "phase 0 at 150": on_track(0, 150), "phase 0 at 240": on_track(0, 240),
                   f"phase {quarter} at 150": on_track(quarter, 150), f"phase {quarter} at 60": on_track(quarter, 60),
                   f"phase {quarter} at 330": on_track(quarter, 330)}
        accent = lambda c: sat(c) > 60 and c[0] > c[2]
        grey = lambda c: sat(c) < 20 and 90 < c[0] < 175
        check(f"{t}.spinner-sheet", sheet.get("ok") and bool(painted) and len(lines("could not paint")) == before
              and accent(samples["phase 0 at 60"]) and grey(samples["phase 0 at 150"]) and grey(samples["phase 0 at 240"])
              and accent(samples[f"phase {quarter} at 150"]) and grey(samples[f"phase {quarter} at 60"]) and grey(samples[f"phase {quarter} at 330"]),
              {"asked": sheet, "samples": samples, "cell corner": at(rows, 1, 1), "disc": at(rows, SPINNER_CELL / 2, SPINNER_CELL / 2),
               "not painted": [l.split("could not paint")[1][:150] for l in lines("could not paint")][before:]})

        # The sheet over a window (state 1) is the library's spinner (T1609): the pointer's disc
        # is gone, so a cell's center shows what is behind, and the arc is white, at a radius of 9 of 24.
        ask(ctl, {"cmd": "test_piece_clear"})
        behind = at(png_rows(ask(ctl, {"cmd": "picture"})["png"]), SPINNER_CELL / 2, SPINNER_CELL / 2)
        bare = show(ctl, (8, 1, side, side, "", 0, 0, False))

        def bare_arc():
            nonlocal rows
            rows = png_rows(ask(ctl, {"cmd": "picture"})["png"])
            return min(at(rows, SPINNER_CELL / 2 + 12 * math.sin(math.radians(60)), SPINNER_CELL / 2 - 12 * math.cos(math.radians(60)))[:3]) > 230
        painted = wait_for(bare_arc, 15)
        center = at(rows, SPINNER_CELL / 2, SPINNER_CELL / 2)
        check(f"{t}.spinner-window", bare.get("ok") and bool(painted) and near(center, behind) and min(behind[:3]) <= 230,
              {"asked": bare, "center": center, "behind": behind})

        # At the bound: a sheet of 1012 pixels (92 a cell) is painted; one a cell larger (1023 pixels
        # at scale 1, 1034 at 2) is never asked (the compositor refuses to make the question).
        ask(ctl, {"cmd": "test_piece_clear"})
        before = len(lines("could not paint"))
        largest = SPINNER_BOUND / scale
        at_bound = show(ctl, (8, 0, int(largest), int(largest), "", 0, 0, False))
        over = show(ctl, (8, 0, int(largest) + SPINNER_COLUMNS, int(largest) + SPINNER_COLUMNS, "", 0, 0, False))

        def big_disc_dark():
            nonlocal rows
            rows = png_rows(ask(ctl, {"cmd": "picture"})["png"])
            return sum(at(rows, largest / SPINNER_COLUMNS / 2, largest / SPINNER_COLUMNS / 2)) < 90
        big = wait_for(big_disc_dark, 15)
        check(f"{t}.spinner-bound", at_bound.get("ok") and not over.get("ok") and bool(big) and len(lines("could not paint")) == before
              and comp.poll() is None and not lines("protocol error"),
              {"at the bound": at_bound, "over it": over, "disc": at(rows, largest / SPINNER_COLUMNS / 2, largest / SPINNER_COLUMNS / 2),
               "not painted": [l.split("could not paint")[1][:150] for l in lines("could not paint")][before:]})
    finally:
        stop(comp, log, log_path, f"shell-painter-{scale}{'-' + tag if tag else ''}.log")


def main():
    if not os.access(COMPOSITOR, os.X_OK):
        where = os.path.relpath(COMPOSITOR, KIT)
        # The workflow leaves `required` beside it on arm64, where it always builds it (T437):
        # missing is a failure there. Elsewhere UNJUDGED, which the run's summary lists and never
        # counts as a pass.
        if os.path.exists(os.path.join(KIT, "target", "compositor", "required")):
            check("painter.compositor", False, f"no compositor at {where}, and this run must have one (arm64 in the workflow)")
            return len(failures)
        print(f"UNJUDGED painter: SKIPPED, no compositor at {where} (KIT_COMPOSITOR; the kit workflow builds it with every run of kit's jobs, T437)")
        return 0
    work = tempfile.mkdtemp(prefix="kit-painter-")
    try:
        for scale in (1, 2):
            run(scale, work)
        # The painter's cursors are derived from the set's SVGs (T312): the derived file agrees.
        node = shutil.which("node") or "node"
        agrees = subprocess.run([node, os.path.join(APP, "scripts", "cursors.mjs"), "--check"], capture_output=True, text=True)
        check("painter.app.cursor-set", agrees.returncode == 0, (agrees.stdout + agrees.stderr).strip()[:300])
        if not os.path.exists(APP_BUNDLE):
            check("painter.app", False, f"no bundle at {os.path.relpath(APP_BUNDLE, KIT)} (behaviour.sh builds it)")
        else:
            for scale in (1, 2):
                run_app(scale, work, "")
            run_app(1, work, "mmap-threshold-65536", {"MALLOC_MMAP_THRESHOLD_": "65536"}, judge=False)
    finally:
        shutil.rmtree(work, ignore_errors=True)
    return len(failures)


if __name__ == "__main__":
    sys.exit(main())
