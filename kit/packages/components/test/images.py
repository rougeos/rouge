"""Image elements (T252, docs/images.md) under the headless session's compositor (sway), in an
ordinary window (test/app/images.tsx): boxes of 140 by 140 points, light gray (#d8d8d8) where no
picture is drawn, each showing the card (400 by 200: left half red, right half blue, a yellow
square of 80 in the middle):

- cover crops the card's sides: red at the left, blue at the right, yellow in the middle;
- contain letterboxes it: the box's gray above and below, the card between;
- cover aligned left keeps the card's left end: red where centered cover shows blue;
- a missing file draws the box alone, says so to onError, and inspect says `failed`;
- onError gives the kind: a missing file `notFound`, a corrupt one `corrupt`, bytes that are no
  picture `unsupported`, a folder `unreadable`, a header of 9000 by 9000 `tooLarge`;
- a box widened through 30 sizes is decoded for again once, after it stops, and the timers that
  wait for it to be still are one at a time (at most one started per 200 ms of resizing);
- bytes handed over from JavaScript draw as the file does;
- two elements with one source at one size draw from one picture (KIT_IMAGE_TRACE), and one that
  mounts when the other already shows it says `shown` and loads too;
- another source in a box that keeps its size draws the new picture (T672), from a file and from
  bytes: the same element given it, and a new element with the testID and the box of the old one;
  a new one with a larger box is decoded for its own size at once, with no wait for it to be still;
- inspect gives each its fit as its value and `shown`.

Linux, in the headless session:

    python3 packages/components/test/images.py     # after building test/app/images.tsx

Each check prints PASS or FAIL with what it saw; the exit status is the number of failures."""
import os, re, sys, time

HERE = os.path.dirname(os.path.abspath(__file__))
KIT = os.path.abspath(os.path.join(HERE, "..", "..", ".."))
sys.path.insert(0, os.path.join(KIT, "tests", "lib"))
sys.path.insert(0, HERE)
from kitapp import App, RUN, find, screenshot, window_rect  # noqa: E402
from behaviour import check, failures  # noqa: E402

BUNDLE = os.path.join(HERE, "app", "dist", "images.mjs")
PICTURES = os.path.join(KIT, "tests", "data", "pictures")
IDS = ["im-cover", "im-contain", "im-cover-left", "im-missing", "im-bytes", "im-same", "im-corrupt", "im-not-a-picture", "im-folder", "im-huge", "im-resize"]
SWAPS = ["im-swap-file", "im-swap-bytes", "im-swap-new-file", "im-swap-new-bytes", "im-swap-new-size"]
KINDS = {"im-missing": "notFound", "im-corrupt": "corrupt", "im-not-a-picture": "unsupported", "im-folder": "unreadable", "im-huge": "tooLarge"}
RED, BLUE, YELLOW, GRAY = (0xE0, 0x30, 0x30), (0x30, 0x50, 0xE0), (0xF0, 0xC0, 0x20), (0xD8, 0xD8, 0xD8)
TALL = (0x80, 0x80, 0x80)  # the tall picture's middle, which is all of it that covers a square


def near(c, want, tol=24):
    return all(abs(a - b) <= tol for a, b in zip(c, want))


def settled(a, timeout=30):
    """The inspect tree once every image says `shown` or `failed` (bounded); read once after."""
    end = time.time() + timeout
    tree = None
    while time.time() < end:
        tree = a.tree()
        states = [(find(tree, i) or {}).get("states") or [] for i in IDS + SWAPS]
        if all("shown" in s or "failed" in s for s in states):
            return tree
        time.sleep(0.05)
    raise RuntimeError("images not settled: %s" % [(i, (find(tree, i) or {}).get("states")) for i in IDS + SWAPS])


def main():
    events = os.path.join(RUN, "images-events.txt")
    open(events, "w").close()
    a = App(bundle=BUNDLE, size="800x640", painter="cpu", n=0, env={"IMAGES_DIR": PICTURES, "KIT_IMAGE_TRACE": "1", "IMAGES_EVENTS": events})
    try:
        a.wait_first_frame(60)
        a.wait_sockets()
        tree = settled(a)
        at = reader(a, tree)
        log = open(a.err_path, errors="replace").read() + "\n" + open(events, errors="replace").read()
        cover = [at("im-cover", 10, 70), at("im-cover", 70, 70), at("im-cover", 130, 70)]
        check("images.cover-crops-the-sides", near(cover[0], RED) and near(cover[1], YELLOW) and near(cover[2], BLUE), {"left_middle_right": cover})
        contain = [at("im-contain", 70, 10), at("im-contain", 10, 70), at("im-contain", 130, 70), at("im-contain", 70, 130)]
        check("images.contain-letterboxes", near(contain[0], GRAY) and near(contain[1], RED) and near(contain[2], BLUE) and near(contain[3], GRAY),
              {"top_left_right_bottom": contain})
        left = [at("im-cover-left", 10, 70), at("im-cover-left", 130, 20)]
        check("images.cover-aligned-left-keeps-the-left-end", near(left[0], RED) and near(left[1], RED), {"left_right": left})
        missing = find(tree, "im-missing")
        m = re.search(r"image-error: im-missing \S+ (.*)", log)
        check("images.a-missing-file-fails", "failed" in (missing.get("states") or []) and near(at("im-missing", 70, 70), GRAY) and m is not None,
              {"states": missing.get("states"), "middle": at("im-missing", 70, 70), "reason": m and m.group(1)})
        check("images.bytes-draw-as-the-file", near(at("im-bytes", 10, 70), RED) and near(at("im-bytes", 130, 70), BLUE) and "image-load: im-bytes 400 200" in log,
              {"left_right": [at("im-bytes", 10, 70), at("im-bytes", 130, 70)]})
        pics = dict(re.findall(r"kit: image trace (im-\S+) shown picture (\S+)", log))
        check("images.one-source-one-size-one-picture", pics.get("im-cover") is not None and pics.get("im-cover") == pics.get("im-same"),
              {"pictures": pics})
        kinds = dict(re.findall(r"image-error: (im-\S+) (\S+)", log))
        check("images.errors-have-a-kind", all(kinds.get(i) == k for i, k in KINDS.items()) and all("failed" in (find(tree, i).get("states") or []) for i in KINDS),
              {"kinds": kinds})
        swap_check(a, events, {i: at(i, 10, 35) for i in SWAPS})
        resize_check(a)
        cov = find(tree, "im-cover")
        check("images.inspect-gives-state-and-fit", "shown" in (cov.get("states") or []) and cov.get("value") == "cover"
              and find(tree, "im-contain").get("value") == "contain" and cov.get("role") == "image" and cov.get("label") == "cover",
              {"cover": cov})
    finally:
        a.stop()
        if failures:
            print("--- %s\n%s" % (a.err_path, open(a.err_path, errors="replace").read()[-3000:]), flush=True)
    return len(failures)


