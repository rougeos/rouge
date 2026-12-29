#!/usr/bin/env python3
"""The desktop's one program (T809; docs/proposals/desktop-program.md): what happens to the others,
and to the windows, when something in it fails. What the menu bar shows is its own check's
(../desktop/apps/shell-menubar/test/menubar.py).

With a test build that fails on demand (test/app/faults.tsx: the menu bar as it ships, and a second
part), under the headless session's compositor (sway), a tiled window under the bar:

- a second part that throws each time it draws is tried five times, one line each, and left out;
  the bar is shown after it as before, with its content (that its surface was never touched is the
  unit test's: packages/react/test/part.test.mjs);
- the bar's part made to throw the same way: while it is away its surface is there with nothing in
  it, and the window under it does not move; it is whole again once it no longer throws;
- an error in a timer: one line, and the process and the bar go on.

Under our compositor, started by it, with a window maximized under the bar and one that floats:

- as it ships (dist/app.mjs), killed: it is started again and the bar is back; neither window moved
  or changed size meanwhile
  (read with each picture, every few tens of ms). The time from the kill to the bar on screen is
  in the line; its bound is wide, as a shared runner's time proves little: under a second is
  held on the test PC;
- the test build, its JavaScript thread ended: the process ends by itself, with status 1, and the
  same follows;
- as it ships, while a program records (a stand-in of the permissions service): the orange dot is in the
  screen's top right corner over a full-screen window, and not there without one, the bar having its sign
  (T110: the compositor knows the dot by the name the program gives its surface).

Our compositor's binary as for the painter's check (painter.py): KIT_COMPOSITOR, or
target/compositor/rouge-compositor; without one that half prints UNJUDGED, except on arm64 in the
workflow, where a missing one is a FAIL. Linux, in the shard's sway session:

    python3 ../desktop/apps/shell/test/program.py

Each check prints PASS or FAIL with what it saw; the exit status is the number of failures."""
import json, os, re, shutil, signal, subprocess, sys, tempfile, time

HERE = os.path.dirname(os.path.abspath(__file__))
KIT = os.path.abspath(os.path.join(HERE, "..", "..", "..", "..", "kit"))
SHELL = os.path.join(KIT, "..", "desktop", "apps", "shell")
sys.path.insert(0, os.path.join(KIT, "tests", "lib"))
sys.path.insert(0, os.path.join(KIT, "packages", "components", "test"))
from kitapp import App, CLI, NODE, find, window_rect  # noqa: E402
from checks import check, failures  # noqa: E402
from pixels import near, pixel, png_rows  # noqa: E402
from compositor import COMPOSITOR, ask, wait_for  # noqa: E402
from uses import FakeUses  # noqa: E402
from shell import log_tail, shown_surface, sway, window, window_y_once_moved  # noqa: E402

BUNDLE = os.path.join(SHELL, "dist", "app.mjs")
FAULTS = os.path.join(HERE, "app", "dist", "faults.mjs")
HEIGHT = 28
# The bar back on screen after a kill, on a loaded runner.
BACK_S = 10


def events(app, name):
    """The app's lines on standard error that are the event `name`."""
    out = []
    for line in open(app.err_path, errors="replace").read().splitlines():
        if line.startswith("{") and f'"event":"{name}"' in line:
            out.append(json.loads(line))
    return out


