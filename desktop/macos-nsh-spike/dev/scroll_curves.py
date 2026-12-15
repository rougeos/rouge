#!/usr/bin/env python3
"""NSH's edge bounce on macOS, computed from its constants, next to Rune's measured trace.

The in-process trace (`AXI_MODE=scroll`, dev/axinject/src/scrolltrace.rs) could not move NSH's
list on this machine: its scrolling runs on the display's frames, and the window was never on the
active Space or was occluded (see the README). So the NSH curves here are the model in
`crates/nsh-platform-macos/src/scroll.rs` (NSH 0.9.0), not a measurement:

- dragging past an edge shows a twentieth of the fingers' travel (STRETCH = 20);
- a glide that meets the edge, or a momentum that starts while stretched, becomes the spring
  x(t) = (x0 + 0.31 v t) e^(-t / 80 ms) (BOUNCE_SPEED, BOUNCE_TIME), v the fingers' speed;
- the momentum's later events move nothing.

Panel 1, Rune's gesture (results/scroll/trace-rune-bounce.json, copied from the Rune job): a 120-pt
finger pull at the top at 120 Hz, then momentum. Panel 2, a flick into the top at 12.8 pt/ms, with
the NSScrollView points NSH's source reports measuring (114 pt out at about 70 ms, a tenth of that
by 390 ms, within a point by 580 to 630 ms); those points are NSH's, not ours.

Writes results/scroll/trace-nsh-model.json and results/scroll/trace.svg.
"""
import json, math, os

SPIKE = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
OUT = os.path.join(SPIKE, "results", "scroll")
STRETCH, BOUNCE_TIME, BOUNCE_SPEED = 20.0, 0.080, 0.31


def spring(x0, v, t):
    return (x0 + BOUNCE_SPEED * v * t) * math.exp(-t / BOUNCE_TIME)


def nsh_rune_gesture():
    """Rune's gesture: began at 0, 12 x 10 pt at 120 Hz, ended, momentum from 14/120 s."""
    f = 1 / 120
    frames = []
    v = 10 / f  # the fingers' speed, pt/s: steady, so NSH's blended speed is the same
    start = 14 * f
    x0 = 12 * 10 / STRETCH
    for i in range(int(1.5 / f)):
        t = i * f
        if t <= 12 * f:
            x = min(i, 12) * 10 / STRETCH
        elif t < start:
            x = x0
        else:
            x = spring(x0, v, t - start)
        frames.append({"t": round(t, 4), "offset": round(-x, 2)})
    return frames


def nsh_flick(v=12800.0):
    f = 1 / 120
    return [{"t": round(i * f, 4), "offset": round(-spring(0, v, i * f), 2)} for i in range(int(1.0 / f))]


def settle(frames, within):
    peak = min(range(len(frames)), key=lambda i: frames[i]["offset"])
    for fr in frames[peak:]:
        if abs(fr["offset"]) <= within:
            return fr["t"]
    return None


def svg(panels, path):
    w, h, pad = 720, 300, 56
    out = [f'<svg xmlns="http://www.w3.org/2000/svg" width="{w}" height="{h * len(panels)}" font-family="sans-serif" font-size="11">',
           f'<rect width="{w}" height="{h * len(panels)}" fill="white"/>']
    for k, (title, series, tmax, ymin) in enumerate(panels):
        y0 = k * h
        sx = lambda t: pad + (t / tmax) * (w - pad - 16)
        sy = lambda o: y0 + 30 + (o / ymin) * (h - 70)
        out.append(f'<text x="{pad}" y="{y0 + 18}" font-weight="bold">{title}</text>')
        for g in range(0, 5):
            o = ymin * g / 4
            out.append(f'<line x1="{pad}" y1="{sy(o):.1f}" x2="{w - 16}" y2="{sy(o):.1f}" stroke="#eee"/>')
            out.append(f'<text x="{pad - 6}" y="{sy(o) + 4:.1f}" text-anchor="end" fill="#666">{o:.0f}</text>')
        for g in range(0, 6):
            t = tmax * g / 5
            out.append(f'<text x="{sx(t):.1f}" y="{y0 + h - 24}" text-anchor="middle" fill="#666">{t:.1f} s</text>')
        ly = y0 + 34
        for name, color, pts, dots in series:
            if dots:
                for t, o in pts:
                    out.append(f'<circle cx="{sx(t):.1f}" cy="{sy(o):.1f}" r="4" fill="{color}"/>')
            else:
                d = " ".join(f"{'M' if i == 0 else 'L'}{sx(t):.1f},{sy(o):.1f}" for i, (t, o) in enumerate(pts) if t <= tmax)
                out.append(f'<path d="{d}" fill="none" stroke="{color}" stroke-width="2"/>')
            out.append(f'<rect x="{w - 250}" y="{ly - 9}" width="10" height="10" fill="{color}"/><text x="{w - 235}" y="{ly}">{name}</text>')
            ly += 16
    out.append("</svg>")
    with open(path, "w") as f:
        f.write("\n".join(out))


if __name__ == "__main__":
    a = nsh_rune_gesture()
    b = nsh_flick()
    with open(os.path.join(OUT, "trace-rune-bounce.json")) as f:
        rune = [(fr["t"], fr["offset"]) for fr in json.load(f)["frames"] if fr.get("offset") is not None]
    appkit = [(0.0, 0.0), (0.07, -114.0), (0.39, -11.4), (0.6, -1.0)]
    doc = {"mode": "nsh-model", "notes": __doc__.strip().splitlines()[0],
           "rune_gesture": {"frames": a, "most_past_top": min(x["offset"] for x in a), "within_1pt_at": settle(a, 1.0)},
           "flick_12_8_pt_per_ms": {"frames": b, "most_past_top": min(x["offset"] for x in b), "within_1pt_at": settle(b, 1.0)},
           "rune_bounce_measured": {"most_past_top": min(o for _, o in rune)}}
    with open(os.path.join(OUT, "trace-nsh-model.json"), "w") as f:
        json.dump(doc, f, indent=1)
    svg([
        ("Rune's gesture: 120-pt pull at the top, then momentum (offset, pt)",
         [("Rune bounce mode (measured, Rune job)", "#c0392b", rune, False),
          ("NSH (model from its constants)", "#2471a3", [(x["t"], x["offset"]) for x in a], False)], 1.5, -125.0),
        ("Flick into the top at 12.8 pt/ms (offset, pt)",
         [("NSH (model from its constants)", "#2471a3", [(x["t"], x["offset"]) for x in b], False),
          ("NSScrollView, as NSH's source reports it", "#555", appkit, True)], 1.0, -125.0),
    ], os.path.join(OUT, "trace.svg"))
    print(json.dumps({k: (v if not isinstance(v, dict) else {kk: vv for kk, vv in v.items() if kk != "frames"}) for k, v in doc.items()}, indent=1))
