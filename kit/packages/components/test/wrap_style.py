#!/usr/bin/env python3
"""`text-balance` and `text-pretty` (T1602), read from what test/app/wrapStyle.tsx draws off screen.

- `wrap-style.<case>`: a text that asks for balanced or pretty lines is the same picture as the lines it
  must take, written out one by one: set to the start, the center and the end, with soft hyphens, from
  right to left, in two paragraphs, with a limit of lines it stays under, in a box that takes its
  text's width. A text that is cut, one of more than six lines and one that took the class back
  are the same picture as without it, and so is a text that never asked.
- `....widths.no-more-lines`: from 100 to 420 pt wide, 4 pt apart, neither way takes another number of
  lines than the text without it, and none goes past its box.
- `....widths.stands-still`: a balanced text has the same lines at every width that needs as many.
- `....widths.no-lone-word`: a pretty text's last line is never its last word alone.
- `....window` (Linux): the same in a window, while a box is made wider step by step.
- `....tooltip`, `....reason` (Linux): a tooltip, and why a field is refused, are as wide as the longer
  of their two lines.
The pictures are kept in tests/results/wrap-style. No input is posted.
  python3 packages/components/test/wrap_style.py"""
import base64, json, os, struct, subprocess, sys, time, zlib

HERE = os.path.dirname(os.path.abspath(__file__))
KIT = os.path.abspath(os.path.join(HERE, "..", "..", ".."))
sys.path.insert(0, os.path.join(KIT, "tests", "conformance"))
sys.path.insert(0, os.path.join(KIT, "tests", "lib"))
sys.path.insert(0, HERE)
from verdicts import check, failures  # noqa: E402

CLI = os.path.join(KIT, "packages", "cli", "node", "cli.mjs")
BUNDLE = os.path.join(HERE, "app", "dist", "wrapStyle.mjs")
SHOTS = os.path.join(KIT, "tests", "results", "wrap-style")
OUT = os.path.join(SHOTS, "drawn.json")
LINE = 17
# Wider than the text's last word (28 pt), narrower than its last two (57 pt).
TWO_WORDS = 45


def drawn():
    """What the app drew off screen."""
    if os.path.exists(OUT):
        os.remove(OUT)
    log = os.path.join(SHOTS, "app.log")
    with open(log, "w") as err:
        app = subprocess.Popen([os.environ.get("KIT_NODE", "node"), CLI, "start", "--bundle", BUNDLE, "--size", "520x380"], cwd=KIT,
                               env=dict(os.environ, WRAP_STYLE_OUT=OUT), stdout=err, stderr=err)
    try:
        end = time.time() + 60
        while not os.path.exists(OUT):
            if app.poll() is not None or time.time() > end:
                raise RuntimeError(f"nothing drawn (exit {app.poll()}): {open(log, errors='replace').read()[-800:]}")
            time.sleep(0.05)
        return json.load(open(OUT))
    finally:
        app.kill()
        app.wait()