def with_faults():
    work = tempfile.mkdtemp(prefix="kit-shell-", dir="/tmp")
    state = os.path.join(work, "state.json")

    def say(**what):
        with open(state + ".new", "w") as f:
            json.dump(what, f)
        os.rename(state + ".new", state)

    say()
    w = window()
    bar = App(bundle=FAULTS, painter="shipped", n=14, cwd=SHELL, env={"FAULTS_STATE": state, "KIT_SYSTEM_HELPER": "/nonexistent"})
    try:
        bar.wait_sockets(30)
        shown_surface(bar)
        sway("[pid=%d]" % w.p.pid, "floating", "disable")
        placed = window_y_once_moved(w, HEIGHT)
        mark = lambda: find(bar.tree(), "menu-bar-system") is not None

        say(second=True)
        wait_for(lambda: len(events(bar, "part-failed")) >= 5, 15)
        lines = events(bar, "part-failed")
        now = bar.tree()["children"]
        check("program.a-part-that-keeps-failing-is-left-out",
              [l["next"] for l in lines] == ["mounted again in 0 ms", "mounted again in 1000 ms", "mounted again in 2000 ms", "mounted again in 4000 ms", "left out"]
              and {l["part"] for l in lines} == {"second"} and all("on purpose" in l["error"] for l in lines),
              {"lines": [[l["part"], l["failures"], l["next"]] for l in lines]})
        check("program.the-others-stay", bar.p.poll() is None and [s.get("label") for s in now] == ["menu-bar"] and "shown" in now[0].get("states", []) and mark(),
              {"alive": bar.p.poll() is None, "surfaces": [[s.get("label"), s.get("states")] for s in now], "mark": mark()})

        # The bar's own part. Away: from its second failure on, for 1, 2, then 4 s.
        say(bar=True)
        ys, empty = [], 0
        end = time.time() + 2.5
        while time.time() < end:
            ys.append(window_rect(w.p.pid)["y"])
            tree = bar.tree()
            if [c.get("label") for c in tree["children"]] == ["menu-bar"] and find(tree, "menu-bar-system") is None:
                empty += 1
            time.sleep(0.05)
        say()
        back = wait_for(mark, 8)
        y = window_rect(w.p.pid)["y"]
        check("program.an-absent-bar-keeps-its-space", placed["y"] == HEIGHT and set(ys) == {HEIGHT} and empty > 0,
              {"window_y": sorted(set(ys)), "reads": len(ys), "reads_with_an_empty_bar": empty})
        check("program.the-bar-comes-back", bool(back) and y == HEIGHT and bar.p.poll() is None, {"mark": bool(back), "window_y": y})

        say(timer=1)
        said = wait_for(lambda: events(bar, "app-error"), 5) or []
        time.sleep(0.5)
        check("program.goes-on-after-a-timers-error", len(said) == 1 and said[0].get("goesOn") is True and bar.p.poll() is None and mark()
              and not events(bar, "app-gone"), {"lines": [[l.get("origin"), l.get("goesOn")] for l in said], "alive": bar.p.poll() is None})
    finally:
        bar.stop()
        w.stop()
        if failures:
            log_tail(bar)
        shutil.rmtree(work, ignore_errors=True)


