"""What the menu bar's taller surface costs our compositor (T555): a measure, not a check.

The bar's surface is 126 points tall since the overlay's pill grows out of its middle, its 28 of
bar and 98 under it that are clear while nothing is out. This starts our compositor headless at the
laptop's size (2560 by 1600 pixels at 1.75), the bar as the session starts it (its piece file,
written by `kit-react shell-piece`), and one window, which it moves under the bar's clear part by a
modifier drag, back and forth, for a few hundred frames. It reads the compositor's frame log (the
time each frame took to draw, and the pixels it damaged) and, after, a few hundred frames drawn in
full (`bench`). The same with the bar 28 tall (as it was before T555), and 126 tall drawn whole
(as it was before T573, which has it declare the part it draws: the bar and the middle's largest
box). On each renderer (pixman, the CPU painter; gles, on llvmpipe in the container).

Linux, from kit/, after behaviour.sh's builds (the native module) and the compositor's (its binary
and its examples):

    python3 apps/shell-menubar/test/frame_cost.py --compositor DIR   # DIR: the compositor's target
                                                                     # folder (checked or release)

It prints one line a case, and a summary in JSON."""
import argparse, json, os, shutil, signal, socket, statistics, subprocess, sys, tempfile, time

HERE = os.path.dirname(os.path.abspath(__file__))
KIT = os.path.abspath(os.path.join(HERE, "..", "..", ".."))
BAR = os.path.join(KIT, "apps", "shell-menubar")
CLI = os.path.join(KIT, "packages", "cli", "node", "cli.mjs")
SIZE, SCALE = (2560, 1600), 1.75
POINTS = (round(SIZE[0] / SCALE), round(SIZE[1] / SCALE))
# The bar as `main` has it: its whole surface is the bar, 28 tall, and takes every press.
MAIN_28 = """import { render, ShellSurface } from "@rouge-kit/react";
import { BAR_HEIGHT, TopBar } from "./topBar.tsx";

render(
  <ShellSurface name="menu-bar" level="aboveWindows" edge="top" isSpaceReserved thickness={BAR_HEIGHT} keyboard="never">
    <TopBar />
  </ShellSurface>,
);
"""

# The bar 126 tall, drawn whole: as it was before it declared what it draws (T573).
MAIN_126_WHOLE = """import { render, ShellSurface } from "@rouge-kit/react";
import { BarCenter } from "./barCenter.tsx";
import { BAR_SURFACE_HEIGHT } from "./overlay.ts";
import { BAR_HEIGHT, TopBar } from "./topBar.tsx";

render(
  <ShellSurface name="menu-bar" level="aboveWindows" edge="top" isSpaceReserved thickness={BAR_SURFACE_HEIGHT}
    reservedThickness={BAR_HEIGHT} keyboard="never" pointer="regions">
    <TopBar />
    <BarCenter screenWidth={%d} onOverlayShow={() => {}} />
  </ShellSurface>,
);
""" % POINTS[0]


def ask(path, req, timeout=60):
    s = socket.socket(socket.AF_UNIX)
    s.settimeout(timeout)
    s.connect(path)
    s.sendall((json.dumps(req) + "\n").encode())
    data = b""
    while not data.endswith(b"\n"):
        chunk = s.recv(1 << 20)
        if not chunk:
            break
        data += chunk
    s.close()
    return json.loads(data)


def wait_for(pred, timeout=20.0, step=0.1):
    end = time.monotonic() + timeout
    while True:
        v = pred()
        if v or time.monotonic() > end:
            return v
        time.sleep(step)


def build(entry, out):
    subprocess.run(["node", CLI, "build", "--entry", entry, "--out", out, "--css", "src/app.css"], cwd=BAR, check=True,
                   stdout=subprocess.DEVNULL)


