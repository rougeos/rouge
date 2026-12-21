"""Off-screen pictures (T258, docs/pictures.md): trees rendered with renderPicture by the test app
test/app/pictures.tsx, which writes what came back to a folder; this reads it:

- a blue block with a 1 point red border, at scale 1 and 2: its size in pixels, blue inside, red
  on its edge one pixel deep at scale 1 and two at scale 2, nothing see-through;
- a line of black text on white at scale 1 and 2: ink drawn, about four times as many inked pixels
  at scale 2 as at 1;
- the first picture panics on purpose (KIT_PICTURE_PANIC_AT=1): it fails as `failed`, the kept
  runtime is dropped, and the next picture is made by a fresh one and is whole;
- a picture over 8192 pixels a side fails as `tooLarge`;
- one slow picture, then 70 small ones asked while it renders: the 64 that may wait render, the
  rest fail as `busy`;
- the window frame's pieces (the window's shadow, a 13 point title at scale 2, a rounded bar with
  a border, a button's disc): REPORT lines with each one's size and time, or the GPU-only thing
  it needs (`needsGpu`). What the CPU painter can draw decides how the painter draws the frame.

Every picture is also written as a PNG under tests/results/pictures, for review. Then the bench
(test/app/picturesBench.tsx, a node process that opens no window and only renders pictures): a
title of 2048 by 128 pixels and a shadow of 512 by 512, the first time and the median and worst of
50 after 3 warm-ups, and the process's resident size, as REPORT lines (`pictures.bench`).

Linux, in the headless session:

    python3 packages/components/test/pictures.py     # after building test/app/pictures.tsx

Each check prints PASS or FAIL with what it saw; the exit status is the number of failures."""
import json, os, struct, subprocess, sys, time, zlib

HERE = os.path.dirname(os.path.abspath(__file__))
KIT = os.path.abspath(os.path.join(HERE, "..", "..", ".."))
sys.path.insert(0, os.path.join(KIT, "tests", "lib"))
sys.path.insert(0, HERE)
from kitapp import App, RUN  # noqa: E402
from behaviour import check, failures  # noqa: E402

BUNDLE = os.path.join(HERE, "app", "dist", "pictures.mjs")
BENCH = os.path.join(HERE, "app", "dist", "picturesBench.mjs")
SAVED = os.path.join(KIT, "tests", "results", "pictures")
BLUE, RED = (0x20, 0x60, 0xC0), (0xE0, 0x30, 0x30)
PIECES = ["shadow", "title", "bar", "disc"]


def report(name, value):
    print("REPORT %s: %s" % (name, json.dumps(value)), flush=True)


def load(out, name, w, h):
    """The picture's pixels as rows of (r, g, b, a), premultiplied as received."""
    raw = open(os.path.join(out, name + ".bgra"), "rb").read()
    assert len(raw) == w * h * 4, (name, len(raw), w, h)
    return [[(raw[(y * w + x) * 4 + 2], raw[(y * w + x) * 4 + 1], raw[(y * w + x) * 4], raw[(y * w + x) * 4 + 3]) for x in range(w)] for y in range(h)]


