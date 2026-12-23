"""The inspect interface on a shell surface (T543, docs/backend.md, "The inspect interface"), under the headless
session's compositor (sway): a top bar of test/app/shell.tsx (SHELL_TEST_MODE=inspect, 40 high,
#c02040) holding a text, a button that counts presses, and from the first press a square that
fades in over 3 s; beside it an ordinary window of the same app.

- `tree`: the surface's node holds its content as the renderer describes it, in the surface's
  points: the text (si-clock, "12:34") and the button (si-press, "pressed 0"), found by `find`;
- `idle` on the surface at rest answers within a second, named or not (one surface shown);
- `act` press reaches the surface's button (its label says "pressed 1"), and right after it,
  while the square fades in, `idle` with a short timeout answers that the surface is not idle;
  `idle` with time enough answers once the fade has ended (the square drawn at full opacity);
- `drawn` on the surface names what it draws, at its place in the surface;
- an element with no motion of its own is there in full from its first frame, and gone at once, as in
  a window: it faded in and out over 0.3 s, as the renderer does unless told otherwise;
- `act` focus on the surface answers an error that names what is missing;
- a surface not declared, a surface named in an app with a window, and `snapshot` on a surface
  each answer an error, never a silent success;
- the surface's picture is what the display shows where it is (kitapp.surface_picture): as wide
  as the display and 40 high, the bar's colour where it draws nothing else.

Linux, in the headless session:

    python3 packages/components/test/shell_inspect.py     # after building test/app/shell.tsx

Each check prints PASS or FAIL with what it saw; the exit status is the number of failures."""
import os, sys, time

HERE = os.path.dirname(os.path.abspath(__file__))
KIT = os.path.abspath(os.path.join(HERE, "..", "..", ".."))
sys.path.insert(0, os.path.join(KIT, "tests", "lib"))
sys.path.insert(0, HERE)
from kitapp import InspectError, RUN, find, surface_picture  # noqa: E402
from behaviour import check, failures  # noqa: E402
from shell import log_tail, near, output_size, shell, shown_surface, window  # noqa: E402

SURFACE = "inspect-bar"
HEIGHT = 40
BAR = (0xC0, 0x20, 0x40)


def error_of(f):
    """The error a request answered, or None when it succeeded."""
    try:
        f()
    except InspectError as e:
        return str(e)
    return None


def label_once(a, id, want, timeout=5):
    """The label of node `id` once it is `want`, or as it is after `timeout`."""
    end = time.time() + timeout
    got = None
    while time.time() < end:
        n = find(a.tree(), id)
        got = n and n.get("label")
        if got == want:
            break
        time.sleep(0.05)
    return got


