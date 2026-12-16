#!/usr/bin/env python3
"""Reads the scroll traces (results/scroll/<app>-<gesture>-<run>.json, from vmt scrolltrace),
computes the numbers per gesture and app, and draws one SVG per gesture with the four apps'
curves (run 1). Offsets are distance from the top in points; negative = pulled past the top.

    scroll_analyze.py RESULTS_DIR   -> RESULTS_DIR/summary.json, summary.md, <gesture>.svg
"""
import glob, json, os, statistics, sys

d = sys.argv[1]
APPS = [("axref-scroll", "AppKit NSScrollView", "#257de0"), ("rune-scroll", "Rune as shipped", "#f47230"),
        ("rune-bounce", "Rune, own bounce", "#00b894"), ("nsh", "Native Shell", "#f2a600")]
GESTURES = ["drag-top", "flick-top", "flick-mid", "wheel-down", "key-pagedown", "key-down"]


def load(app, g, run):
    # Rune's outside tree updates row frames only every 0.25-1.25 s while scrolling, so Rune's
    # curves come from its own tree (rune_trace.py, results/scroll-rune/) when that exists.
    p = os.path.join(os.path.dirname(d.rstrip("/")), "scroll-rune", f"{app}-{g}-{run}.json")
    if not os.path.exists(p):
        p = os.path.join(d, f"{app}-{g}-{run}.json")
    if not os.path.exists(p):
        return None
    j = json.load(open(p))
    s = [(x["t"], x["offset"]) for x in j["samples"]]
    ev = j.get("events", [])
    return s, ev


def settle_time(s, t_from, target=None, tol=0.5, hold=0.1):
    """First time after t_from from which the offset stays within tol of its final value (or target)."""
    final = s[-1][1] if target is None else target
    t_set = None
    for t, o in s:
        if t < t_from:
            continue
        if abs(o - final) <= tol:
            if t_set is None:
                t_set = t
        else:
            t_set = None
    return t_set


def metrics(app, g, run):
    r = load(app, g, run)
    if not r:
        return None
    s, ev = r
    if len(s) < 5:
        return {"samples": len(s)}
    t_ev0 = ev[0]["t"] if ev else 0
    finger_end = max((e["t"] for e in ev if e.get("phase") == 4), default=t_ev0)
    mom_end = max((e["t"] for e in ev if e.get("momentum") == 3), default=None)
    o0 = s[0][1]
    m = {"samples": len(s), "rate_hz": round(len(s) / (s[-1][0] - s[0][0]), 0), "start": round(o0, 1), "end": round(s[-1][1], 1)}
    if g == "drag-top":
        peak = min(o for _, o in s)
        at_release = min((abs(t - finger_end), o) for t, o in s)[1]
        st = settle_time(s, finger_end, target=0.0)
        m.update({"peak_overshoot_pt": round(-peak, 1), "at_release_pt": round(-at_release, 1),
                  "settle_after_release_s": round(st - finger_end, 3) if st else None})
    elif g == "flick-top":
        peak = min(o for _, o in s)
        cross = next((t for t, o in s if o <= 0), None)
        st = settle_time(s, cross or finger_end, target=0.0)
        m.update({"peak_overshoot_pt": round(-peak, 1), "reached_top_s": round(cross - t_ev0, 3) if cross else None,
                  "settle_after_top_s": round(st - cross, 3) if (st and cross) else None})
    elif g == "flick-mid":
        at_lift = min((abs(t - finger_end), o) for t, o in s)[1]
        st = settle_time(s, finger_end)
        m.update({"finger_distance_pt": round(at_lift - o0, 1), "coast_distance_pt": round(s[-1][1] - at_lift, 1),
                  "coast_duration_s": round(st - finger_end, 3) if st else None,
                  "momentum_events_s": round(mom_end - finger_end, 3) if mom_end else None})
    else:
        st = settle_time(s, t_ev0)
        m.update({"distance_pt": round(s[-1][1] - o0, 1), "duration_s": round(st - t_ev0, 3) if st else None})
    return m


summary = {}
for g in GESTURES:
    for app, _, _ in APPS:
        runs = [metrics(app, g, r) for r in (1, 2, 3)]
        summary.setdefault(g, {})[app] = [x for x in runs if x]
json.dump(summary, open(os.path.join(d, "summary.json"), "w"), indent=1)


def med(vals):
    v = [x for x in vals if x is not None]
    return round(statistics.median(v), 3) if v else None


