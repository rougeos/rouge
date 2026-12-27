"""Pictures too large to go up with a frame (T1146; docs/images.md, "Off the frame's path"), in a
window drawn on a GPU (a software one here: lavapipe). The renderer puts such a picture on the GPU
on a thread of its own and leaves it out of the frames until it is there. The files are of 6000 by
4000 pixels, one color each, drawn at their own size, so that this takes a while.

The window's own rendering is sampled as fast as it answers (`snapshot`), and in every sample:

- `loaded-not-before-its-frame`: an app that draws something at onLoad never shows it in a frame
  that lacks the picture;
- `the-old-one-stays`: an element given another file shows the one before it until the new one is
  drawn: never its empty box, and never the old one again;
- `it-stays-while-the-box-grows`: the same while a picture is decoded again for a larger box.

Then:

- `idle-waits-for-it`: a picture taken as soon as the window is idle has it (the canvas's pictures);
- `taken-away-on-its-way`: an element unmounted while its picture is on its way to the GPU holds
  nothing up, is told nothing, and mounted again is told once;
- `a-wait-that-runs-out-says-so`: a wait for the window to be idle that ends while a picture is on its
  way is an error that says so, which the canvas's pictures tell as not settled;
- `one-that-never-comes`: with a GPU that never says that it has the picture (a hook of the checks'
  build), onLoad comes once all the same, and the window is idle;
- `a-small-one-is-not-waited-for`: one that goes up with its frame is as before.

NOTE lines give how long each large picture took from decoded to drawn.

Linux, in the headless session:

    python3 packages/components/test/large_images.py     # after building test/app/largeImages.tsx"""
import os, re, struct, sys, tempfile, time, zlib

HERE = os.path.dirname(os.path.abspath(__file__))
KIT = os.path.abspath(os.path.join(HERE, "..", "..", ".."))
sys.path[:0] = [HERE, os.path.join(KIT, "tests", "lib")]
from kitapp import App, RUN, find  # noqa: E402
from checks import check, failures  # noqa: E402

BUNDLE = os.path.join(HERE, "app", "dist", "largeImages.mjs")
WIDTH, HEIGHT = 6000, 4000
COLORS = [(0xC0, 0x30, 0x30), (0x30, 0x60, 0xC0), (0x30, 0x90, 0x40), (0xC0, 0x90, 0x20), (0x80, 0x40, 0xA0), (0x20, 0x90, 0x90)]
GRAY = (0xD8, 0xD8, 0xD8)
PAIR, BOX = [0, 0, 350, 200], [0, 220, 120, 80]


