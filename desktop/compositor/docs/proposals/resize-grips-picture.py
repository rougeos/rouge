#!/usr/bin/env python3
"""Pictures of where a window resizes (T448, docs/proposals/resize-grips.md).

Draws a server-framed window (radius 18, bar 28, its three buttons, as
decorations.rs places them) at a display scale, pixel by pixel, and over it
the regions three rules give: the rule on main, the proposal, and macOS 27
as measured in the test VM (a model fitted to the measurement, not
macOS's code). Blue is a resize from one edge, orange the diagonal; the
window's own pixels show through. Each picture has three panels, left to
right: main, the proposal, macOS 27.

    python3 desktop/compositor/docs/proposals/resize-grips-picture.py [out folder]

writes, under build/t448-grips/ by default:
    window-1x.png, window-1.75x.png    the whole window, each device pixel 2x2
    corners-1x.png, corners-1.75x.png  its top-left and bottom-right corners,
                                       each device pixel 8x8 (1x) or 5x5

Standard library only. The curve is corners.rs's `sd_continuous`, the one
the shader cuts the window with.
"""

import math
import os
import struct
import sys
import zlib

# The window, in points.
W, H, R, BAR = 220.0, 140.0, 18.0, 28.0
BUTTONS = [(8 + 7 + 20 * i, 7 + 7) for i in range(3)]  # centres; radius 7
MARGIN = 26.0  # points of backdrop around the window


def sd_continuous(px, py, hx, hy, r):
    """corners.rs: distance to the continuous-corner outline, + outside."""
    m = min(hx, hy)
    pill = r >= m
    e = m if pill else min(1.25 * r, m)
    n = 2.14354693 if pill else 2.82842712
    qx, qy = hx - abs(px), hy - abs(py)
    vx, vy = e - qx, e - qy
    if vx <= 0 or vy <= 0 or e <= 0:
        return max(-qx, -qy)
    ax, ay = vx / e, vy / e
    f = (ax ** n + ay ** n) ** (1 / n)
    gx, gy = (ax / f) ** (n - 1), (ay / f) ** (n - 1)
    return e * (f - 1) / max(math.hypot(gx, gy), 1e-6)


def outline(x, y):
    """Signed distance from the window's visible outline (+ outside)."""
    return sd_continuous(x - W / 2, y - H / 2, W / 2, H / 2, R)


def zones(x, y, reach):
    """Which corner zone (edge bits) a point is in, by `reach` along each edge."""
    e = 0
    if x < reach:
        e |= 4
    elif x >= W - reach:
        e |= 8
    if y < reach:
        e |= 1
    elif y >= H - reach:
        e |= 2
    return e


def side(x, y):
    """The one edge nearest a point (for a band along an edge)."""
    d = {4: x, 8: W - x, 1: y, 2: H - y}
    return min(d, key=lambda k: abs(d[k]))


def rule_main(x, y):
    """The rule on main (b77a9d70): grips outside the outline only, out to
    8 pt past the rectangle; the bar's top 4 pt; the corner zone reaches
    max(1.25 r, 8) + 8 along each edge."""
    band, top_grip = 8.0, 4.0
    if not (-band <= x < W + band and -band <= y < H + band):
        return 0
    in_rect = 0 <= x < W and 0 <= y < H
    if in_rect and outline(x, y) <= 0 and not (y < top_grip):
        return 0
    reach = max(max(1.25 * R, 8.0) + band, 1.25 * R)
    e = zones(x, y, reach)
    if bin(e).count("1") == 2:
        return e
    return side(x, y)


# The proposal's values (resize-grips.md, section 5).
OUT, INSIDE, CORNER_INSIDE, CORNER_MIN = 4.0, 3.0, 6.0, 12.0


def rule_proposal(x, y):
    """A band from the visible outline: OUT outside it, INSIDE inside it;
    in each corner's square (the curve's span along each edge, at least
    CORNER_MIN), the diagonal, from CORNER_INSIDE inside the curve out to
    OUT past it, and the whole notch."""
    d = outline(x, y)
    in_rect = 0 <= x < W and 0 <= y < H
    reach = max(1.25 * R, CORNER_MIN)
    e = zones(x, y, reach)
    if bin(e).count("1") == 2:
        if -CORNER_INSIDE <= d <= OUT or (in_rect and d > 0):
            return e
        return 0
    if -INSIDE <= d <= OUT:
        return side(x, y)
    return 0


