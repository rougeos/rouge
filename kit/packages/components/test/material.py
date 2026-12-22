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
- the window resized: the rectangle told follows.

Then the same app in the session's compositor, which has no such protocol: nothing is asked
(`window`'s `material` is null) and the frame is the opaque form.

The compositor's binary as for the painter's check (painter.py): KIT_COMPOSITOR, or
target/compositor/rouge-compositor; without one an UNJUDGED line, except on arm64 in the workflow,
where a missing one is a FAIL.

Linux:

    python3 packages/components/test/material.py     # after building test/app/appWindow.tsx

Each check prints PASS or FAIL with what it saw; the exit status is the number of failures."""
import os, shutil, sys, tempfile

HERE = os.path.dirname(os.path.abspath(__file__))
KIT = os.path.abspath(os.path.join(HERE, "..", "..", ".."))
sys.path.insert(0, HERE)
sys.path.insert(0, os.path.join(KIT, "tests", "lib"))
from behaviour import check, failures  # noqa: E402
from kitapp import App  # noqa: E402
from painter import COMPOSITOR, ask, wait_for  # noqa: E402
from shape import BUNDLE, APP_SIZE, open_app, start, stop  # noqa: E402


def alpha(fill):
    """The alpha of a `#rrggbb` or `#rrggbbaa` fill, 0 to 1 (None if it is not one)."""
    if not isinstance(fill, str) or not fill.startswith("#") or len(fill) not in (7, 9):
        return None
    return int(fill[7:9], 16) / 255 if len(fill) == 9 else 1.0


def state(a):
    """The material as the app last told it ({"rects", "drawn"}), and the frame's fill."""
    m = a.inspect.call("window").get("material") or {}
    fill = (a.inspect.call("node", id="win").get("style") or {}).get("fill")
    return m, fill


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
            # Blurred and seen: not hidden by the window's own surface (an opaque window would).
            return c if st.get("materials") == 1 and st.get("kept", 0) >= 1 and st.get("seen") == 1 and st.get("blurs", 0) >= 1 else None
        comp_side = wait_for(planned, 5, 0.1) or ask(ctl, {"cmd": "material"})
        check(f"{tag}.told", got is not None and m.get("rects") == [[0, 0, w, h, 0]],
              {"material": m, "window": [w, h]})
        check(f"{tag}.translucent", got is not None and alpha(fill) is not None and alpha(fill) < 1,
              {"fill": fill, "drawn": m.get("drawn")})
        stats = comp_side.get("stats") or {}
        check(f"{tag}.drawn", comp_side.get("drawn") is True and stats.get("materials") == 1 and stats.get("kept", 0) >= 1
              and stats.get("seen") == 1 and stats.get("blurs", 0) >= 1,
              {"compositor": comp_side})

        ask(ctl, {"cmd": "set_material", "on": False})
        got = settled(False)
        m, fill = got or state(a)
        check(f"{tag}.off-opaque", got is not None and alpha(fill) == 1.0, {"fill": fill, "material": m})
        ask(ctl, {"cmd": "set_material", "on": True})
        got = settled(True)
        m, fill = got or state(a)
        check(f"{tag}.on-again", got is not None and alpha(fill) < 1, {"fill": fill, "material": m})

        a.inspect.call("resize", width=w + 80, height=h)
        got = settled(True, w + 80)
        m, _ = got or state(a)
        check(f"{tag}.resized", got is not None, {"material": m, "asked": [w + 80, h]})
    except Exception as e:  # noqa: BLE001
        check(f"{tag}.ran", False, repr(e))
    finally:
        if a:
            a.stop()
        stop(comp, log, log_path, f"compositor-material-{scale}.log")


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
        run_elsewhere()
    finally:
        shutil.rmtree(work, ignore_errors=True)
    return len(failures)


if __name__ == "__main__":
    sys.exit(main())
