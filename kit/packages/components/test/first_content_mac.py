#!/usr/bin/env python3
"""A window's first frame on screen holds its content, on macOS (T590; the Linux check is
first_content.py, the design docs/proposals/first-content.md).

The fixture (app/firstContent.tsx) with its JavaScript thread kept busy 1.5 s before its first
render (FIRST_CONTENT_BLOCK_MS), as a start that is slow to its first commit. The window must not
come on screen before the frame of that commit:

- `os.mac.first-content.first-shown-holds-content`: the window is first seen on screen (the
  window server's list, looked at every 2 ms by `macpointer watch`) no earlier than the frame of
  the app's first commit was presented (the app's `first-frame` line, wall-clock ms), give or take
  `ROOM_MS`. FAIL without the renderer's hold, where the window is on screen with nothing in it
  about 1.5 s before.

macOS only, with a display (the workflow's macOS runner). The window server's list needs no
permission for a window's owner and frame.

    KIT_ADDON=… python3 packages/components/test/first_content_mac.py   # after building the bundle

Exit status: 1 with a failure, 2 when it could not be judged, else 0."""
import json, os, re, subprocess, sys, tempfile, time

HERE = os.path.dirname(os.path.abspath(__file__))
KIT = os.path.abspath(os.path.join(HERE, "..", "..", ".."))
sys.path.insert(0, os.path.join(KIT, "tests", "conformance"))
from verdicts import check, failures, not_judged  # noqa: E402

CLI = os.path.join(KIT, "packages", "cli", "node", "cli.mjs")
NODE = os.environ.get("KIT_NODE", "node")
BUNDLE = os.path.join(HERE, "app", "dist", "firstContent.mjs")
POINTER_SRC = os.path.join(KIT, "..", "tools", "tasks", "test", "macpointer.swift")
# How long the first render is kept back: the window would stand empty that long without the hold.
BLOCK_MS = 1500
# The window server takes the window and its first frame in one transaction; the app hears of the
# frame when it was presented, a refresh or two later. The room either way, well under BLOCK_MS.
ROOM_MS = 100


def first_frame(err_path):
    try:
        for line in open(err_path, errors="replace"):
            m = re.search(r'\{"event":"first-frame"[^{}]*\}', line)
            if m:
                return json.loads(m.group(0))
    except OSError:
        pass
    return None


def main():
    if sys.platform != "darwin":
        print("UNJUDGED os.mac.first-content: SKIPPED, macOS only", flush=True)
        return 0
    with tempfile.TemporaryDirectory(prefix="kit-fc-", dir=os.path.join(KIT, "build") if os.path.isdir(os.path.join(KIT, "build")) else None) as work:
        pointer = os.path.join(work, "macpointer")
        built = subprocess.run(["swiftc", "-O", "-o", pointer, POINTER_SRC], capture_output=True, text=True)
        if built.returncode != 0:
            check("os.mac.first-content.helper", False, {"swiftc": built.returncode, "error": built.stderr[-1500:]})
            return 1
        err_path = os.path.join(work, "app.err")
        out_path = os.path.join(work, "out.jsonl")
        env = dict(os.environ, FIRST_CONTENT_BLOCK_MS=str(BLOCK_MS), FIRST_CONTENT_OUT=out_path)
        started = time.time() * 1000
        app = subprocess.Popen([NODE, CLI, "start", "--bundle", BUNDLE, "--size", "400x300"],
                               cwd=KIT, env=env, stdout=subprocess.DEVNULL, stderr=open(err_path, "w"))
        try:
            watch = subprocess.run([pointer, "watch", str(app.pid), "15000"], capture_output=True, text=True, timeout=30)
            end = time.time() + 15
            while time.time() < end and first_frame(err_path) is None and app.poll() is None:
                time.sleep(0.05)
            ff = first_frame(err_path)
            seen = watch.stdout.split() if watch.returncode == 0 else []
            on_screen = float(seen[0]) if seen else None
            block = [json.loads(l) for l in open(out_path, errors="replace") if '"block"' in l] if os.path.exists(out_path) else []
            facts = {"on_screen_ms": round(on_screen - started) if on_screen else None,
                     "first_frame_ms": round(ff["ms"] - started) if ff else None,
                     "frame": seen[1:5], "blocked": bool(block), "status": app.poll(),
                     "log": open(err_path, errors="replace").read()[-600:] if ff is None else None}
            if ff is None or not block:
                not_judged("os.mac.first-content.first-shown-holds-content", "the app drew no first frame, or its first render was not kept back", facts)
                return 2
            if on_screen is None:
                not_judged("os.mac.first-content.first-shown-holds-content", "the window server never listed the window on screen", facts)
                return 2
            facts["shown_before_its_frame_ms"] = round(ff["ms"] - on_screen)
            check("os.mac.first-content.first-shown-holds-content", on_screen >= ff["ms"] - ROOM_MS, facts)
            print(f"MEASURE os.mac.first-content.launch-to-on-screen: {on_screen - started:.0f} ms, to its first frame {ff['ms'] - started:.0f} ms", flush=True)
        finally:
            app.terminate()
            try:
                app.wait(5)
            except subprocess.TimeoutExpired:
                app.kill()
    return 1 if failures else 0


if __name__ == "__main__":
    sys.exit(main())
