"""What the menu bar's taller surface costs our compositor (T555, T573): a measure, not a check.

The bar's surface is 126 points tall since the overlay's pill grows out of its middle, its 28 of
bar and 98 under it that are clear while nothing is out. This starts our compositor headless, the
bar as the session starts it (its piece file, written by `kit-react shell-piece`), and plays three
scenes in it, reading the compositor's frame log (the time each frame took to draw):

- `middle`: a window 900 points wide moved by a modifier drag back and forth under the bar's
  middle, its top 40 points under the screen's (T555's scene, unchanged);
- `side`: a window 400 wide moved the same way at the left, under the clear part only, never
  under the middle's box;
- `pill`: nothing moving but the bar itself: Caps Lock on and off, the pill grown and gone back
  twice (the bar's clock changes once a minute and draws inside the 28 pt strip only, where the
  three bars are the same).

Then a hundred frames drawn in full (`bench`). Each with three bars: 28 tall (as before T555), 126
tall drawn whole (as before T573), and 126 declaring the part it draws (the bar and the middle's
largest box). On each renderer (pixman, the CPU painter; gles, on llvmpipe in the container), at
each size, in rounds that take every case in turn, so that the machine's load falls on all alike:
the least and the median of the rounds' medians are given.

Linux, from kit/, after behaviour.sh's builds (the native module) and the compositor's (its binary
and its examples):

    python3 apps/shell-menubar/test/frame_cost.py --compositor DIR [--rounds 5]
        [--sizes 2560x1600@1.75,1920x1080@1]   # DIR: the compositor's target folder

It prints one line a case and round, then a table."""
import argparse, json, os, shutil, signal, socket, statistics, subprocess, sys, tempfile, time

HERE = os.path.dirname(os.path.abspath(__file__))
KIT = os.path.abspath(os.path.join(HERE, "..", "..", ".."))
BAR = os.path.join(KIT, "apps", "shell-menubar")
CLI = os.path.join(KIT, "packages", "cli", "node", "cli.mjs")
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
    <BarCenter screenWidth={WIDTH} onOverlayShow={() => {}} />
  </ShellSurface>,
);
"""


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


def median(xs):
    return round(statistics.median(xs), 3) if xs else None


class Session:
    """One compositor with one bar, at one size, on one renderer."""

    def __init__(self, target, renderer, size, scale, bundle, rt):
        self.target, self.size, self.scale = target, size, scale
        self.points = (round(size[0] / scale), round(size[1] / scale))
        os.makedirs(rt, mode=0o700)
        folder = piece(rt, bundle)
        name = "wayland-cost"
        self.env = dict(os.environ, XDG_RUNTIME_DIR=rt, ROUGE_COMPOSITOR_TEST_INPUT="1")
        for k in ("WAYLAND_DISPLAY", "NOTIFY_SOCKET", "SWAYSOCK"):
            self.env.pop(k, None)
        self.logpath = os.path.join(rt, "compositor.log")
        self.log = open(self.logpath, "w")
        self.comp = subprocess.Popen([os.path.join(target, "rouge-compositor"), "--headless", "--size", f"{size[0]}x{size[1]}",
                                      "--scale", str(scale), "--renderer", renderer, "--socket", name, "--control",
                                      "--shell-folders", folder], env=self.env, stdout=self.log, stderr=subprocess.STDOUT)
        self.ctl = os.path.join(rt, name + ".control")
        self.name = name
        wait_for(lambda: os.path.exists(self.ctl))
        # The bar shown and its space reserved, its set declared if it declares one.
        wait_for(lambda: "the usable area is now" in open(self.logpath, errors="replace").read(), 30)
        time.sleep(2.0)

    def ask(self, req, timeout=60):
        return ask(self.ctl, req, timeout)

    def collect(self, seen, base):
        for at, us in self.ask({"cmd": "frames"})["frames"]["recent"]:
            if at > base:
                seen[at] = us / 1000.0

    def drag(self, width, center_x, reach, step):
        """A window `width` wide dragged by its middle so that its top is 40 points under the
        screen's, its middle moved from `center_x` by up to `reach` each way: the frames' times."""
        probe = subprocess.Popen([os.path.join(self.target, "examples", "probe-client")], env=dict(self.env, WAYLAND_DISPLAY=self.name),
                                 stdin=subprocess.PIPE, stdout=subprocess.PIPE, text=True, bufsize=1)
        try:
            probe.stdin.write(f"toplevel {width} 300 3355aa\n")
            probe.stdin.flush()
            probe.stdout.readline()
            w = wait_for(lambda: next((x for x in self.ask({"cmd": "windows"})["windows"] if x.get("mapped")), None), 10)
            cx, cy = w["x"] + w["width"] // 2, w["y"] + w["height"] // 2
            self.ask({"cmd": "test_key", "code": 29, "state": "press"})
            self.ask({"cmd": "test_key", "code": 125, "state": "press"})
            self.ask({"cmd": "test_button", "x": cx, "y": cy, "state": "press"})
            y = cy - (w["y"] - 40)
            # To its place first, then measured from there.
            x = cx
            while abs(x - center_x) > step:
                x += step if center_x > x else -step
                self.ask({"cmd": "test_motion", "x": x, "y": y})
                time.sleep(0.004)
            self.ask({"cmd": "test_motion", "x": center_x, "y": y})
            x = center_x
            time.sleep(0.5)
            f0 = self.ask({"cmd": "frames"})["frames"]
            base = f0["recent"][-1][0] if f0["recent"] else -1.0
            seen, d = {}, step
            end = time.monotonic() + 20
            while len(seen) < 200 and time.monotonic() < end:
                for _ in range(20):
                    x += d
                    if abs(x - center_x) > reach:
                        d = -d
                    self.ask({"cmd": "test_motion", "x": x, "y": y})
                    time.sleep(0.012)
                self.collect(seen, base)
            self.ask({"cmd": "test_button", "x": x, "y": y, "state": "release"})
            self.ask({"cmd": "test_key", "code": 125, "state": "release"})
            self.ask({"cmd": "test_key", "code": 29, "state": "release"})
            return list(seen.values())
        finally:
            probe.kill()
            probe.wait()
            time.sleep(0.5)

    def pill(self):
        """Caps Lock on, then off: the pill grown and gone back twice; the frames' times."""
        f0 = self.ask({"cmd": "frames"})["frames"]
        base = f0["recent"][-1][0] if f0["recent"] else -1.0
        seen = {}
        for _ in range(2):
            self.ask({"cmd": "test_key", "code": 58, "state": "press"})
            self.ask({"cmd": "test_key", "code": 58, "state": "release"})
            end = time.monotonic() + 3.4
            while time.monotonic() < end:
                time.sleep(0.2)
                self.collect(seen, base)
        return list(seen.values())

    def declared(self):
        return next((l.get("drawn") for l in self.ask({"cmd": "layers"}).get("layers", []) if l.get("namespace", "").endswith("menu-bar")), None)

    def bench(self):
        self.ask({"cmd": "bench", "frames": 20})
        return self.ask({"cmd": "bench", "frames": 100}, timeout=300)["ms"]

    def close(self):
        self.comp.send_signal(signal.SIGTERM)
        try:
            self.comp.wait(10)
        except subprocess.TimeoutExpired:
            self.comp.kill()
        self.log.close()