def piece(work, bundle):
    """The bar's piece file, as the image writes it, naming `bundle` (relative to the bar's folder)."""
    launcher = os.path.join(work, "bin", "kit-react")
    os.makedirs(os.path.dirname(launcher), exist_ok=True)
    addon = os.environ.get("KIT_ADDON", "")
    with open(launcher, "w") as f:
        f.write("#!/bin/sh\n" + (f"export KIT_ADDON={addon}\n" if addon else "") + f'exec {shutil.which("node") or "node"} {CLI} "$@"\n')
    os.chmod(launcher, 0o755)
    folder = os.path.join(work, "shell.d")
    os.makedirs(folder, exist_ok=True)
    subprocess.run(["node", CLI, "shell-piece", "--name", "menu-bar", "--installed", BAR, "--bundle", bundle,
                    "--launcher", launcher, "--order", "10", "--reserves", "--out", os.path.join(folder, "menu-bar.shell")],
                   cwd=BAR, check=True)
    return folder


def stats(xs):
    xs = sorted(xs)
    return {"n": len(xs), "median": round(statistics.median(xs), 3), "p95": round(xs[int(len(xs) * 0.95) - 1], 3),
            "worst": round(xs[-1], 3)} if xs else {"n": 0}


def measure(target, renderer, height, bundle, work, label):
    rt = os.path.join(work, f"{renderer}-{label}")
    os.makedirs(rt, mode=0o700)
    folder = piece(rt, bundle)
    name = "wayland-cost"
    env = dict(os.environ, XDG_RUNTIME_DIR=rt, ROUGE_COMPOSITOR_TEST_INPUT="1")
    for k in ("WAYLAND_DISPLAY", "NOTIFY_SOCKET", "SWAYSOCK"):
        env.pop(k, None)
    log = open(os.path.join(rt, "compositor.log"), "w")
    comp = subprocess.Popen([os.path.join(target, "rouge-compositor"), "--headless", "--size", f"{SIZE[0]}x{SIZE[1]}",
                             "--scale", str(SCALE), "--renderer", renderer, "--socket", name, "--control",
                             "--shell-folders", folder], env=env, stdout=log, stderr=subprocess.STDOUT)
    ctl = os.path.join(rt, name + ".control")
    probe = None
    try:
        wait_for(lambda: os.path.exists(ctl))
        # The bar shown and its space reserved: a window is placed under it.
        wait_for(lambda: "the usable area is now" in open(os.path.join(rt, "compositor.log"), errors="replace").read(), 30)
        time.sleep(2.0)
        probe = subprocess.Popen([os.path.join(target, "examples", "probe-client")], env=dict(env, WAYLAND_DISPLAY=name),
                                 stdin=subprocess.PIPE, stdout=subprocess.PIPE, text=True, bufsize=1)
        probe.stdin.write("toplevel 900 500 3355aa\n")
        probe.stdin.flush()
        probe.stdout.readline()
        w = wait_for(lambda: next((x for x in ask(ctl, {"cmd": "windows"})["windows"] if x.get("mapped")), None), 10)
        # Held with the window modifiers, the window is dragged by its middle: up, so that its top is
        # 40 points under the screen's top (under the bar's clear part), then back and forth.
        cx, cy = w["x"] + w["width"] // 2, w["y"] + w["height"] // 2
        ask(ctl, {"cmd": "test_key", "code": 29, "state": "press"})
        ask(ctl, {"cmd": "test_key", "code": 125, "state": "press"})
        ask(ctl, {"cmd": "test_button", "x": cx, "y": cy, "state": "press"})
        y = cy - (w["y"] - 40)
        ask(ctl, {"cmd": "test_motion", "x": cx, "y": y})
        time.sleep(0.5)
        f0 = ask(ctl, {"cmd": "frames"})["frames"]
        seen, d0, n0 = {}, f0["damaged_px"], f0["drawn"]
        base = f0["recent"][-1][0] if f0["recent"] else -1.0
        x, step = cx, 8
        end = time.monotonic() + 30
        while len(seen) < 400 and time.monotonic() < end:
            for _ in range(20):
                x += step
                if abs(x - cx) > 300:
                    step = -step
                ask(ctl, {"cmd": "test_motion", "x": x, "y": y})
                time.sleep(0.012)
            for at, us in ask(ctl, {"cmd": "frames"})["frames"]["recent"]:
                if at > base:
                    seen[at] = us / 1000.0
        f1 = ask(ctl, {"cmd": "frames"})["frames"]
        drawn_set = next((l.get("drawn") for l in ask(ctl, {"cmd": "layers"}).get("layers", []) if l.get("namespace", "").endswith("menu-bar")), None)
        ask(ctl, {"cmd": "test_button", "x": x, "y": y, "state": "release"})
        ask(ctl, {"cmd": "test_key", "code": 125, "state": "release"})
        ask(ctl, {"cmd": "test_key", "code": 29, "state": "release"})
        moved = list(seen.values())
        drawn = f1["drawn"] - n0
        damaged = (f1["damaged_px"] - d0) / drawn if drawn else None
        time.sleep(0.3)
        ask(ctl, {"cmd": "bench", "frames": 20})
        full = ask(ctl, {"cmd": "bench", "frames": 300}, timeout=300)["ms"]
        # Its buffer's size, worked out (the renderer's own rounding of 1.75 may differ by a row).
        rows = int(height * SCALE + 0.5)
        surface = {"points": [POINTS[0], height], "pixels": [SIZE[0], rows], "bytes_a_buffer": SIZE[0] * rows * 4}
        r = {"renderer": renderer, "bar": label, "declared": drawn_set, "moving": stats(moved), "damaged_px_a_frame": damaged and round(damaged),
             "full": stats(full), "surface": surface}
        print(json.dumps(r), flush=True)
        return r
    finally:
        if probe:
            probe.kill()
            probe.wait()
        comp.send_signal(signal.SIGTERM)
        try:
            comp.wait(10)
        except subprocess.TimeoutExpired:
            comp.kill()
        log.close()


