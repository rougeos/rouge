#!/usr/bin/env python3
"""A window that stays and a quit that asks, on macOS (T858; the Linux checks are lifetime.py's
`stays` and `work`).

The app of test/app/lifetime.tsx, which here ends with its window, started with `isClosable` and
`isMinimizable` false, in a real window with its title bar hidden (its three buttons lie over the
content, and the inspect interface says where). Input is posted through the system (CGEvent,
../tools/tasks/test/macpointer.swift):

- `os.mac.window-stays.buttons`: from the first frame, the close and minimize buttons take no
  press and the zoom button does; once the app says the window may go, all three do.
- `os.mac.window-stays.press`: a press on each of the two leaves the window on screen and the app
  told nothing; once it may go, a press on close ends the app, with 0 and `closing` `closed`.
- `os.mac.quit-asks`: a Quit as the Dock's reaches the app with work under way, which goes on, its
  window on screen; once its work is over the next one ends it, with 0 and `closing` `quit`.

macOS only, with a display and a session that takes posted input (the workflow's macOS runner).

    KIT_ADDON=… python3 packages/components/test/window_controls_mac.py   # after building the bundle

Exit status: 1 with a failure, 2 when a check could not be judged, else 0."""
import json, os, subprocess, sys, tempfile, time

HERE = os.path.dirname(os.path.abspath(__file__))
KIT = os.path.abspath(os.path.join(HERE, "..", "..", ".."))
sys.path.insert(0, os.path.join(KIT, "tests", "lib"))
sys.path.append(os.path.join(KIT, "tests", "conformance"))
from verdicts import check, failures, not_judged, unjudged  # noqa: E402
from kitapp import inspect_path, line_call  # noqa: E402

CLI = os.path.join(KIT, "packages", "cli", "node", "cli.mjs")
NODE = os.environ.get("KIT_NODE", "node")
BUNDLE = os.path.join(HERE, "app", "dist", "lifetime.mjs")
POINTER_SRC = os.path.join(KIT, "..", "tools", "tasks", "test", "macpointer.swift")
# How long the window is watched after a press that must do nothing.
STAYS_S = 1.0


def wait_for(f, timeout, step=0.02):
    end = time.time() + timeout
    while time.time() < end:
        v = f()
        if v:
            return v
        time.sleep(step)
    return None


def quit_asks(work, pointer):
    inspect, sock = (inspect_path(os.path.relpath(os.path.join(work, n), KIT)) for n in ("qi.sock", "qa.sock"))
    err_path, out_path = os.path.join(work, "quit.err"), os.path.join(work, "quit.jsonl")
    env = dict(os.environ, KIT_INSPECT=inspect, LIFETIME_SOCK=sock, LIFETIME_OUT=out_path)
    app = subprocess.Popen([NODE, CLI, "start", "--bundle", BUNDLE, "--size", "400x300"], cwd=KIT, env=env,
                           stdout=subprocess.DEVNULL, stderr=open(err_path, "w"))
    noted = lambda what: sum(f'"{what}"' in l for l in open(out_path)) if os.path.exists(out_path) else 0
    sent = lambda: subprocess.run([pointer, "quit", str(app.pid)], capture_output=True, text=True, timeout=30).stdout.strip()
    try:
        ready = lambda: '"first-frame"' in open(err_path, errors="replace").read() and os.path.exists(os.path.join(KIT, sock))
        wait_for(lambda: ready() or app.poll() is not None, 30, 0.05)
        line_call(sock, {"cmd": "work"}, 10)
        seen = {"sent": sent()}
        wait_for(lambda: noted("quit-request") or app.poll() is not None, 5)
        time.sleep(STAYS_S)
        on_screen = subprocess.run([pointer, "win", str(app.pid)], capture_output=True, timeout=30).returncode == 0
        seen.update(asked=noted("quit-request"), alive=app.poll() is None, on_screen=on_screen, closing=noted("closing"))
        ok = seen == {"sent": "true", "asked": 1, "alive": True, "on_screen": True, "closing": 0}
        if app.poll() is None:
            line_call(sock, {"cmd": "done"}, 10)
            seen["then_sent"] = sent()
            try:
                seen["status"] = app.wait(5)
            except subprocess.TimeoutExpired:
                seen["status"] = None
            ok = ok and seen["status"] == 0 and noted("closing") == 1 and '"quit"' in open(out_path).read()
        check("os.mac.quit-asks", ok, seen if ok else {**seen, "log": open(err_path, errors="replace").read()[-1000:]})
    finally:
        app.kill()
        app.wait(5)


