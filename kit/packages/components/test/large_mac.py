"""Trial only (T1146), never to land: pictures of 24 megapixels in a real window on macOS. For each:
when it was decoded, when it was told as shown, and the frames meanwhile, asked for back to back.

    python3 large_mac.py NAME      # KIT_ADDON names the module"""
import os, re, shutil, statistics, sys, tempfile, time
HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import back_forward as bf
from back_forward import Window
from large_images import COLORS, HEIGHT, WIDTH, png

bf.BUNDLE = os.path.join(HERE, "app", "dist", "largeImages.mjs")
bf.SIZE = "800x640"
os.chdir(bf.KIT)  # the window's socket is a path from there
name = sys.argv[1]
work = tempfile.mkdtemp(prefix="li-", dir=os.path.join(bf.KIT, "target"))
events = os.path.join(work, "events.txt")
open(events, "w").close()
for n, c in enumerate(COLORS):
    png(os.path.join(work, f"large-{n}.png"), WIDTH, HEIGHT, c)
png(os.path.join(work, "small.png"), 400, 400, COLORS[0])
w = Window(work, {"IMAGES_DIR": work, "IMAGES_EVENTS": events, "IMAGES_COLORS": ",".join("#%02x%02x%02x" % c for c in COLORS), "KIT_IMAGE_TRACE": "1"})


def frames(seconds):
    """The waits between frames asked for one after the other, in ms."""
    out, end, last = [], time.time() + seconds, None
    while time.time() < end:
        w.inspect.present()
        now = time.time()
        out += [(now - last) * 1000] if last else []
        last = now
    return out


def told(what, out):
    out = sorted(out)
    print(f"NOTE large.{name}: {what}: {len(out)} frames, the middle wait {statistics.median(out):.1f} ms, the longest three {', '.join(f'{x:.0f}' for x in out[-3:])} ms", flush=True)


try:
    r = w.inspect.call("window")
    print(f"NOTE large.{name}: drawn on {r.get('drawnOn')}", flush=True)
    frames(0.5)
    told("nothing else, 3 s", frames(3))
    swaps, took = [], []
    for i in range(12):
        t = time.time()
        w.inspect.act("li-next")
        swaps += frames(0.6)
        end = time.time() + 10
        while len(re.findall(r"image-load: li-pair", open(events).read())) <= i and time.time() < end:
            time.sleep(0.005)
        w.inspect.idle(10)
    told("a picture of 24 megapixels every 0.6 s", swaps)
    loads = re.findall(r"image-load: li-pair (\d+)", open(events).read())
    print(f"{'PASS' if loads == [str(i % 6) for i in range(12)] else 'FAIL'} large.{name}.loads: {loads}", flush=True)
    log = w.log()
    up, late = {}, []
    for what, key, at in re.findall(r"kit: image (upload|trace) (\S+) .*? at ([\d.]+)", log):
        if what == "upload":
            up[key] = float(at)
        elif key in up:
            late.append(float(at) - up.pop(key))
    if late:
        print(f"NOTE large.{name}: told as shown after it was decoded, ms: {', '.join(f'{x:.0f}' for x in late)}", flush=True)
    for l in [l for l in log.splitlines() if "kit: image" in l][:6]:
        print("  " + l[:200], flush=True)
finally:
    w.stop()
    shutil.rmtree(work, ignore_errors=True)
