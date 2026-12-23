"""The scale of the display a component is shown on, as the component reads it (T762;
packages/react/src/displayScale.ts, `useDisplayScale`). The fixture (app/displayScale.tsx) shows
the number and notes each render of the component that reads it and of a sibling that does not.
The display's scale is changed under it: 1.5, 2, 4/3 (160/120, which no decimal is), and 1.

- `display-scale.window.*`, `display-scale.surface.*`: in the session's compositor, a window and a
  bar at the display's top edge. A change of scale changes their size in points too.
- `display-scale.ours.*`: a window on our compositor, headless and started at 1.5: it keeps its size
  in points, so the scale alone changes.

Of each: the number shown is the display's, exactly; the component rendered once for each change;
the sibling rendered once. At the start (`start`) the first render of all may have had 1, before
the window has its display; and the bar, started at 1.5, may then have 2, the whole number a shell
surface is drawn at until its display has given the fraction. FAIL on main, which has no such hook.

Our compositor's binary as for the painter's check (painter.py); without one an UNJUDGED line,
except on arm64 in the workflow, where a missing one is a FAIL.

Linux, in the shard's sway session:

    python3 packages/components/test/display_scale.py     # after building test/app/displayScale.tsx

Each check prints PASS or FAIL with what it saw; the exit status is the number of failures."""
import json, math, os, subprocess, sys, tempfile

HERE = os.path.dirname(os.path.abspath(__file__))
KIT = os.path.abspath(os.path.join(HERE, "..", "..", ".."))
sys.path.insert(0, HERE)
sys.path.insert(0, os.path.join(KIT, "tests", "lib"))
from behaviour import check, failures  # noqa: E402
from kitapp import App, find  # noqa: E402
from painter import COMPOSITOR, ask, wait_for  # noqa: E402

BUNDLE = os.path.join(HERE, "app", "dist", "displayScale.mjs")
# The scales set one after the other, in 120ths of a pixel a point, as displays give them.
STEPS = (180, 240, 160, 120)


def swaymsg(*args):
    p = subprocess.run(["swaymsg", *args], capture_output=True, text=True, timeout=5)
    if p.returncode != 0:
        raise RuntimeError(f"swaymsg {' '.join(args)}: {(p.stdout + p.stderr).strip()[:300]}")
    return p.stdout


def judge(tag, work, set_scale, env, first, **app):
    """One start of the fixture at the scale `first`, then each of STEPS that is a change."""
    out = os.path.join(work, tag + ".jsonl")
    set_scale(first)
    a = App(bundle=BUNDLE, n=0, cwd=work, env={"DISPLAY_SCALE_OUT": out, **env}, **app)

    def lines(key):
        try:
            return [l[key] for l in map(json.loads, open(out)) if key in l]
        except (OSError, ValueError):
            return []

    def shown():
        try:
            return (find(a.tree(), "scale") or {}).get("label")
        except Exception:  # not serving yet
            return None

    try:
        a.wait_sockets(30)
        for name, n in (("start", first), *((str(n), n) for n in STEPS[STEPS[0] == first:])):
            before = lines("reader")
            if name != "start":
                set_scale(n)
            want = n / 120
            got = wait_for(lambda: (t := shown()) and float(t) == want and t, 15)
            renders = lines("reader")
            allowed = (before + [want],)
            if name == "start":
                allowed = ([want], [1, want]) + (([1, math.ceil(want), want],) if tag == "surface" else ())
            check(f"display-scale.{tag}.{name}", bool(got) and renders in allowed,
                  {"want": want, "shown": shown(), "renders": renders})
        check(f"display-scale.{tag}.only-its-readers", len(lines("other")) == 1, {"other": len(lines("other"))})
    except Exception as e:
        check(f"display-scale.{tag}", False, {"error": str(e)[:800], "log": open(a.err_path, errors="replace").read()[-1200:]})
    finally:
        a.stop()


def in_session(work):
    output = json.loads(swaymsg("-t", "get_outputs", "-r"))[0]
    name, scale = output["name"], output["scale"]

    def set_scale(n):
        swaymsg("output", name, "scale", repr(n / 120))

    try:
        judge("window", work, set_scale, {}, 120, size="400x300")
        judge("surface", work, set_scale, {"DISPLAY_SCALE_MODE": "surface", "KIT_SHELL": "1"}, 180, size=None, painter="shipped")
    finally:
        swaymsg("output", name, "scale", repr(scale))


def on_ours(work):
    if not os.access(COMPOSITOR, os.X_OK):
        where = os.path.relpath(COMPOSITOR, KIT)
        if os.path.exists(os.path.join(KIT, "target", "compositor", "required")):
            check("display-scale.ours", False, f"no compositor at {where}, and this run must have one (arm64 in the workflow)")
        else:
            print(f"UNJUDGED display-scale.ours: SKIPPED, no compositor at {where} (KIT_COMPOSITOR)", flush=True)
        return
    rt = os.path.join(work, "ours")
    os.mkdir(rt, 0o700)
    env = dict(os.environ, XDG_RUNTIME_DIR=rt)
    env.pop("WAYLAND_DISPLAY", None)
    env.pop("NOTIFY_SOCKET", None)
    log_path = os.path.join(rt, "compositor.log")
    log = open(log_path, "w")
    name = "kit-display-scale"
    p = subprocess.Popen([COMPOSITOR, "--headless", "--size", "1800x1200", "--scale", "1.5", "--renderer", "pixman",
                          "--socket", name, "--control", "--no-shell-folders"], cwd=KIT, env=env, stdout=log, stderr=subprocess.STDOUT)
    ctl = os.path.join(rt, name + ".control")
    sizes = []

    def set_scale(n):
        # What the window is before the change; `exact`: windows are told the scale itself.
        sizes.extend([w["width"], w["height"]] for w in ask(ctl, {"cmd": "windows"})["windows"])
        answer = ask(ctl, {"cmd": "set_scale", "scale": n / 120, "way": "exact"})
        if not answer.get("ok"):
            raise RuntimeError(f"set_scale {n}/120: {answer}")

    try:
        if not wait_for(lambda: os.path.exists(ctl), 15):
            check("display-scale.ours", False, {"error": "the compositor did not start", "log": open(log_path, errors="replace").read()[-1500:]})
            return
        judge("ours", work, set_scale, {"XDG_RUNTIME_DIR": rt, "WAYLAND_DISPLAY": name}, 180, size="400x300")
        check("display-scale.ours.same-size", len(sizes) >= 3 and all(s == sizes[0] for s in sizes), {"points": sizes})
    finally:
        p.terminate()
        p.wait(10)
        log.close()


def main():
    with tempfile.TemporaryDirectory(prefix="kit-scale-", dir="/tmp") as work:
        with open(os.path.join(work, "package.json"), "w") as f:
            json.dump({"name": "display-scale", "private": True, "kit": {"id": "com.rougeos.test.DisplayScale"}}, f)
        in_session(work)
        on_ours(work)
    return len(failures)


if __name__ == "__main__":
    sys.exit(main())
