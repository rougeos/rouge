"""The desktop as a person sees it, in pictures to look at (T810): our compositor with the pieces it
runs in a session (the painter of the windows' frames, and the desktop's program with the menu bar,
from their own bundles) and an app's window, light then dark, at scale 1 and 2. The wallpaper is
the compositor's own: no program draws it. Drawn with OpenGL ES (llvmpipe), as on a machine with a
GPU.

- `desktop-look.scale-N.bar`: the menu bar has drawn its words before the first picture is taken,
  which is waited for, at most 15 s;
- `desktop-look.scale-N.<look>`: beside the window and under the bar, the display is the wallpaper's
  gradient (desktop/compositor/src/wallpaper.rs), to within 2 levels of 255;
- `desktop-look.scale-N.tint-<look>`: the window's chrome is painted by the compositor, in the tone
  the wallpaper's color gives it: the app tells its own background and paints none (T815);
- `desktop-look.scale-N.corners`: the window's four corners are cut, the wallpaper under its shadow
  showing a point inside each, in light, where the window is far lighter than both;
- the pictures, `desktop-look/<look>-<scale>.png`, in the CI job's log folder (`build/ci-logs` of
  the checkout, uploaded with the job's logs) when there is one, else in tests/results.

The compositor's binary as for the painter's check (painter.py): KIT_COMPOSITOR, or
target/compositor/rouge-compositor; without one an UNJUDGED line, except on arm64 in the workflow,
where a missing one is a FAIL.

Linux:

    python3 packages/components/test/desktop_look.py   # after building appWindow.tsx, the painter and ../desktop/apps/shell

Each check prints PASS or FAIL with what it saw; the exit status is the number of failures."""
import os, shutil, subprocess, sys, tempfile, time

HERE = os.path.dirname(os.path.abspath(__file__))
KIT = os.path.abspath(os.path.join(HERE, "..", "..", ".."))
sys.path.insert(0, HERE)
sys.path.insert(0, os.path.join(KIT, "tests", "lib"))
from checks import check, failures  # noqa: E402
from kitapp import CLI, NODE  # noqa: E402
from pixels import pixel, png_rows  # noqa: E402
from compositor import COMPOSITOR, ask, wait_for  # noqa: E402
from painter import APP as PAINTER, APP_BUNDLE as PAINTER_BUNDLE  # noqa: E402
from shape import open_app, stop  # noqa: E402

PROGRAM = os.path.join(KIT, "..", "desktop", "apps", "shell")
SCREEN = (1280, 800)  # points
WINDOW = "820x520"
# The gradient's colors, top left to bottom right.
COLORS = ((0x3D, 0x4A, 0x5C), (0x5B, 0x4A, 0x6B), (0x8A, 0x6A, 0x52))
LOGS = os.path.join(KIT, "..", "build", "ci-logs")
OUT = os.path.join(LOGS if os.path.isdir(LOGS) else os.path.join(KIT, "tests", "results"), "desktop-look")


def gradient(x, y, w, h):
    t = (x + 0.5) / w + (y + 0.5) / h
    i = 0 if t < 1 else 1
    return tuple(a + (b - a) * (t - i) for a, b in zip(COLORS[i], COLORS[i + 1]))


def bar_edges(rows, width, scale):
    """How many pixels of the bar's strip stand out from the one at their left: its words and icons.
    The wallpaper has none, and a bar that is only its fill has none."""
    return sum(max(abs(p - q) for p, q in zip(pixel(rows, x, y), pixel(rows, x - 1, y))) > 40
               for y in range(2 * scale, 24 * scale) for x in range(1, width))