def png(path, width, height, color):
    row = b"\0" + bytes(color) * width
    z = zlib.compressobj(1)
    data = b"".join([z.compress(row * 50) for _ in range(height // 50)] + [z.flush()])
    chunk = lambda kind, body: struct.pack(">I", len(body)) + kind + body + struct.pack(">I", zlib.crc32(kind + body))
    with open(path, "wb") as f:
        f.write(b"\x89PNG\r\n\x1a\n" + chunk(b"IHDR", struct.pack(">IIBBBBB", width, height, 8, 2, 0, 0, 0)) + chunk(b"IDAT", data) + chunk(b"IEND", b""))


class Large:
    """The app over the files, its events and its log."""

    def __init__(self, folder, n, **env):
        self.events = os.path.join(RUN, f"large-images-{n}.txt")
        open(self.events, "w").close()
        colors = ",".join("#%02x%02x%02x" % c for c in COLORS)
        self.a = App(bundle=BUNDLE, size="800x640", painter="gpu", n=n,
                     env={"IMAGES_DIR": folder, "IMAGES_EVENTS": self.events, "IMAGES_COLORS": colors, "KIT_IMAGE_TRACE": "1", **env})
        self.a.wait_first_frame(60)
        self.a.wait_sockets()
        self.a.inspect.idle(20)

    def log(self):
        return open(self.a.err_path, errors="replace").read()

    def loads(self, id):
        return [int(n) for n in re.findall(rf"image-load: {id} (\d+)", open(self.events).read())]

    def look(self, rect, *points):
        """The colors at `points` of `rect` in the window's next frame, each named by its file's
        number, "gray" or itself."""
        from PIL import Image
        path = os.path.join(RUN, "large-images.png")
        self.a.inspect.call("snapshot", path=path, rect=rect)
        with Image.open(path) as im:
            scale = im.size[0] / rect[2]
            return [name(im.convert("RGB").getpixel((int(x * scale), int(y * scale)))) for x, y in points]

    def logged(self, what, timeout=10):
        end = time.time() + timeout
        while time.time() < end:
            if re.search(what, self.log()):
                return True
            time.sleep(0.002)
        return False


def name(c):
    for n, want in enumerate(COLORS):
        if all(abs(a - b) <= 12 for a, b in zip(c, want)):
            return n
    return "gray" if all(abs(a - b) <= 6 for a, b in zip(c, GRAY)) else "none" if max(c) < 12 else c


def runs(samples):
    """The samples with repeats counted: [[sample, times], …]."""
    out = []
    for s in samples:
        if out and out[-1][0] == s:
            out[-1][1] += 1
        else:
            out.append([s, 1])
    return out


def swaps(w):
    early, gaps, seen, untold = [], [], [], []
    for n in range(len(COLORS)):
        w.a.action("li-next")
        samples, end, after = [], time.time() + 10, 0
        while time.time() < end and after < 4:
            mark, box = w.look(PAIR, (20, 20), (200, 100))
            samples.append((mark, box))
            after += mark == n
        seen.append(runs(samples))
        early += [s for s in samples if s[0] == n and s[1] != n]
        untold += [n] * all(mark != n for mark, _ in samples)
        allowed = {n, n - 1} if n else {n, "gray"}
        boxes = [b for _, b in samples]
        gaps += [b for b in boxes if b not in allowed]
        if n in boxes:
            gaps += [b for b in boxes[boxes.index(n):] if b != n]
    ended = w.loads("li-pair") == list(range(len(COLORS)))
    check("large-images.loaded-not-before-its-frame", not early and not untold and ended,
          {"early": early, "never told": untold, "loads": w.loads("li-pair"), "seen": seen})
    check("large-images.the-old-one-stays", not gaps and ended, {"between": gaps, "seen": seen})


def grows(w):
    before = w.look(BOX, (60, 40))
    w.a.action("li-grow")
    samples, end, after = [], time.time() + 10, 0
    while time.time() < end and after < 4:
        samples += w.look(BOX, (60, 40))
        after += len(re.findall(r"image trace li-box shown", w.log())) > 1
    held = re.findall(r"image trace li-box shown .*held Some\((\[.*?\])\)", w.log())
    check("large-images.it-stays-while-the-box-grows", before == [0] and set(samples) == {0} and held[-1:] == ["[640, 400]"],
          {"before": before, "seen": runs(samples), "held": held})


def rate(w):
    """NOTE lines: the frames of a second in which something moves, and of one in which a large picture
    is decoded and goes up as well, each with its longest wait between two."""
    w.a.action("li-spin")
    time.sleep(0.5)
    for what, act in (("alone", lambda: None), ("with a picture of 24 megapixels", lambda: w.a.action("li-next"))):
        act()
        start = time.time()
        times, frame = [], w.a.frame()
        while time.time() < start + 1:
            now = w.a.frame()
            if now != frame:
                times.append(time.time())
                frame = now
        gaps = [b - a for a, b in zip(times, times[1:])]
        print(f"NOTE large-images: something moving, {what}: {len(times)} frames seen in 1 s, the longest wait {max(gaps, default=0) * 1000:.0f} ms", flush=True)
    w.a.action("li-spin")
    w.a.inspect.idle(10)


def idle(folder, n):
    w = Large(folder, n)
    try:
        seen = []
        for _ in COLORS:
            w.a.action("li-next")
            w.a.inspect.idle(10)
            seen += w.look(PAIR, (200, 100))
        check("large-images.idle-waits-for-it", seen == list(range(len(COLORS))), {"seen": seen})
    finally:
        w.a.stop()


def taken_away(w):
    w.a.action("li-toggle")
    is_seen = w.logged(r"image upload li-gone ")
    w.a.action("li-toggle")
    t = time.time()
    try:
        w.a.inspect.idle(5)
        said = "idle"
    except Exception as e:  # noqa: BLE001
        said = repr(e)
    took = time.time() - t
    time.sleep(2.5)  # past the limit an upload is waited for
    is_gone, early = find(w.a.tree(), "li-gone") is None, w.loads("li-gone")
    w.a.action("li-toggle")
    w.a.inspect.idle(10)
    time.sleep(0.3)
    check("large-images.taken-away-on-its-way", is_seen and said == "idle" and took < 1.5 and is_gone and early == [] and w.loads("li-gone") == [1],
          {"seen on its way": is_seen, "idle": said, "after s": round(took, 2), "gone": is_gone, "loads before": early, "loads after": w.loads("li-gone")})


def never(folder, n):
    w = Large(folder, n, KIT_TEST_UPLOADS_NEVER_END="1")
    try:
        t = time.time()
        w.a.action("li-next")
        try:
            w.a.inspect.idle(1)
            said = "idle"
        except Exception as e:  # noqa: BLE001
            said = str(e)
        check("large-images.a-wait-that-runs-out-says-so", "a picture is still loading" in said and w.loads("li-pair") == [], {"said": said, "loads": w.loads("li-pair")})
        w.a.inspect.idle(10)
        took = time.time() - t
        time.sleep(1)
        seen, is_said = w.look(PAIR, (200, 100)), "not waited for any more" in w.log()
        check("large-images.one-that-never-comes", w.loads("li-pair") == [0] and 1.9 < took < 6 and seen == [0] and is_said,
              {"loads": w.loads("li-pair"), "idle after s": round(took, 2), "seen": seen, "said": is_said})
    finally:
        w.a.stop()


def main():
    folder = tempfile.mkdtemp(prefix="large-images-")
    for n, c in enumerate(COLORS):
        png(os.path.join(folder, f"large-{n}.png"), WIDTH, HEIGHT, c)
    png(os.path.join(folder, "small.png"), 400, 400, COLORS[0])
    w = Large(folder, 60)
    try:
        on = (w.a.inspect.call("window").get("drawnOn") or {}).get("on")
        check("large-images.drawn-on-a-gpu", on in ("gpu", "gpu-software"), {"on": on})
        swaps(w)
        grows(w)
        taken_away(w)
        log = w.log()
        check("large-images.a-small-one-is-not-waited-for", "image upload li-small" not in log and "image trace li-small shown" in log and w.loads("li-small") == [0],
              {"loads": w.loads("li-small")})
        up = {}
        for what, key, at in re.findall(r"kit: image (upload|trace) (\S+) .*? at ([\d.]+)", log):
            if what == "upload":
                up[key] = float(at)
            elif key in up:
                print(f"NOTE large-images: {key} drawn {float(at) - up.pop(key):.0f} ms after it was decoded", flush=True)
        rate(w)
    finally:
        w.a.stop()
        if failures:
            print("--- %s\n%s" % (w.a.err_path, w.log()[-3000:]), flush=True)
    idle(folder, 61)
    never(folder, 62)
    return len(failures)


if __name__ == "__main__":
    sys.exit(main())