def reader(a, tree):
    """The color on screen now, at a place in an element of `tree`."""
    path = os.path.join(RUN, "images.ppm")
    screenshot_ppm(a, path)
    w, _, px = read_ppm(path)

    def at(id, x, y):
        b = find(tree, id)["bounds"]
        i = (int(b[1] + y) * w + int(b[0] + x)) * 3
        return tuple(px[i:i + 3])
    return at


def swap_check(a, events, before):
    """The tall picture in the card's place, and a late element of a picture already shown."""
    def trace(kind):
        return re.findall(r"kit: image %s .*" % kind, open(a.err_path, errors="replace").read())
    timers, boxes = len(trace("timer")), [find(a.tree(), i)["bounds"] for i in SWAPS[:4]]
    a.action("im-swap")
    end = time.time() + 5  # a fault leaves an element with no state: read after a while all the same
    while time.time() < end:
        tree = a.tree()
        states = {i: (find(tree, i) or {}).get("states") for i in SWAPS}
        if all("shown" in (s or []) for s in states.values()) and len(trace("request im-swap-new-size")) > 1:
            break
        time.sleep(0.05)
    a.inspect.idle(5)
    at = reader(a, tree)
    for i in SWAPS:
        seen = [at(i, x, 50) for x in (10, 50, 90)]
        check("images.%s" % i[3:], near(before[i], RED) and all(near(c, TALL) for c in seen) and "shown" in (states[i] or []),
              {"before": before[i], "seen": seen, "states": states[i]})
    held = re.findall(r"kit: image trace im-swap-new-size shown .* held Some\((\[.*?\])\)", "\n".join(trace("trace")))
    check("images.swap-new-size.decoded-once-laid-out", held[-1:] == ["[100, 100]"] and len(trace("timer")) == timers,
          {"held": held, "timers": len(trace("timer")) - timers})
    # Boxes that stayed where they were, or the renderer would have told the new elements theirs.
    check("images.swap.nothing-moved", [find(tree, i)["bounds"] for i in SWAPS[:4]] == boxes, boxes)

    a.action("im-mount")
    end, late, state = time.time() + 3, False, None
    while time.time() < end and not (late and state == ["shown"]):
        state = (find(a.tree(), "im-late") or {}).get("states")
        late = "image-load: im-late 400 200" in open(events, errors="replace").read()
        time.sleep(0.05)
    at = reader(a, a.tree())
    check("images.late-one-of-a-picture-shown", state == ["shown"] and late and near(at("im-late", 10, 70), RED),
          {"states": state, "loaded": late, "left": at("im-late", 10, 70)})


def resize_check(a):
    """im-resize widened 30 times, a press at a time: one decode after it stops, timers bounded."""
    def counts():
        log = open(a.err_path, errors="replace").read()
        return len(re.findall(r"kit: image request im-resize ", log)), len(re.findall(r"kit: image timer ", log))
    req0, tim0 = counts()
    t0 = time.time()
    for _ in range(30):
        a.action("im-grow")
        time.sleep(0.02)
    elapsed = time.time() - t0
    end = time.time() + 5
    while time.time() < end and counts()[0] == req0:
        time.sleep(0.05)
    time.sleep(0.6)  # long enough for a second decode, were one to come
    req, tim = counts()
    timers = tim - tim0
    bound = int(elapsed / 0.2) + 2
    b = find(a.tree(), "im-resize")["bounds"]
    check("images.resize-decodes-once-after-it-stops", req - req0 == 1 and b[2] == 60 + 30 * 4, {"decodes": req - req0, "width": b[2]})
    check("images.resize-timers-bounded", 1 <= timers <= bound, {"timers": timers, "bound": bound, "resizing_s": round(elapsed, 2)})


def screenshot_ppm(a, path):
    """The window as the compositor shows it, as PPM, after one more frame is on screen."""
    png = path + ".png"
    screenshot(a, png)
    import subprocess
    o = window_rect(a.p.pid)
    subprocess.run(["grim", "-t", "ppm", "-g", "%d,%d %dx%d" % (o["x"], o["y"], o["width"], o["height"]), path], check=True, timeout=10)


def read_ppm(path):
    data = open(path, "rb").read()
    parts = data.split(b"\n", 3)
    w, h = map(int, parts[1].split())
    return w, h, parts[3]


if __name__ == "__main__":
    sys.exit(main())