def run(scale, work):
    name = f"kit-look-{scale}"
    rt = os.path.join(work, name)
    os.mkdir(rt, 0o700)
    env = dict(os.environ, XDG_RUNTIME_DIR=rt, ROUGE_COMPOSITOR_TEST_INPUT="1")
    env.setdefault("KIT_ADDON", os.path.join(KIT, "target", "addon", "kit_node_host.node"))
    env.pop("WAYLAND_DISPLAY", None)
    env.pop("NOTIFY_SOCKET", None)
    log_path = os.path.join(rt, "compositor.log")
    log = open(log_path, "w")
    app = lambda folder, bundle: f"{NODE} {CLI} start --app {folder} --bundle {bundle}"
    comp = subprocess.Popen(
        [COMPOSITOR, "--headless", "--size", f"{SCREEN[0] * scale}x{SCREEN[1] * scale}", "--scale", str(scale), "--renderer", "gles",
         "--socket", name, "--control", "--no-shell-folders", "--shell", app(PAINTER, PAINTER_BUNDLE),
         "--shell-reserving", app(PROGRAM, os.path.join(PROGRAM, "dist", "app.mjs"))],
        cwd=KIT, env=env, stdout=log, stderr=subprocess.STDOUT)
    ctl = os.path.join(rt, name + ".control")
    said = lambda words: words in open(log_path, errors="replace").read()
    tag, a = f"desktop-look.scale-{scale}", None
    try:
        up = wait_for(lambda: os.path.exists(ctl) and said("the usable area is now") and said("switched to set"), 40)
        if not up:
            check(f"{tag}.up", False, open(log_path, errors="replace").read().splitlines()[-8:])
            return
        a = open_app(60 + scale, rt, name, size=WINDOW)
        edges, least = [0], 40 * scale * scale

        def drawn():
            edges[0] = bar_edges(png_rows(ask(ctl, {"cmd": "picture"})["png"]), SCREEN[0] * scale, scale)
            return edges[0] >= least

        is_drawn = bool(wait_for(drawn, 15))
        seen = {"edge pixels in the bar's strip": edges[0], "wanted": least}
        check(f"{tag}.bar", is_drawn, seen if is_drawn else {"the bar did not draw": seen})
        for look in ("light", "dark"):
            a.inspect.call("appearance", dark=look == "dark")
            a.inspect.idle(5)
            time.sleep(0.5)
            png = ask(ctl, {"cmd": "picture"})["png"]
            with open(os.path.join(OUT, f"{look}-{scale}.png"), "wb") as f:
                f.write(png)
            rows, (w, h) = png_rows(png), (SCREEN[0] * scale, SCREEN[1] * scale)
            # Two strips along the sides, clear of the bar, of the window and of its shadow.
            spots = [(x, y) for x in (3, w - 4) for y in range(60 * scale, h, 40)]
            off = max((max(abs(p - q) for p, q in zip(pixel(rows, x, y), gradient(x, y, w, h))), (x, y)) for x, y in spots)
            check(f"{tag}.{look}", off[0] <= 2, {"largest difference": round(off[0], 2), "at": off[1], "of": len(spots)})
            told, comp_side = (a.inspect.call("window").get("material") or {}).get("fill"), ask(ctl, {"cmd": "material"})
            tint, wall = comp_side.get("tint"), ask(ctl, {"cmd": "wallpaper"})["wallpaper"]["color"]
            check(f"{tag}.tint-{look}", bool(told) and tint == wall is not None and (comp_side.get("fill") or {}).get("fills", 0) >= 1,
                  {"told": told, "tint": tint, "wallpaper": wall, "fills": comp_side.get("fill")})
            if look == "light":
                win = next(v for v in ask(ctl, {"cmd": "windows"})["windows"] if v.get("mapped"))
                xs, ys = (win["x"] + 1, win["x"] + win["width"] - 2), (win["y"] + 1, win["y"] + win["height"] - 2)
                seen = [pixel(rows, x * scale, y * scale) for y in ys for x in xs]
                inside = pixel(rows, (win["x"] + win["width"] // 2) * scale, (win["y"] + 3) * scale)
                check(f"{tag}.corners", all(max(p) < 150 for p in seen) and min(inside) > 180, {"corners": seen, "top edge": inside})
    finally:
        if a:
            a.stop()
        stop(comp, log, log_path, f"look-{scale}.log")


def main():
    if not os.access(COMPOSITOR, os.X_OK):
        where = os.path.relpath(COMPOSITOR, KIT)
        if os.path.exists(os.path.join(KIT, "target", "compositor", "required")):
            check("desktop-look.compositor", False, f"no compositor at {where}, and this run must have one (arm64 in the workflow)")
            return len(failures)
        print(f"UNJUDGED desktop-look: SKIPPED, no compositor at {where} (KIT_COMPOSITOR; the kit workflow builds it with every run of kit's jobs, T437)")
        return 0
    os.makedirs(OUT, exist_ok=True)
    work = tempfile.mkdtemp(prefix="look-", dir="/tmp")  # short: sockets
    try:
        for scale in (1, 2):
            run(scale, work)
    finally:
        shutil.rmtree(work, ignore_errors=True)
    return len(failures)


if __name__ == "__main__":
    sys.exit(main())
