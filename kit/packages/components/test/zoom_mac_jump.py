"""Trial only (T1118), never to land: zoom_jump.py's cases on macOS, its fingers and keys posted through
the system. Where the system does not take the posted pinch, a key zooms instead, and it says so."""
import glob, os, subprocess, sys, tempfile, time
HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import back_forward as bf
import zoom_jump as zj
from checks import check
from kitapp import find

OUT = os.environ.get("KIT_CI_LOGS") or os.path.join(zj.KIT, "tests", "results")
BEGAN, CHANGED, ENDED = 1, 2, 4
KEYS = {"f": 3, "1": 18, "2": 19, "5": 23, "3": 20, "r": 15, "p": 35, "j": 38}
bf.BUNDLE, bf.SIZE = zj.BUNDLE, "648x450"
os.makedirs(os.path.join(zj.KIT, "build"), exist_ok=True)
TOOLS = tempfile.mkdtemp(prefix="zoom-tools-", dir=os.path.join(zj.KIT, "build"))


def tool(name, source):
    out = os.path.join(TOOLS, name)
    r = subprocess.run(["swiftc", "-O", "-o", out, source], capture_output=True, text=True)
    if r.returncode:
        raise RuntimeError(f"{name}: {r.stderr[-900:]}")
    return out


class MacStand(zj.Stand):
    def __init__(self, work):
        self.record = os.path.join(OUT, "zoom-mac-jump.jsonl")
        self.app = bf.Window(work, {"KIT_SCROLL_RECORD": self.record})
        self.app.tree = self.app.inspect.tree
        self.log_path = self.app.err_path
        # The runner's system has reduced motion on: every way would be one frame.
        self.app.inspect.call("reduced_motion", on=False)
        pointer = bf.MacPointer(tool("pointer", bf.POINTER_SRC), self.app.p.pid)
        pointer.run("activate", self.app.p.pid)
        time.sleep(0.5)
        frame = [float(v) for v in pointer.run("win", self.app.p.pid).split()]
        self.window = {"x": frame[0], "y": frame[1] + frame[3] - 450}
        self.hand = subprocess.Popen([tool("hand", os.path.join(HERE, "mac_hand.swift"))], stdin=subprocess.PIPE, stdout=subprocess.PIPE, text=True, bufsize=1)
        self.read_to, self.frames, self.did = 0, [], []
        self.wheel, self.phases = [0.0, 0.0], set()
        self.is_pointed = self.is_small = self.is_tall = self.is_down = False
        self.has_pinch = True
        self.reset()
        was = self.frames[-1]["scale"]
        self.pinch(zj.ramp(2, 6))
        self.settle()
        self.has_pinch = self.frames[-1]["scale"] > 1.5 * was
        print(f"NOTE zoom.mac.jump: the system {'takes' if self.has_pinch else 'does not take'} a posted pinch: {was:.3f} to {self.frames[-1]['scale']:.3f}", flush=True)
        if not self.has_pinch:
            print("UNJUDGED zoom.mac.jump.pinches: no posted pinch reached the view; keys zoom in their place", flush=True)

    def say(self, *words):
        self.hand.stdin.write(" ".join(map(str, words)) + "\n")
        self.hand.stdin.flush()
        self.hand.stdout.readline()

    def send(self, cmd, **more):
        if cmd == "test_motion":
            return self.say("move", more["x"], more["y"])
        raise RuntimeError(cmd)

    def key(self, k):
        self.did.append(f"key {k}")
        self.is_small ^= k == "r"
        self.is_tall ^= k == "p"
        self.say("key", KEYS[k])

    def scroll(self, dx, dy):
        if dx == dy == 0:
            if self.is_down:
                self.say("scroll", 0, 0, ENDED)
            self.is_down = False
        else:
            self.say("scroll", dx, dy, CHANGED if self.is_down else BEGAN)
            self.is_down = True

    def pinch_event(self, phase, scale=1.0, fingers=2):
        if phase == "begin":
            self.scale = 1.0
        by, self.scale = scale / self.scale - 1 if phase == "change" else 0.0, scale if phase == "change" else self.scale
        self.say("pinch", by, {"begin": BEGAN, "change": CHANGED, "end": ENDED}[phase])

    def pinch(self, scales, *a, **k):
        if self.has_pinch:
            return super().pinch(scales, *a, **k)
        self.key("3" if scales[-1] > 1 else "5" if scales[-1] > 0.3 else "f")

    def wheel_zoom(self, clicks):
        """Not on macOS: Control with a posted notch does not reach the view as a zoom."""

    def stop(self):
        before = set(glob.glob(os.path.join(zj.KIT, "..", "build", "zoom-trace-*.jsonl")))
        self.key("j")
        new = bf.wait_for(lambda: set(glob.glob(os.path.join(zj.KIT, "..", "build", "zoom-trace-*.jsonl"))) - before, 5)
        time.sleep(0.3)
        lines = open(sorted(new)[0]).read().splitlines() if new else []
        check("zoom.mac.jump.trace", len(lines) > 20, {"lines": len(lines), "first": lines[:1]})
        subprocess.run(["screencapture", "-x", os.path.join(OUT, "zoom-mac-jump.png")], timeout=20)
        self.hand.stdin.close()
        self.app.stop()


named = zj.named
zj.named = lambda: (c for c in named() if not c[0].startswith("control and the wheel"))
zj.Stand, zj.COMPOSITOR = MacStand, "/bin/sh"
if __name__ == "__main__":
    os.chdir(zj.KIT)
    sys.exit(zj.main())
