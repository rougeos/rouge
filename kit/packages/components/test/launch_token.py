"""A press in a bar on an app that is already open (T511; docs/app-structure.md, "Launches";
desktop/compositor/docs/activation.md). Under our compositor, headless with its test input: a bar
of the shell (test/app/shell.tsx, SHELL_TEST_MODE=launcher) that never takes the keyboard, an app
of an id of its own (test/app/lifetime.tsx), and another app's window opened over it, which the
person clicks. The bar's buttons start the app a second time, as a dock does; that start hands its
launch to the running app and ends.

- `launch-token.bare`: the start without what the press gives (`launchEnvironment`): the launch
  reaches the app, the other window keeps the keyboard and stays in front, and the app's window
  asks for attention.
- `launch-token.open`: with it, the app's window comes to the front with the keyboard, and asks
  for attention no more. ROUNDS times, the person clicking the other window between.
- `launch-token.late`: with it, but the person clicks the other window while the start is on its
  way (held LATE_S): as `bare`.
- `launch-token.start-only`: the token the app itself was started with is not in the environment
  its code sees, so nothing it starts is handed one that is spent.
- `launch-token.log`: the compositor's log and the apps' hold no line with a token in it (the
  variable's name, or the text a second start was given).

The compositor's binary as for the painter's check (painter.py): KIT_COMPOSITOR, or
target/compositor/rouge-compositor; without one an UNJUDGED line, except on arm64 in the workflow,
where a missing one is a FAIL. Each check prints PASS or FAIL with what it saw; the exit status is
the number of failures."""
import json, os, shlex, shutil, signal, subprocess, sys, tempfile, time

HERE = os.path.dirname(os.path.abspath(__file__))
KIT = os.path.abspath(os.path.join(HERE, "..", "..", ".."))
sys.path.insert(0, HERE)
sys.path.insert(0, os.path.join(KIT, "tests", "lib"))
from behaviour import check, failures  # noqa: E402
from kitapp import App, CLI, NODE, PAINTER_ENV  # noqa: E402
from lifetime import BUNDLE, Early  # noqa: E402
from painter import COMPOSITOR, ask, near, pixel, png_rows, wait_for  # noqa: E402

SHELL = os.path.join(HERE, "app", "dist", "shell.mjs")
APP = {"id": "com.rougeos.test.LaunchToken"}
NAME = "kit-launch-token"
# The buttons' centres in the bar, 40 high: 80 wide, from 16 and from 112. Its colour.
OPEN, BARE = (56, 20), (152, 20)
BAR = (0xC0, 0x20, 0x40)
ROUNDS = 3
# How long the late start waits before it runs: past the click that follows the press.
LATE_S = 1.0
# How long nothing must have moved after a launch has reached the app.
STILL_S = 0.5