def save_png(path, px):
    """Straight-alpha RGBA PNG of premultiplied rows."""
    h, w = len(px), len(px[0])
    rows = b""
    for row in px:
        line = bytearray([0])
        for r, g, b, a in row:
            un = (lambda c: 0 if a == 0 else min(255, (c * 255 + a // 2) // a))
            line += bytes([un(r), un(g), un(b), a])
        rows += bytes(line)
    def chunk(kind, data):
        return struct.pack(">I", len(data)) + kind + data + struct.pack(">I", zlib.crc32(kind + data) & 0xFFFFFFFF)
    with open(path, "wb") as f:
        f.write(b"\x89PNG\r\n\x1a\n" + chunk(b"IHDR", struct.pack(">IIBBBBB", w, h, 8, 6, 0, 0, 0)) + chunk(b"IDAT", zlib.compress(rows)) + chunk(b"IEND", b""))


def near(c, want, tol=8):
    return all(abs(a - b) <= tol for a, b in zip(c, want))


def main():
    out = os.path.join(RUN, "pictures-out")
    os.makedirs(out, exist_ok=True)
    for f in os.listdir(out):
        os.remove(os.path.join(out, f))
    os.makedirs(SAVED, exist_ok=True)
    a = App(bundle=BUNDLE, size="400x200", painter="cpu", n=0, env={"PICTURES_OUT": out, "KIT_PICTURE_PANIC_AT": "1", "KIT_PICTURE_TRACE": "1"})
    try:
        done = os.path.join(out, "results.json")
        end = time.time() + 60
        while time.time() < end and not os.path.exists(done):
            time.sleep(0.1)
        if not os.path.exists(done):
            check("pictures.rendered", False, "no results.json within 60 s")
            return len(failures)
        time.sleep(0.2)
        got = json.load(open(done))
        res = got["results"]
        pics = {}
        for name, r in res.items():
            if "width" in r:
                pics[name] = load(out, name, r["width"], r["height"])
                save_png(os.path.join(SAVED, name + ".png"), pics[name])

        # The first picture panicked on purpose: it fails, the runtime it left half-way is dropped,
        # and the next picture (block-1, checked below) is made by a fresh one.
        r = res.get("panic", {})
        log = open(a.err_path, errors="replace").read()
        made, dropped = log.count("kit: picture runtime made"), log.count("kit: picture runtime dropped")
        check("pictures.after-a-panic", r.get("kind") == "failed" and "panicked" in r.get("detail", "") and dropped == 1 and made == 2,
              {"panic": r, "runtimes made": made, "dropped": dropped})

        # The block: size, inside, border depth by scale, opaque; and once more, asked from the
        # window's effect while React was committing.
        for name, scale in (("block-1", 1), ("block-2", 2), ("from-an-effect", 1)):
            r = res.get(name, {})
            ok_size = r.get("width") == 40 * scale and r.get("height") == 20 * scale
            check("pictures.%s-size" % name, ok_size, r)
            if not ok_size:
                continue
            px = pics[name]
            mid = px[10 * scale][20 * scale]
            edge = [px[10 * scale][i] for i in range(scale)]
            inner = px[10 * scale][scale]
            check("pictures.%s-colors" % name, near(mid, BLUE + (255,)) and all(near(e, RED + (255,)) for e in edge) and near(inner, BLUE + (255,)),
                  {"middle": mid, "edge": edge, "inside the edge": inner})
            check("pictures.%s-opaque" % name, all(p[3] == 255 for row in px for p in row), "every pixel's alpha is 255")

        # Text: ink at both scales, about four times as much at 2.
        ink = {}
        for scale in (1, 2):
            name = "text-%d" % scale
            r = res.get(name, {})
            if "width" not in r:
                check("pictures.%s" % name, False, r)
                continue
            px = pics[name]
            ink[scale] = sum(1 for row in px for p in row if p[3] == 255 and max(p[:3]) < 128)
            corner = px[0][0]
            check("pictures.%s-drawn" % name, ink[scale] > 20 and near(corner, (255, 255, 255, 255)), {"inked pixels": ink[scale], "corner": corner})
        if len(ink) == 2 and ink[1]:
            ratio = ink[2] / ink[1]
            check("pictures.text-scales", 2.5 <= ratio <= 6.0, {"inked at 1": ink[1], "inked at 2": ink[2], "ratio": round(ratio, 2)})

        r = res.get("too-large", {})
        check("pictures.too-large", r.get("kind") == "tooLarge", r)

        many = got.get("many", [])
        busy, ok = many.count("busy"), many.count("ok")
        # One slow picture rendering, 70 asked while it does: 64 wait, 6 are refused (7 if the
        # slow one had not yet started when they were asked).
        check("pictures.busy", busy in (6, 7) and busy + ok == len(many) == 70, {"busy": busy, "rendered": ok, "other": [k for k in many if k not in ("ok", "busy")],
                                                                                 "slow picture ms": got.get("slowMs"), "asked in ms": got.get("askedMs")})

        for name in PIECES:
            report("pictures.cpu.%s" % name, res.get(name))

        st = a.inspect.call("pictures")
        check("pictures.inspect", isinstance(st, dict) and len(st.get("recent", [])) == 16 and st.get("rendering") is None, {k: (v if k != "recent" else len(v)) for k, v in (st or {}).items()})
    finally:
        a.stop()
        if failures:
            print("--- %s\n%s" % (a.err_path, open(a.err_path, errors="replace").read()[-3000:]), flush=True)
    bench()
    return len(failures)


def bench():
    try:
        r = subprocess.run(["node", "--expose-gc", BENCH], cwd=KIT, capture_output=True, text=True, timeout=300, env={**os.environ, "KIT_PICTURE_TRACE": "1"})
        line = (r.stdout.strip().splitlines() or [""])[-1]
        report("pictures.bench", json.loads(line) if line.startswith("{") else {"exit": r.returncode, "stderr": r.stderr[-500:]})
        # Where the first picture's memory goes: the resident size at each of its steps.
        steps = [l.split("kit: picture ", 1)[1] for l in r.stderr.splitlines() if l.startswith("kit: picture ")]
        report("pictures.first-steps", steps[:6])
    except (subprocess.TimeoutExpired, ValueError) as e:
        report("pictures.bench", {"error": str(e)})


if __name__ == "__main__":
    sys.exit(main())
