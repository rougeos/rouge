#!/usr/bin/env python3
"""Plots results/scroll/trace-*.json (offset against time) as one small SVG, no dependencies.

    dev/plot_trace.py results/scroll
"""
import json, os, sys

d = sys.argv[1]
series = []
for name, colour in (("rune", "#8a8a8a"), ("bounce", "#d0453b"), ("appkit", "#2f6fd6")):
    p = os.path.join(d, f"trace-{name}.json")
    if os.path.exists(p):
        fr = json.load(open(p))["frames"]
        series.append((name, colour, [(f["t"], f["offset"]) for f in fr if f.get("offset") is not None], fr))
W, H, L, B = 720, 320, 56, 40
tmax = max(t for _, _, pts, _ in series for t, _ in pts)
vmin = min(min(v for _, v in pts) for _, _, pts, _ in series)
vmin = min(vmin, -10)
sx = lambda t: L + (W - L - 16) * t / tmax
sy = lambda v: 16 + (H - B - 16) * (v - 0) / (vmin - 0) if vmin else 16
out = [f'<svg xmlns="http://www.w3.org/2000/svg" width="{W}" height="{H}" font-family="sans-serif" font-size="11">',
       f'<rect width="{W}" height="{H}" fill="white"/>',
       f'<line x1="{L}" y1="{sy(0)}" x2="{W-16}" y2="{sy(0)}" stroke="#ccc"/>']
for v in range(0, int(vmin) - 1, -25):
    out.append(f'<text x="{L-6}" y="{sy(v)+4}" text-anchor="end" fill="#666">{v}</text>')
    out.append(f'<line x1="{L}" y1="{sy(v)}" x2="{W-16}" y2="{sy(v)}" stroke="#eee"/>')
for i in range(0, int(tmax * 10) + 1, 2):
    t = i / 10
    out.append(f'<text x="{sx(t)}" y="{H-B+16}" text-anchor="middle" fill="#666">{t:.1f}</text>')
# Shade the finger and momentum phases of the trace (from the first series' events).
fr = series[0][3]
def span(pred):
    ts = [f["t"] for f in fr if pred(f)]
    return (min(ts), max(ts)) if ts else None
for (a, b), label, fill in ((span(lambda f: f["t"] < 0.13 and f.get("dy") is not None), "finger", "#f3f3f3"),
                            (span(lambda f: f["t"] >= 0.13 and f.get("dy") is not None), "AppKit momentum events", "#f8f4ea")):
    out.insert(3, f'<rect x="{sx(a)}" y="16" width="{sx(b)-sx(a)}" height="{H-B-16}" fill="{fill}"/>')
    out.append(f'<text x="{(sx(a)+sx(b))/2}" y="28" text-anchor="middle" fill="#888">{label}</text>')
y0 = 44
for name, colour, pts, _ in series:
    path = " ".join(f"{'M' if i == 0 else 'L'}{sx(t):.1f},{sy(v):.1f}" for i, (t, v) in enumerate(pts))
    out.append(f'<path d="{path}" fill="none" stroke="{colour}" stroke-width="2"/>')
    out.append(f'<text x="{W-170}" y="{y0}" fill="{colour}">{ {"rune": "Rune as shipped (macOS)", "bounce": "Rune, trackpad_momentum(true)", "appkit": "NSScrollView"}[name] }</text>')
    y0 += 14
out.append(f'<text x="{L}" y="{H-6}" fill="#444">time (s); offset past the top edge (pt, negative = pulled past it); same synthetic flick, 120 Hz virtual clock</text>')
out.append("</svg>")
open(os.path.join(d, "trace.svg"), "w").write("\n".join(out))
print("wrote", os.path.join(d, "trace.svg"))