lines = []
keys = {"drag-top": ["peak_overshoot_pt", "at_release_pt", "settle_after_release_s"],
        "flick-top": ["peak_overshoot_pt", "reached_top_s", "settle_after_top_s"],
        "flick-mid": ["finger_distance_pt", "coast_distance_pt", "coast_duration_s"],
        "wheel-down": ["distance_pt", "duration_s"], "key-pagedown": ["distance_pt", "duration_s"], "key-down": ["distance_pt", "duration_s"]}
for g in GESTURES:
    lines.append(f"\n### {g}\n\n| App | " + " | ".join(keys[g]) + " | runs | sample rate (Hz) |")
    lines.append("|---" * (len(keys[g]) + 3) + "|")
    for app, label, _ in APPS:
        rs = summary[g][app]
        if not rs:
            lines.append(f"| {label} | " + " | ".join("–" for _ in keys[g]) + " | 0 | – |")
            continue
        vals = [med([r.get(k) for r in rs]) for k in keys[g]]
        lines.append(f"| {label} | " + " | ".join("–" if v is None else str(v) for v in vals) +
                     f" | {len(rs)} | {med([r.get('rate_hz') for r in rs])} |")
open(os.path.join(d, "summary.md"), "w").write("\n".join(lines) + "\n")
print("\n".join(lines))

# One SVG per trackpad gesture, run 1 of each app.
for g in ["drag-top", "flick-top", "flick-mid"]:
    curves = []
    for app, label, col in APPS:
        r = load(app, g, 1)
        if r:
            curves.append((label, col, r[0], r[1]))
    if not curves:
        continue
    t0s = [ (c[3][0]["t"] if c[3] else c[2][0][0]) for c in curves]
    pts = [[(t - t0, o) for t, o in c[2]] for c, t0 in zip(curves, t0s)]
    tmax = max(p[-1][0] for p in pts)
    if g == "flick-mid":
        pts = [[(t, o - p[0][1]) for t, o in p] for p in pts]
    omin = min(min(o for _, o in p) for p in pts); omax = max(max(o for _, o in p) for p in pts)
    if g == "flick-top":
        omax = min(omax, 300)
    W, H, L, R, TP, B = 760, 440, 60, 20, 30, 56
    def X(t): return L + (W - L - R) * (t / tmax)
    def Y(o): return TP + (H - TP - B) * (1 - (max(min(o, omax), omin) - omin) / ((omax - omin) or 1))
    svg = [f'<svg xmlns="http://www.w3.org/2000/svg" width="{W}" height="{H}" font-family="sans-serif" font-size="12">',
           f'<rect width="{W}" height="{H}" fill="white"/>',
           f'<text x="{L}" y="18" font-size="14">{g}: offset (pt) against time (s), real trackpad-phase events</text>',
           f'<text x="{L}" y="{H-6}" fill="#666">Run 1 of 3. AppKit and Native Shell sampled through accessibility, Rune in-app; negative offset = past the top. macOS test VM.</text>']
    step = next(v for v in (10, 20, 50, 100, 200, 500, 1000) if (omax - omin) / v <= 7)
    for k in range(int(omin // step), int(omax // step) + 2):
        o = k * step
        if o < omin or o > omax:
            continue
        svg.append(f'<line x1="{L}" x2="{W-R}" y1="{Y(o):.1f}" y2="{Y(o):.1f}" stroke="#e6e6e6"/><text fill="#666" x="{L-6}" y="{Y(o)+4:.1f}" text-anchor="end">{o:.0f}</text>')
    for k in range(int(tmax) + 1):
        svg.append(f'<line y1="{TP}" y2="{H-B}" x1="{X(k):.1f}" x2="{X(k):.1f}" stroke="#f0f0f0"/><text fill="#666" x="{X(k):.1f}" y="{H-B+16}" text-anchor="middle">{k}</text>')
    if omin < 0 < omax:
        svg.append(f'<line x1="{L}" x2="{W-R}" y1="{Y(0):.1f}" y2="{Y(0):.1f}" stroke="#999"/>')
    for (label, col, _, _), p in zip(curves, pts):
        path = " ".join(f"{X(t):.1f},{Y(o):.1f}" for t, o in p)
        svg.append(f'<polyline fill="none" stroke="{col}" stroke-width="2" stroke-linejoin="round" points="{path}"/>')
    for i, (label, col, _, _) in enumerate(curves):
        svg.append(f'<rect x="{W-210}" y="{H-B-80+i*18}" width="12" height="3" fill="{col}"/><text x="{W-192}" y="{H-B-75+i*18}">{label}</text>')
    svg.append("</svg>")
    open(os.path.join(d, f"{g}.svg"), "w").write("\n".join(svg))