def surface_checks(a):
    surf = shown_surface(a)
    tree = a.tree()
    node = find(tree, SURFACE)
    clock = find(tree, "si-clock")
    press = find(tree, "si-press")
    inside = lambda n: n is not None and 0 <= n["bounds"][1] and n["bounds"][1] + n["bounds"][3] <= HEIGHT + 0.5
    check("shell-inspect.tree.content", node is not None and bool(node.get("children")) and clock is not None and press is not None,
          {"surface": surf, "children": len((node or {}).get("children") or [])})
    check("shell-inspect.tree.clock", clock is not None and clock.get("label") == "12:34" and inside(clock), {"clock": clock})
    check("shell-inspect.tree.button", press is not None and press.get("role") == "button" and press.get("label") == "pressed 0" and inside(press),
          {"button": press})

    t = time.time()
    at_rest_ms = round(t * 1000)
    named = error_of(lambda: a.inspect.idle(5, surface=SURFACE))
    t_named = time.time() - t
    t = time.time()
    unnamed = error_of(lambda: a.inspect.idle(5))
    t_unnamed = time.time() - t
    check("shell-inspect.idle.at-rest", named is None and unnamed is None and t_named < 1 and t_unnamed < 1,
          {"named": named, "named_s": round(t_named, 3), "unnamed": unnamed, "unnamed_s": round(t_unnamed, 3), "at_ms": at_rest_ms})

    pressed = error_of(lambda: a.inspect.act("si-press", surface=SURFACE))
    # Right after the press the app answers it and the square starts its 3 s fade: not idle.
    t = time.time()
    early_ms = round(t * 1000)
    early = error_of(lambda: a.inspect.idle(0.5, surface=SURFACE))
    t_early = time.time() - t
    check("shell-inspect.idle.animating", early is not None and "not idle" in early and t_early < 2,
          {"press": pressed, "idle_0.5s": early, "answered_s": round(t_early, 3), "at_ms": early_ms})
    t = time.time()
    late = error_of(lambda: a.inspect.idle(10, surface=SURFACE))
    t_late = time.time() - t
    fader = a.inspect.drawn("si-fader", surface=SURFACE) if late is None else None
    check("shell-inspect.idle.after-the-fade", late is None and fader is not None and fader.get("opacity", 0) >= 0.999,
          {"idle_10s": late, "waited_s": round(t_late, 2), "fader": fader})
    check("shell-inspect.act.press", pressed is None and label_once(a, "si-press", "pressed 1") == "pressed 1",
          {"press": pressed, "label": (find(a.tree(), "si-press") or {}).get("label")})

    drawn = error_of(lambda: a.inspect.drawn("si-clock", surface=SURFACE))
    d = a.inspect.drawn("si-clock", surface=SURFACE) if drawn is None else None
    check("shell-inspect.drawn", d is not None and d["bounds"][2] > 0 and d["bounds"][1] + d["bounds"][3] <= HEIGHT + 0.5,
          {"error": drawn, "drawn": d, "tree": clock and clock["bounds"]})

    # At the second press one square goes and another comes, neither with a motion of its own. The
    # first reading is a few ms after its first frame, and a fade would take 300.
    a.inspect.act("si-press", surface=SURFACE)
    came, went, seen = None, None, []
    end = time.time() + 5
    while time.time() < end and (came is None or time.time() < came + 0.5):
        try:
            seen.append(a.inspect.drawn("si-plain-2", surface=SURFACE)["opacity"])
            came = came or time.time()
        except InspectError:
            time.sleep(0.001)
        if came and went is None:
            went = error_of(lambda: a.inspect.drawn("si-plain-1", surface=SURFACE)) or "still drawn"
    check("shell-inspect.no-motion-asked-for-none-shown", bool(seen) and min(seen) >= 0.999 and went != "still drawn",
          {"readings": len(seen), "first": seen[:5], "the_one_before": went})

    focus = error_of(lambda: a.inspect.act("si-press", "focus", surface=SURFACE))
    check("shell-inspect.act.focus-refused", focus is not None and "only a press" in focus, {"error": focus})
    unknown = error_of(lambda: a.inspect.idle(1, surface="nothing-of-that-name"))
    check("shell-inspect.surface.unknown", unknown is not None and "no shell surface" in unknown and SURFACE in unknown, {"error": unknown})
    snap = error_of(lambda: a.inspect.snapshot(os.path.join(RUN, "si.png"), surface=SURFACE))
    check("shell-inspect.snapshot-refused", snap is not None and "surface_picture" in snap, {"error": snap})

    ow, _ = output_size()
    path = os.path.join(RUN, "si-surface.png")
    shot = None
    try:
        surface_picture(a, SURFACE, (0, 0, ow, HEIGHT), path)
        from PIL import Image
        img = Image.open(path).convert("RGB")
        # The bar's colour at its right end, where it draws nothing else.
        shot = {"size": list(img.size), "right_end": img.getpixel((img.size[0] - 4, HEIGHT // 2))}
    except Exception as e:  # noqa: BLE001
        shot = {"error": str(e)[:400]}
    check("shell-inspect.picture", shot.get("size") == [ow, HEIGHT] and near(shot.get("right_end", (0, 0, 0)), BAR, 8), shot)


def main():
    w = window()
    a = None
    try:
        named = error_of(lambda: w.inspect.idle(1, surface=SURFACE))
        check("shell-inspect.surface.in-a-window-app", named is not None and "has a window" in named, {"error": named})
        a = shell("inspect", 12)
        try:
            surface_checks(a)
        except Exception as e:  # noqa: BLE001
            check("shell-inspect.ran", False, {"error": str(e)[:800]})
    finally:
        if a:
            if failures:
                # The surface's idle reads (KIT_SHELL_TRACE), with their wall times, then the log's end.
                lines = open(a.err_path, errors="replace").read().splitlines()
                print("\n".join(l for l in lines if "idle read" in l or "press" in l.lower())[-60000:], flush=True)
                print("\n".join(l for l in lines if "idle read" not in l)[-3000:], flush=True)
            a.stop()
        w.stop()
        if failures:
            log_tail(w)
    return len(failures)


if __name__ == "__main__":
    sys.exit(main())