def back_on_ours(ends, bundle):
    """The program ended under our compositor: `killed`, or by its `thread` ending."""
    work = tempfile.mkdtemp(prefix="kit-shell-", dir="/tmp")
    name = "desktop"
    state = os.path.join(work, "state.json")
    env = dict(os.environ, XDG_RUNTIME_DIR=work, ROUGE_COMPOSITOR_TEST_INPUT="1", KIT_SYSTEM_HELPER="/nonexistent", FAULTS_STATE=state)
    env.setdefault("KIT_ADDON", os.path.join(KIT, "target", "addon", "kit_node_host.node"))
    env.pop("WAYLAND_DISPLAY", None)
    env.pop("NOTIFY_SOCKET", None)
    log_path = os.path.join(work, "compositor.log")
    log = open(log_path, "w")
    comp = subprocess.Popen([COMPOSITOR, "--headless", "--size", "1200x800", "--scale", "1", "--renderer", "pixman", "--socket", name, "--control",
                             "--no-shell-folders", "--wallpaper", "none", "--shell-reserving", f"{NODE} {CLI} start --app {SHELL} --bundle {bundle}"],
                            cwd=KIT, env=env, stdout=log, stderr=subprocess.STDOUT)
    ctl = os.path.join(work, name + ".control")
    ours = {"XDG_RUNTIME_DIR": work, "WAYLAND_DISPLAY": name}
    text = lambda: open(log_path, errors="replace").read()
    opened = []
    try:
        if not wait_for(lambda: os.path.exists(ctl), 15):
            check(f"program.ours.start.{ends}", False, {"log": text()[-1500:]})
            return
        started = lambda: [int(p) for p in re.findall(r"started \(pid (\d+)\)", text())]

        def is_bar_drawn():
            """Black between the bar's mark and its middle, which the desktop behind it is not."""
            row = HEIGHT // 2
            return near(pixel(png_rows(ask(ctl, {"cmd": "picture"})["png"], row + 1), 200, row), (0, 0, 0), 8)

        def places():
            return {x["id"]: [x["x"], x["y"], x["width"], x["height"], x["maximized"]] for x in ask(ctl, {"cmd": "windows"})["windows"] if x["mapped"]}

        shown = wait_for(is_bar_drawn, 30)
        # Two windows; the first maximized by a double press on its title bar.
        opened.append(window(ours))
        first = wait_for(lambda: next(iter(places().items()), None), 10)
        id, (x, y, wide, _, _) = first
        for at in (y + 10, y - 10):
            for _ in range(2):
                ask(ctl, {"cmd": "test_click", "x": x + wide // 2, "y": at})
            if wait_for(lambda: places()[id][4], 1.5):
                break
        # The second as the person opens one, with a token for a press (T511): in front of the first,
        # which else covers it whole, and a covered window draws no first frame.
        opened.append(window({**ours, "XDG_ACTIVATION_TOKEN": ask(ctl, {"cmd": "test_token"})["token"]}))
        wait_for(lambda: len(places()) == 2, 10)
        time.sleep(0.5)
        before = places()
        if not (shown and before[id][4] and before[id][1] >= HEIGHT and len(before) == 2):
            check(f"program.ours.start.{ends}", False, {"bar_drawn": shown, "windows": before, "log": text()[-1500:]})
            return

        t0 = time.monotonic()
        if ends == "killed":
            os.kill(started()[-1], signal.SIGKILL)
        else:
            with open(state, "w") as f:
                f.write('{"exit": 1}')
        seen, gone_ms, back_ms, reads = [], None, None, 0
        while back_ms is None and time.monotonic() - t0 < BACK_S:
            now = places()
            if now != before and now not in seen:
                seen.append(now)
            drawn, at = is_bar_drawn(), round((time.monotonic() - t0) * 1000)
            reads += 1
            if gone_ms is None and not drawn:
                gone_ms = at
            elif gone_ms is not None and drawn:
                back_ms = at
            time.sleep(0.01)
        time.sleep(0.5)
        after = places()
        # The compositor's line for the end: the status, and the last thing the program said.
        why = next((l[l.index("ended ("):] for l in text().splitlines() if "ended (" in l), "")
        says = ["signal: 9"] if ends == "killed" else ["exit status: 1", "the app's JavaScript thread has stopped"]
        check(f"program.back-and-no-window-moved.{ends}", back_ms is not None and len(started()) == 2 and all(s in why for s in says) and not seen and after == before,
              {"why": why[:200], "gone_ms": gone_ms, "back_ms": back_ms, "reads": reads, "starts": len(started()), "windows": before, "seen_elsewhere": seen[:3], "after": after if after != before else "the same"})
    finally:
        for w in opened:
            w.stop()
        comp.send_signal(signal.SIGTERM)
        try:
            comp.wait(10)
        except subprocess.TimeoutExpired:
            comp.kill()
        log.close()
        saved = os.path.join(KIT, "tests", "results", "desktop-program")
        os.makedirs(saved, exist_ok=True)
        shutil.copy(log_path, os.path.join(saved, f"compositor-{ends}.log"))
        shutil.rmtree(work, ignore_errors=True)


def recording_dot():
    """The microphone's dot, from the program as it ships to the compositor's screen (T110)."""
    work = tempfile.mkdtemp(prefix="kit-shell-", dir="/tmp")
    name, width = "desktop", 1200
    env = dict(os.environ, XDG_RUNTIME_DIR=work, KIT_SYSTEM_HELPER="/nonexistent")
    env.setdefault("KIT_ADDON", os.path.join(KIT, "target", "addon", "kit_node_host.node"))
    env.pop("WAYLAND_DISPLAY", None)
    env.pop("NOTIFY_SOCKET", None)
    uses = FakeUses(work)
    uses.tell([{"word": "microphone", "state": "open", "name": "recorder", "since": 5}])
    log_path = os.path.join(work, "compositor.log")
    log = open(log_path, "w")
    comp = subprocess.Popen([COMPOSITOR, "--headless", "--size", f"{width}x800", "--scale", "1", "--renderer", "pixman", "--socket", name, "--control",
                             "--no-shell-folders", "--wallpaper", "none", "--shell-reserving", f"{NODE} {CLI} start --app {SHELL} --bundle {BUNDLE}"],
                            cwd=KIT, env=env, stdout=log, stderr=subprocess.STDOUT)
    ctl = os.path.join(work, name + ".control")
    probe = os.path.join(os.path.dirname(COMPOSITOR), "probe-client")
    if not os.path.exists(probe):
        probe = os.path.join(os.path.dirname(COMPOSITOR), "examples", "probe-client")
    app = None

    def orange(x0, y0, x1, y1):
        rows = png_rows(ask(ctl, {"cmd": "picture"})["png"])
        return sum(near(pixel(rows, x, y), (249, 115, 22), 30) for y in range(y0, y1) for x in range(x0, x1))

    # The corner's 20 points, and the bar where its sign is, left of the clock.
    dot = lambda: orange(width - 20, 0, width, 20)

    def say(line):
        app.stdin.write(line + "\n")
        app.stdin.flush()
        return app.stdout.readline()

    try:
        sign = wait_for(lambda: os.path.exists(ctl) and orange(width // 2, 0, width - 20, HEIGHT) > 100, 60, 0.3)
        time.sleep(1)
        before = dot()
        app = subprocess.Popen([probe], stdin=subprocess.PIPE, stdout=subprocess.PIPE, text=True, env=dict(env, WAYLAND_DISPLAY=name))
        say("toplevel 300 200 1e1e1e")
        say("frame 500")
        say("fullscreen on")
        say("frame 500")
        full = wait_for(lambda: orange(width // 2, 0, width - 20, HEIGHT) == 0 and dot() > 20, 10, 0.2)
        in_full = [dot(), orange(width // 2, 0, width - 20, HEIGHT)]
        say("fullscreen off")
        say("frame 500")
        over = wait_for(lambda: dot() == 0 and orange(width // 2, 0, width - 20, HEIGHT) > 100, 10, 0.2)
        check("program.the-recording-dot-only-over-a-full-screen-window", bool(sign) and before == 0 and bool(full) and bool(over),
              {"sign in the bar": bool(sign), "orange in the corner before": before, "over a full screen (corner, bar)": in_full, "after it": [dot(), bool(over)]})
    finally:
        if app:
            app.kill()
            app.wait()
        comp.send_signal(signal.SIGTERM)
        try:
            comp.wait(10)
        except subprocess.TimeoutExpired:
            comp.kill()
        log.close()
        uses.stop()
        saved = os.path.join(KIT, "tests", "results", "desktop-program")
        os.makedirs(saved, exist_ok=True)
        shutil.copy(log_path, os.path.join(saved, "compositor-recording-dot.log"))
        shutil.rmtree(work, ignore_errors=True)


def main():
    for bundle in (BUNDLE, FAULTS):
        if not os.path.exists(bundle):
            check("program.app", False, f"no bundle at {os.path.relpath(bundle, KIT)} (behaviour.sh builds it)")
            return len(failures)
    with_faults()
    if os.access(COMPOSITOR, os.X_OK):
        back_on_ours("killed", BUNDLE)
        back_on_ours("thread", FAULTS)
        recording_dot()
    elif os.path.exists(os.path.join(KIT, "target", "compositor", "required")):
        check("program.ours.compositor", False, f"no compositor at {os.path.relpath(COMPOSITOR, KIT)}, and this run must have one (arm64 in the workflow)")
    else:
        print(f"UNJUDGED program.ours: SKIPPED, no compositor at {os.path.relpath(COMPOSITOR, KIT)} (KIT_COMPOSITOR; the kit workflow builds it with every run of kit's jobs, T437)", flush=True)
    print(f"{len(failures)} failures", flush=True)
    return len(failures)


if __name__ == "__main__":
    sys.exit(main())