def rule_macos(x, y):
    """macOS 27.0.1 as measured (resize-grips.md, section 2): along an edge
    3.5 pt outside to 3 pt inside the rectangle's edge; at a corner a square
    from 3 pt outside to 16 pt in along each edge, cut where i + j > 21."""
    for (cx, cy, ex, ey) in ((0, 0, 4, 1), (W, 0, 8, 1), (0, H, 4, 2), (W, H, 8, 2)):
        # i, j: points in from the corner along each edge, + into the window.
        i = x - cx if cx == 0 else cx - x
        j = y - cy if cy == 0 else cy - y
        if -3.0 <= i <= 16.0 and -3.0 <= j <= 16.0 and i + j <= 21.0:
            return ex | ey
    if -3.5 <= x < 3.0 or W - 3.0 <= x < W + 3.5:
        if 0 <= y < H:
            return 4 if x < W / 2 else 8
    if -3.5 <= y < 3.0 or H - 3.0 <= y < H + 3.5:
        if 0 <= x < W:
            return 1 if y < H / 2 else 2
    return 0


RULES = (rule_main, rule_proposal, rule_macos)

BACKDROP = (92, 110, 138)
BODY = (246, 246, 246)
BARC = (232, 232, 234)
BUTTONC = [(255, 95, 87), (254, 188, 46), (40, 200, 64)]
EDGE = (40, 110, 255)
DIAG = (255, 140, 0)


def mix(a, b, t):
    return tuple(round(a[k] * (1 - t) + b[k] * t) for k in range(3))


def window_pixel(x, y):
    """The window and its shadow over the backdrop, at a point."""
    d = outline(x, y)
    shadow = 0.0
    if d > 0:
        dy = outline(x, y - 4)  # the shadow falls 4 pt down
        shadow = 0.35 * math.exp(-max(dy, 0) / 7.0)
    c = mix(BACKDROP, (0, 0, 0), shadow)
    cover = max(0.0, min(1.0, 0.5 - d))
    if cover > 0:
        w = BARC if y < BAR else BODY
        for k, (bx, by) in enumerate(BUTTONS):
            bd = math.hypot(x - bx, y - by) - 7
            if bd < 0.5:
                w = mix(w, BUTTONC[k], max(0.0, min(1.0, 0.5 - bd)))
        if abs(y - BAR) < 0.5:
            w = mix(w, (200, 200, 204), 1.0)
        c = mix(c, w, cover)
    return c


def picture(scale, zoom, area):
    """Rows of pixels for three panels of `area` (x0, y0, x1, y1, in points
    from the window's corner), drawn at `scale`, each device pixel `zoom`."""
    x0, y0, x1, y1 = area
    pw, ph = math.ceil((x1 - x0) * scale), math.ceil((y1 - y0) * scale)
    gap = 6
    rows = []
    for py in range(ph):
        line = []
        for k, rule in enumerate(RULES):
            if k:
                line += [(255, 255, 255)] * gap
            for px in range(pw):
                x, y = x0 + (px + 0.5) / scale, y0 + (py + 0.5) / scale
                c = window_pixel(x, y)
                e = rule(x, y)
                # A frame's buttons come before its grips (window_hit).
                on_button = any(math.hypot(x - bx, y - by) < 7 for bx, by in BUTTONS)
                if e and not on_button:
                    c = mix(c, DIAG if bin(e).count("1") == 2 else EDGE, 0.55)
                line += [c] * zoom
        for _ in range(zoom):
            rows.append(line)
    return rows


def stack(*parts, gap=12):
    w = max(len(p[0]) for p in parts)
    rows = []
    for i, p in enumerate(parts):
        if i:
            rows += [[(255, 255, 255)] * w for _ in range(gap)]
        rows += [r + [(255, 255, 255)] * (w - len(r)) for r in p]
    return rows


def write_png(path, rows):
    h, w = len(rows), len(rows[0])
    raw = b"".join(b"\0" + bytes(v for px in r for v in px) for r in rows)

    def chunk(t, d):
        return struct.pack(">I", len(d)) + t + d + struct.pack(">I", zlib.crc32(t + d) & 0xFFFFFFFF)

    with open(path, "wb") as f:
        f.write(b"\x89PNG\r\n\x1a\n" + chunk(b"IHDR", struct.pack(">IIBBBBB", w, h, 8, 2, 0, 0, 0))
                + chunk(b"IDAT", zlib.compress(raw, 9)) + chunk(b"IEND", b""))


def main():
    out = sys.argv[1] if len(sys.argv) > 1 else os.path.join("build", "t448-grips")
    os.makedirs(out, exist_ok=True)
    whole = (-MARGIN, -MARGIN, W + MARGIN, H + MARGIN)
    tl = (-14.0, -14.0, 34.0, 34.0)
    br = (W - 34.0, H - 34.0, W + 14.0, H + 14.0)
    for scale, name, zoom in ((1.0, "1x", 8), (1.75, "1.75x", 5)):
        write_png(os.path.join(out, f"window-{name}.png"), picture(scale, 2, whole))
        write_png(os.path.join(out, f"corners-{name}.png"), stack(picture(scale, zoom, tl), picture(scale, zoom, br)))
        print(os.path.join(out, f"window-{name}.png"), os.path.join(out, f"corners-{name}.png"))


if __name__ == "__main__":
    main()