def save(name, picture):
    raw, w = bytearray(base64.b64decode(picture["pixels"])), picture["width"]
    raw[0::4], raw[2::4] = raw[2::4], raw[0::4]
    rows = b"".join(b"\0" + raw[i:i + 4 * w] for i in range(0, len(raw), 4 * w))
    with open(os.path.join(SHOTS, f"{name}.png"), "wb") as f:
        f.write(b"\x89PNG\r\n\x1a\n")
        head = struct.pack(">IIBBBBB", w, len(raw) // 4 // w, 8, 6, 0, 0, 0)
        for kind, body in ((b"IHDR", head), (b"IDAT", zlib.compress(rows, 1)), (b"IEND", b"")):
            f.write(struct.pack(">I", len(body)) + kind + body + struct.pack(">I", zlib.crc32(kind + body)))


def lines(p):
    return round((p["bottom"] + 5) / LINE)


def cases(got):
    for name, c in got.items():
        save(name, c["got"])
        save(f"{name}-want", c["want"])
        size = {k: [c[k]["right"], c[k]["bottom"]] for k in ("got", "want")}
        check(f"wrap-style.{name}", c["got"]["sum"] == c["want"]["sum"] and c["want"]["bottom"] > 0, size)


def widths(got):
    many = [w["width"] for w in got if len({lines(w[k]) for k in ("unasked", "balance", "pretty")}) != 1]
    past = [w["width"] for w in got if max(w[k]["right"] for k in ("balance", "pretty")) > w["width"] + 0.5]
    counts = sorted({lines(w["unasked"]) for w in got})
    check("wrap-style.widths.no-more-lines", not many and not past and len(counts) > 3, {"another number at": many, "past the box at": past, "lines": counts})
    looks, plain = {}, {}
    for w in got:
        looks.setdefault(lines(w["unasked"]), set()).add(w["balance"]["sum"])
        plain.setdefault(lines(w["unasked"]), set()).add(w["unasked"]["sum"])
    check("wrap-style.widths.stands-still", all(len(s) == 1 for s in looks.values()) and any(len(s) > 1 for s in plain.values()),
          {"looks by lines": {n: len(s) for n, s in looks.items()}, "unasked": {n: len(s) for n, s in plain.items()}})
    lone = {k: [w["width"] for w in got if w[k]["last"] < TWO_WORDS] for k in ("unasked", "pretty")}
    check("wrap-style.widths.no-lone-word", lone["unasked"] and not lone["pretty"], lone)


def window():
    from kitapp import App, find
    from truncate_middle import differing, is_inked
    import caret as C
    a = App(bundle=BUNDLE, size="520x380", n=64, env={"WRAP_STYLE_OUT": os.path.join(SHOTS, "window.json")})
    seen = {}
    try:
        a.wait_first_frame()
        a.wait_sockets()
        for width in range(240, 340, 4):
            a.inspect.idle(5)
            pictures = []
            for id in ("ws-box", "ws-want-box"):
                path = os.path.join(SHOTS, f"window-{id}.png")
                a.inspect.call("snapshot", path=path, id=id)
                pictures.append(C.read_png(path))
            seen[width] = differing(*pictures) if is_inked(pictures[1]) else "nothing drawn"
            a.action("ws-wider")
        a.inspect.idle(5)
        a.inspect.snapshot(os.path.join(SHOTS, "window.png"))
        small, tip, field = (find(a.tree(), id)["bounds"] for id in ("ws-small-want", "ws-tip-tip", "ws-field"))
    finally:
        a.stop()
    check("wrap-style.window", set(seen.values()) == {0}, {"pixels that differ": {w: d for w, d in seen.items() if d} or 0, "widths": len(seen)})
    want = [small[2] + 16, small[3] + 8]
    check("wrap-style.tooltip", all(abs(a - b) <= 1 for a, b in zip(tip[2:], want)), {"size": tip[2:], "want": want})
    # The reason is in no tree: its edge is read from the picture, in the row through its middle. It has
    # the padding, and its sign with the gap.
    _, _, rows = C.read_png(os.path.join(SHOTS, "window.png"))[:3]
    row = rows[round(field[1] + field[3] + 4 + want[1] / 2)]
    edge = max((x + 1 for x, px in enumerate(row) if max(abs(px[i] - row[-1][i]) for i in range(3)) > 12), default=0)
    check("wrap-style.reason", abs(edge - field[0] - small[2] - 36) <= 1.5, {"width": edge - field[0], "want": small[2] + 36})


def main():
    os.makedirs(SHOTS, exist_ok=True)
    subprocess.run([os.environ.get("KIT_NODE", "node"), CLI, "build", "--entry", "wrapStyle.tsx", "--css", "app.css", "--out", "dist/wrapStyle.mjs"],
                   cwd=os.path.join(HERE, "app"), check=True, timeout=60, stdout=subprocess.DEVNULL)
    got = drawn()
    cases(got["cases"])
    widths(got["widths"])
    if sys.platform != "darwin":
        window()
    sys.exit(1 if failures else 0)


if __name__ == "__main__":
    main()