def main():
    a = argparse.ArgumentParser()
    a.add_argument("--compositor", required=True)
    target = os.path.abspath(a.parse_args().compositor)
    work = tempfile.mkdtemp(prefix="bar-cost-")
    entries = {"mainMeasure28.tsx": MAIN_28, "mainMeasure126.tsx": MAIN_126_WHOLE}
    try:
        build("src/main.tsx", "dist/app126.mjs")
        for name, text in entries.items():
            with open(os.path.join(BAR, "src", name), "w") as f:
                f.write(text)
        build("src/mainMeasure28.tsx", "dist/app28.mjs")
        build("src/mainMeasure126.tsx", "dist/app126whole.mjs")
        out = []
        for renderer in ("pixman", "gles"):
            for height, bundle, label in ((28, "dist/app28.mjs", "28"), (126, "dist/app126whole.mjs", "126-whole"),
                                          (126, "dist/app126.mjs", "126-drawn")):
                out.append(measure(target, renderer, height, bundle, work, label))
        print("SUMMARY " + json.dumps([{k: r[k] for k in ("renderer", "bar", "declared")} | {"moving_median": r["moving"].get("median"),
                                        "moving_worst": r["moving"].get("worst"), "moving_n": r["moving"]["n"],
                                        "full_median": r["full"].get("median"), "full_worst": r["full"].get("worst"),
                                        "damaged_px_a_frame": r["damaged_px_a_frame"],
                                        "bytes_a_buffer": r["surface"]["bytes_a_buffer"]} for r in out]), flush=True)
    finally:
        for name in entries:
            if os.path.exists(os.path.join(BAR, "src", name)):
                os.remove(os.path.join(BAR, "src", name))
        shutil.rmtree(work, ignore_errors=True)
    return 0


if __name__ == "__main__":
    sys.exit(main())
