#!/usr/bin/env python3
"""The desktop's one program (T809; docs/proposals/desktop-program.md): what happens to the others,
and to the windows, when something in it fails. What the menu bar shows is its own check's
(apps/shell-menubar/test/menubar.py).

With a test build that fails on demand (test/app/faults.tsx: the menu bar as it ships, and a second
part), under the headless session's compositor (sway), a tiled window under the bar:

- a second part that throws each time it draws is tried five times, one line each, and left out;
  the bar is shown after it as before, with its content (that its surface was never touched is the
  unit test's: packages/react/test/part.test.mjs);
- the bar's part made to throw the same way: while it is away its surface is there with nothing in
  it, and the window under it does not move; it is whole again once it no longer throws;
- an error in a timer: one line, and the process and the bar go on.

As it ships (dist/app.mjs), under our compositor, started by it, with a window maximized under the
bar and one that floats:

- killed, it is started again and the bar is back; neither window moved or changed size meanwhile
  (read every 10 ms). The time from the kill to the bar on screen is in the line; its bound is
  wide, as a shared runner's time proves little: under a second is held on the test PC.

Our compositor's binary as for the painter's check (painter.py): KIT_COMPOSITOR, or
target/compositor/rouge-compositor; without one that half prints UNJUDGED, except on arm64 in the
workflow, where a missing one is a FAIL. Linux, in the shard's sway session:

    python3 apps/shell/test/program.py

Each check prints PASS or FAIL with what it saw; the exit status is the number of failures."""
import json, os, re, shutil, signal, subprocess, sys, tempfile, time

HERE = os.path.dirname(os.path.abspath(__file__))
KIT = os.path.abspath(os.path.join(HERE, "..", "..", ".."))
SHELL = os.path.join(KIT, "apps", "shell")
sys.path.insert(0, os.path.join(KIT, "tests", "lib"))
sys.path.insert(0, os.path.join(KIT, "packages", "components", "test"))
from kitapp import App, CLI, NODE, find, window_rect  # noqa: E402
from behaviour import check, failures  # noqa: E402
from painter import COMPOSITOR, ask, near, pixel, png_rows, wait_for  # noqa: E402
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
            children = bar.tree()["children"]
            if [c.get("label") for c in children] == ["menu-bar"] and not children[0].get("children"):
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


def killed_on_ours():
    work = tempfile.mkdtemp(prefix="kit-shell-", dir="/tmp")
    name = "desktop"
    env = dict(os.environ, XDG_RUNTIME_DIR=work, ROUGE_COMPOSITOR_TEST_INPUT="1", KIT_SYSTEM_HELPER="/nonexistent")
    env.setdefault("KIT_ADDON", os.path.join(KIT, "target", "addon", "kit_node_host.node"))
    env.pop("WAYLAND_DISPLAY", None)
    env.pop("NOTIFY_SOCKET", None)
    log_path = os.path.join(work, "compositor.log")
    log = open(log_path, "w")
    comp = subprocess.Popen([COMPOSITOR, "--headless", "--size", "1200x800", "--scale", "1", "--renderer", "pixman", "--socket", name, "--control",
                             "--no-shell-folders", "--shell-reserving", f"{NODE} {CLI} start --app {SHELL} --bundle {BUNDLE}"],
                            cwd=KIT, env=env, stdout=log, stderr=subprocess.STDOUT)
    ctl = os.path.join(work, name + ".control")
    ours = {"XDG_RUNTIME_DIR": work, "WAYLAND_DISPLAY": name}
    text = lambda: open(log_path, errors="replace").read()
    opened = []
    try:
        if not wait_for(lambda: os.path.exists(ctl), 15):
            check("program.ours.start", False, {"log": text()[-1500:]})
            return
        started = lambda: [int(p) for p in re.findall(r"started \(pid (\d+)\)", text())]

        def is_bar_drawn():
            """Black between the bar's mark and its middle, which the desktop behind it is not."""
            return near(pixel(png_rows(ask(ctl, {"cmd": "picture"})["png"]), 200, HEIGHT // 2)[:3], (0, 0, 0), 8)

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
        opened.append(window(ours))
        wait_for(lambda: len(places()) == 2, 10)
        time.sleep(0.5)
        before = places()
        if not (shown and before[id][4] and before[id][1] >= HEIGHT and len(before) == 2):
            check("program.ours.start", False, {"bar_drawn": shown, "windows": before, "log": text()[-1500:]})
            return

        pid = started()[-1]
        t0 = time.monotonic()
        os.kill(pid, signal.SIGKILL)
        seen, gone, back_ms = [], False, None
        while time.monotonic() - t0 < BACK_S:
            now = places()
            if now != before and now not in seen:
                seen.append(now)
            if len(started()) > 1:
                drawn = is_bar_drawn()
                if drawn:
                    back_ms = round((time.monotonic() - t0) * 1000)
                    break
            else:
                gone = gone or not is_bar_drawn()
            time.sleep(0.01)
        time.sleep(0.5)
        after = places()
        check("program.killed-is-back-and-no-window-moved", back_ms is not None and gone and not seen and after == before,
              {"back_ms": back_ms, "seen_gone": gone, "windows": before, "seen_elsewhere": seen[:3], "after": after if after != before else "the same"})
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
        shutil.copy(log_path, os.path.join(saved, "compositor.log"))
        shutil.rmtree(work, ignore_errors=True)


def main():
    for bundle in (BUNDLE, FAULTS):
        if not os.path.exists(bundle):
            check("program.app", False, f"no bundle at {os.path.relpath(bundle, KIT)} (behaviour.sh builds it)")
            return len(failures)
    with_faults()
    if os.access(COMPOSITOR, os.X_OK):
        killed_on_ours()
    elif os.path.exists(os.path.join(KIT, "target", "compositor", "required")):
        check("program.ours.compositor", False, f"no compositor at {os.path.relpath(COMPOSITOR, KIT)}, and this run must have one (arm64 in the workflow)")
    else:
        print(f"UNJUDGED program.ours: SKIPPED, no compositor at {os.path.relpath(COMPOSITOR, KIT)} (KIT_COMPOSITOR; the kit workflow builds it with every run of kit's jobs, T437)", flush=True)
    print(f"{len(failures)} failures", flush=True)
    return len(failures)


if __name__ == "__main__":
    sys.exit(main())