BARS = (("28", "app28"), ("126-whole", "app126whole"), ("126-drawn", "app126"))
SCENES = ("middle", "side", "pill", "full")


def main():
    a = argparse.ArgumentParser()
    a.add_argument("--compositor", required=True)
    a.add_argument("--rounds", type=int, default=5)
    a.add_argument("--sizes", default="2560x1600@1.75,1920x1080@1")
    args = a.parse_args()
    target = os.path.abspath(args.compositor)
    sizes = []
    for spec in args.sizes.split(","):
        px, sc = spec.split("@")
        w, h = px.split("x")
        sizes.append(((int(w), int(h)), float(sc)))
    work = tempfile.mkdtemp(prefix="bar-cost-")
    written = []
    # (size, renderer, scene, bar) -> each round's median.
    rounds = {}
    try:
        for size, scale in sizes:
            width = round(size[0] / scale)
            tag = f"{size[0]}x{size[1]}"
            build("src/main.tsx", f"dist/app126-{tag}.mjs")
            for name, text in ((f"mainMeasure28.tsx", MAIN_28), (f"mainMeasure126.tsx", MAIN_126_WHOLE.replace("WIDTH", str(width)))):
                path = os.path.join(BAR, "src", name)
                written.append(path)
                with open(path, "w") as f:
                    f.write(text)
            build("src/mainMeasure28.tsx", f"dist/app28-{tag}.mjs")
            build("src/mainMeasure126.tsx", f"dist/app126whole-{tag}.mjs")
        n = 0
        for r in range(args.rounds):
            for size, scale in sizes:
                tag = f"{size[0]}x{size[1]}"
                points = (round(size[0] / scale), round(size[1] / scale))
                for renderer in ("pixman", "gles"):
                    for label, bundle in BARS:
                        n += 1
                        s = Session(target, renderer, size, scale, f"dist/{bundle}-{tag}.mjs", os.path.join(work, f"s{n}"))
                        try:
                            got = {"middle": s.drag(900, points[0] // 2, 300, 8),
                                   "side": s.drag(400, 270, 50, 4),
                                   "pill": s.pill(),
                                   "full": s.bench()}
                            declared = s.declared()
                        finally:
                            s.close()
                        line = {"round": r + 1, "size": tag, "scale": scale, "renderer": renderer, "bar": label, "declared": declared}
                        for scene in SCENES:
                            m = median(got[scene])
                            rounds.setdefault((tag, renderer, scene, label), []).append(m)
                            line[scene] = {"n": len(got[scene]), "median": m}
                        print(json.dumps(line), flush=True)
        # The table: least and median of the rounds' medians; what the set saves against 126 whole.
        print("TABLE size renderer scene | 28: least median | 126 whole: least median | 126 drawn: least median | saved ms, % of whole", flush=True)
        for size, scale in sizes:
            tag = f"{size[0]}x{size[1]}"
            for renderer in ("pixman", "gles"):
                for scene in SCENES:
                    cells, mid = [], {}
                    for label, _ in BARS:
                        xs = [x for x in rounds.get((tag, renderer, scene, label), []) if x is not None]
                        mid[label] = median(xs)
                        cells.append(f"{min(xs) if xs else '-'} {mid[label] if xs else '-'}")
                    w, d = mid.get("126-whole"), mid.get("126-drawn")
                    saved = f"{round(w - d, 3)} ms, {round(100 * (w - d) / w, 1)}%" if w and d is not None else "-"
                    print(f"TABLE {tag}@{scale} {renderer} {scene} | " + " | ".join(cells) + f" | {saved}", flush=True)
    finally:
        for path in written:
            if os.path.exists(path):
                os.remove(path)
        shutil.rmtree(work, ignore_errors=True)
    return 0


if __name__ == "__main__":
    sys.exit(main())
