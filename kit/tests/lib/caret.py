"""The text caret, read from pictures: the caret's cycle from the design tokens, and where the
caret is in a picture of its field (kit/docs/caret.md).

The checks that use it compare what is drawn with the cycle the tokens describe, allowing for the
time a picture takes: a picture taken between t0 and t1 seconds after the last key may show any
opacity the cycle takes in that window (widened by `slack`), so a loaded machine makes a check
looser, never wrong."""
import os, re

KIT = os.path.abspath(os.path.join(os.path.dirname(__file__), "..", ".."))


def read_png(path):
    """(width, height, rows of (r, g, b, a) tuples) for a PNG."""
    from PIL import Image
    im = Image.open(path).convert("RGBA")
    w, h = im.size
    px = list(im.getdata())
    return w, h, [px[y * w:(y + 1) * w] for y in range(h)]


def tokens():
    """The --caret-* tokens of kit/design/theme.css, as numbers (px, seconds, counts)."""
    css = open(os.path.join(KIT, "design", "theme.css")).read()
    out = {}
    for name, v in re.findall(r"--caret-([a-z-]+):\s*([^;]+);", css):
        v = v.strip()
        if v.endswith("ms"):
            out[name] = float(v[:-2]) / 1000
        elif v.endswith("px"):
            out[name] = float(v[:-2])
        elif v.endswith("em"):
            out[name] = v
            out[name + "-em"] = float(v[:-2])
        else:
            try:
                out[name] = float(v)
            except ValueError:
                out[name] = v
    return out


def opacity_at(t, k=None):
    """The caret's opacity t seconds after the last activity (the core's CaretBlink::opacity_at)."""
    k = k or tokens()
    on, fo, off, fi, n = k["on"], k["fade-out"], k["off"], k["fade-in"], int(k["fade-steps"])
    hold, period = fi + on, on + fo + off + fi
    if t < hold:
        return 1.0
    pos = (t - hold) % period
    level = lambda into, length: min(max(int(into // (length / n)), 0), n - 1) / n
    if pos < fo:
        return 1.0 - level(pos, fo)
    pos -= fo
    if pos < off:
        return 0.0
    pos -= off
    if pos < fi:
        return level(pos, fi)
    return 1.0


def possible(t0, t1, k=None, step=0.002):
    """Every opacity the cycle takes between t0 and t1 seconds after the last activity."""
    k = k or tokens()
    seen, t = set(), max(t0, 0.0)
    while t <= t1:
        seen.add(opacity_at(t, k))
        t += step
    seen.add(opacity_at(max(t1, 0.0), k))
    return seen


def find_caret(rows, bg, min_run, max_run, edge=6):
    """The caret's columns in a picture of its field: the columns, away from the field's edges
    (its border and focus ring), holding a vertical run of non-background pixels between
    `min_run` and `max_run` tall (glyphs are shorter than the line box)."""
    h, w = len(rows), len(rows[0])
    cols = []
    for x in range(edge, w - edge):
        run = best = 0
        for y in range(h):
            if max(abs(rows[y][x][i] - bg[i]) for i in range(3)) > 24:
                run += 1
                best = max(best, run)
            else:
                run = 0
        if min_run <= best <= max_run:
            cols.append(x)
    return cols


def column_span(rows, x, bg, edge=3):
    """(top, bottom) rows of the non-background run in column x, away from the field's edges."""
    ys = [y for y in range(edge, len(rows) - edge) if max(abs(rows[y][x][i] - bg[i]) for i in range(3)) > 8]
    return (ys[0], ys[-1]) if ys else None


def coverage(px, bg, ink):
    """How much of `ink` over `bg` the pixel shows (0 to 1), from the channel that differs most."""
    i = max(range(3), key=lambda c: abs(ink[c] - bg[c]))
    span = ink[i] - bg[i]
    return 0.0 if span == 0 else max(0.0, min(1.0, (px[i] - bg[i]) / span))