def main():
    if not os.access(COMPOSITOR, os.X_OK):
        where = os.path.relpath(COMPOSITOR, KIT)
        if os.path.exists(os.path.join(KIT, "target", "compositor", "required")):
            check("launch-token.compositor", False, f"no compositor at {where}, and this run must have one (arm64 in the workflow)")
            return len(failures)
        print(f"UNJUDGED launch-token: SKIPPED, no compositor at {where} (KIT_COMPOSITOR)")
        return 0
    work = tempfile.mkdtemp(prefix="kit-launch-token-", dir="/tmp")
    rt = os.path.join(work, "run")
    os.mkdir(rt, 0o700)
    ours = {"XDG_RUNTIME_DIR": rt, "WAYLAND_DISPLAY": NAME}
    given = os.path.join(work, "given")
    # The second start, as a dock makes it: a script, so that it can be held and can note what it
    # was given (read by this check alone).
    script = os.path.join(work, "start.sh")
    with open(script, "w") as f:
        f.write(f"""#!/bin/sh
printf '%s\\n' "$XDG_ACTIVATION_TOKEN" >> {shlex.quote(given)}
sleep "$(cat {shlex.quote(work)}/late 2>/dev/null || echo 0)"
exec {shlex.quote(NODE)} {shlex.quote(CLI)} start --bundle {shlex.quote(BUNDLE)} --size 400x300
""")
    os.chmod(script, 0o755)
    passed = {k: v for k, v in dict(os.environ, **PAINTER_ENV["cpu"], **ours).items() if k not in ("KIT_NEW_INSTANCE", "NOTIFY_SOCKET")}
    start = {"file": script, "args": [], "cwd": os.path.join(work, "app"), "env": passed}
    env = dict(os.environ, **PAINTER_ENV["cpu"], XDG_RUNTIME_DIR=rt, ROUGE_COMPOSITOR_TEST_INPUT="1", ROUGE_COMPOSITOR_LOG="trace",
               KIT_SHELL="1", SHELL_TEST_MODE="launcher", SHELL_TEST_START=json.dumps(start))
    for k in ("WAYLAND_DISPLAY", "NOTIFY_SOCKET"):
        env.pop(k, None)
    log_path = os.path.join(rt, "compositor.log")
    ctl = os.path.join(rt, NAME + ".control")
    app = other = None
    with open(log_path, "w") as log:
        comp = subprocess.Popen([COMPOSITOR, "--headless", "--size", "1200x800", "--scale", "1", "--renderer", "pixman", "--socket", NAME,
                                 "--control", "--no-shell-folders", "--shell", f"{NODE} {CLI} start --bundle {SHELL}"],
                                cwd=KIT, env=env, stdout=log, stderr=subprocess.STDOUT)
    try:
        if not wait_for(lambda: os.path.exists(ctl), 15):
            check("launch-token.start", False, {"log": open(log_path, errors="replace").read()[-1500:]})
            return len(failures)

        def windows():
            return [w for w in ask(ctl, {"cmd": "windows"}).get("windows", []) if w.get("mapped")]

        def click(x, y):
            ask(ctl, {"cmd": "test_click", "x": x, "y": y})

        # The app first, then the other window over it, larger: a corner of it is always in reach.
        app = Early(work, "app", APP, {**ours, "LIFETIME_HOLD_MS": "0", "XDG_ACTIVATION_TOKEN": "of-the-first-start"}, by_bus=False)
        mine = wait_for(lambda: next((w for w in windows() if w.get("app_id") == APP["id"]), None), 30)
        other = App(bundle=SHELL, size="600x500", n=0, painter="cpu", cwd=KIT, env={**ours, "SHELL_TEST_MODE": "window"})
        other.wait_first_frame(30)
        theirs = wait_for(lambda: next((w for w in windows() if w.get("app_id") != APP["id"]), None), 30)
        launched = wait_for(lambda: len(app.events("launch")) == 1, 10)
        # The bar on the screen: its space alone is kept before it is drawn (T390).
        bar = wait_for(lambda: near(pixel(png_rows(ask(ctl, {"cmd": "picture"})["png"]), 600, 20), BAR), 30)
        if not (mine and theirs and launched and bar):
            check("launch-token.ready", False, {"mine": mine, "theirs": theirs, "launched": launched, "bar": bar,
                                                "log": open(log_path, errors="replace").read()[-1200:]})
            return len(failures)

        def state():
            """Who has the keyboard and who is in front (the last of the list), by name; and
            whether the app's window asks for attention."""
            names = {mine["id"]: "app", theirs["id"]: "other"}
            ws = windows()
            return {"keyboard": [names.get(w["id"]) for w in ws if w["focused"]], "front": names.get(ws[-1]["id"]) if ws else None,
                    "attention": next((w["attention"] for w in ws if w["id"] == mine["id"]), None)}

        def person_in_other():
            w = next(w for w in windows() if w["id"] == theirs["id"])
            click(w["x"] + w["width"] - 30, w["y"] + w["height"] - 30)
            return wait_for(lambda: state()["keyboard"] == ["other"] and state()["front"] == "other", 5, 0.02)

        def launch(at, then=None):
            """Presses the button at `at`; the state once the launch has reached the app and
            nothing more has moved for STILL_S."""
            before = len(app.events("launch"))
            click(*at)
            if then:
                then()
            arrived = wait_for(lambda: len(app.events("launch")) > before, 30, 0.02)
            time.sleep(STILL_S)
            return bool(arrived), state()

        rendered = app.events("render")
        check("launch-token.start-only", [e.get("hasStartToken") for e in rendered] == [False], rendered)

        kept = {"keyboard": ["other"], "front": "other", "attention": True}
        came = {"keyboard": ["app"], "front": "app", "attention": False}

        ready = person_in_other()
        arrived, s = launch(BARE)
        check("launch-token.bare", ready and arrived and s == kept, {"arrived": arrived, "state": s, "wanted": kept})

        rounds = []
        for _ in range(ROUNDS):
            ready = person_in_other()
            arrived, s = launch(OPEN)
            rounds.append({"ready": bool(ready), "arrived": arrived, **s})
        check("launch-token.open", all(r == {"ready": True, "arrived": True, **came} for r in rounds), {"rounds": rounds, "wanted": came})

        ready = person_in_other()
        with open(os.path.join(work, "late"), "w") as f:
            f.write(str(LATE_S))
        arrived, s = launch(OPEN, person_in_other)
        check("launch-token.late", ready and arrived and s == kept, {"arrived": arrived, "state": s, "wanted": kept})

        tokens = [t for t in open(given).read().split("\n")[:-1]]
        logs = {"compositor": log_path, "app": app.err_path, "other": other.err_path}
        held = [n for n, p in logs.items() if any(t in open(p, errors="replace").read() for t in tokens + ["XDG_ACTIVATION_TOKEN="] if t)]
        check("launch-token.log", [bool(t) for t in tokens] == [False] + [True] * (ROUNDS + 1) and len(set(tokens)) == len(tokens) and not held,
              {"given": [len(t) for t in tokens], "logs_with_one": held})
    finally:
        if other:
            other.stop()
        if app:
            app.stop()
        comp.send_signal(signal.SIGTERM)
        try:
            comp.wait(10)
        except subprocess.TimeoutExpired:
            comp.kill()
        saved = os.path.join(KIT, "tests", "results", "launch-token")
        os.makedirs(saved, exist_ok=True)
        shutil.copy(log_path, os.path.join(saved, "compositor.log"))
        shutil.rmtree(work, ignore_errors=True)
    print(f"{len(failures)} failures", flush=True)
    return len(failures)


if __name__ == "__main__":
    sys.exit(main())