def judge(work, pointer):
    # Relative to KIT, the app's folder too: macOS holds a socket's path to 104 bytes.
    inspect, sock = (inspect_path(os.path.relpath(os.path.join(work, n), KIT)) for n in ("i.sock", "a.sock"))
    err_path, out_path = os.path.join(work, "app.err"), os.path.join(work, "out.jsonl")
    env = dict(os.environ, KIT_INSPECT=inspect, LIFETIME_SOCK=sock, LIFETIME_OUT=out_path, LIFETIME_STAYS="1")
    app = subprocess.Popen([NODE, CLI, "start", "--bundle", BUNDLE, "--size", "400x300", "--title-bar", "hidden"],
                           cwd=KIT, env=env, stdout=subprocess.DEVNULL, stderr=open(err_path, "w"))
    run = lambda *a: subprocess.run([pointer, *map(str, a)], capture_output=True, text=True, timeout=30)

    def window():
        r = line_call(inspect, {"op": "window"}, 30)
        if "error" in r:
            raise RuntimeError(f"window: {r['error']}")
        return r["ok"]

    def closings():
        return [json.loads(l)["reason"] for l in open(out_path) if '"closing"' in l]

    def press(nth):
        """A press on the window's nth button from the left; why not, when it can not be made."""
        frame = run("win", app.pid)
        lights = sorted(window()["controls"])
        if frame.returncode != 0 or len(lights) != 3:
            return {"window": frame.stdout.strip() or "not on screen", "buttons": lights}
        x, y = (float(v) for v in frame.stdout.split()[:2])
        x, y = x + lights[nth][0] + lights[nth][2] / 2, y + lights[nth][1] + lights[nth][3] / 2
        top = run("top", x, y).stdout.strip()
        if top != str(app.pid):
            return {"at": [x, y], "pid there": top, "ours": app.pid}
        run("click", x, y)
        return None

    try:
        ready = lambda: '"first-frame"' in open(err_path, errors="replace").read() and all(os.path.exists(os.path.join(KIT, s)) for s in (inspect, sock))
        if not wait_for(lambda: ready() or app.poll() is not None, 30, 0.05) or app.poll() is not None:
            check("os.mac.window-stays.buttons", False, {"status": app.poll(), "log": open(err_path, errors="replace").read()[-1500:]})
            return
        first = window()
        time.sleep(0.5)
        stopped, seen = None, {}
        for nth, name in enumerate(("close", "minimize")):
            stopped = stopped or press(nth)
            time.sleep(STAYS_S)
            seen[name] = {"alive": app.poll() is None, "on_screen": run("win", app.pid).returncode == 0, "closing": closings()}
        stayed = all(v == {"alive": True, "on_screen": True, "closing": []} for v in seen.values())
        if app.poll() is not None:
            check("os.mac.window-stays.press", False, seen)
            return
        line_call(sock, {"cmd": "free"}, 10)
        wait_for(lambda: window()["closable"], 5)
        then = window()
        check("os.mac.window-stays.buttons", first["buttons"] == [False, False, True] and then["buttons"] == [True, True, True],
              {"at_first": first["buttons"], "freed": then["buttons"], "closable": [first["closable"], then["closable"]]})
        if not stayed:
            check("os.mac.window-stays.press", False, seen)
            return
        stopped = stopped or press(0)
        try:
            code = app.wait(5)
        except subprocess.TimeoutExpired:
            code = None
        if stopped or code is None:
            # The close button takes presses by now (`buttons` judges that): the press never came.
            not_judged("os.mac.window-stays.press", "no press reached the window", {"stopped": stopped, **seen})
            return
        check("os.mac.window-stays.press", code == 0 and closings() == ["closed"], {**seen, "freed": {"status": code, "closing": closings()}})
    finally:
        app.terminate()
        try:
            app.wait(5)
        except subprocess.TimeoutExpired:
            app.kill()


def main():
    if sys.platform != "darwin":
        print("UNJUDGED os.mac.window-stays: SKIPPED, macOS only", flush=True)
        return 0
    os.chdir(KIT)
    os.makedirs(os.path.join(KIT, "build"), exist_ok=True)
    with tempfile.TemporaryDirectory(prefix="ws-", dir=os.path.join(KIT, "build")) as work:
        pointer = os.path.join(work, "macpointer")
        built = subprocess.run(["swiftc", "-O", "-o", pointer, POINTER_SRC], capture_output=True, text=True)
        if built.returncode != 0:
            check("os.mac.window-stays.helper", False, {"swiftc": built.returncode, "error": built.stderr[-1500:]})
            return 1
        judge(work, pointer)
        quit_asks(work, pointer)
    return 1 if failures else 2 if unjudged else 0


if __name__ == "__main__":
    sys.exit(main())
