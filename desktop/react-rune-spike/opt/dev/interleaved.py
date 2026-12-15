#!/usr/bin/env python3
"""Summary of the interleaved rounds (opt/results/il/VARIANT-CONFIG-rN.json): for each variant,
the median over rounds of each round's median, and the same CPU figures divided by Rune's view
time in that run (the same work in every variant, so a yardstick of the machine's speed at the
time), scaled back by the median view time of all runs.
    opt/dev/interleaved.py CONFIG [--out FILE]"""
import argparse, glob, json, os, re, statistics as st

ap = argparse.ArgumentParser()
ap.add_argument("config")
ap.add_argument("--dir", default="opt/results/il")
ap.add_argument("--out")
a = ap.parse_args()
runs = {}
for f in sorted(glob.glob(os.path.join(a.dir, f"*-{a.config}-r*.json"))):
    v = re.sub(rf"-{a.config}-r\d+\.json$", "", os.path.basename(f))
    runs.setdefault(v, []).append(json.load(open(f)))


def med(xs):
    xs = [x for x in xs if x is not None]
    return round(st.median(xs), 1) if xs else None


def g(r, *path):
    for p in path:
        if not isinstance(r, dict) or p not in r:
            return None
        r = r[p]
    return r


JS = {"qjs": "qjs", "jsc": "jsc"}


def js_thread(v, thr):
    for k in JS:
        if v.startswith(k):
            return thr.get(JS[k])
    if "anythread" in v or "-at-" in v or v in ("bun-exe", "node-snapshot"):
        return thr.get("main")
    if v == "libnode":
        return thr.get("rr-node")
    return thr.get("WorkerThread", thr.get("Worker"))


views = [g(r, "one_row_change_1000", "rune_view_us", "median") for rs in runs.values() for r in rs]
ref = st.median([x for x in views if x]) if any(views) else None
out = {"config": a.config, "reference_view_us": ref, "variants": {}}
print(f"| variant ({a.config}) | rounds | CPU to first frame (median of round minima / medians) | one-row CPU | JS thread | Rune view µs | one-row CPU, speed-adjusted | JS, speed-adjusted | filter narrow / widen (JS widen) | 300 mount / unmount (JS mount) | load |")
print("| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |")
for v, rs in runs.items():
    row = {}
    row["rounds"] = len(rs)
    row["cpu_first_frame_min"] = med([g(r, "startup", "cpu_ms", "min") for r in rs])
    row["cpu_first_frame_median"] = med([g(r, "startup", "cpu_ms", "median") for r in rs])
    one = [g(r, "one_row_change_1000", "process_cpu_ms", "median") for r in rs]
    js = [js_thread(v, g(r, "one_row_change_1000", "thread_cpu_ms_median") or {}) for r in rs]
    vw = [g(r, "one_row_change_1000", "rune_view_us", "median") for r in rs]
    row["one_row_cpu"] = med(one)
    row["one_row_js"] = med(js)
    row["rune_view_us"] = med(vw)
    row["one_row_cpu_adj"] = med([o * ref / w if o and w and ref else None for o, w in zip(one, vw)])
    row["one_row_js_adj"] = med([j * ref / w if j and w and ref else None for j, w in zip(js, vw)])
    row["filter_narrow"] = med([g(r, "filter_1000", "narrow", "process_cpu_ms", "median") for r in rs])
    row["filter_widen"] = med([g(r, "filter_1000", "widen", "process_cpu_ms", "median") for r in rs])
    row["filter_widen_js"] = med([js_thread(v, g(r, "filter_1000", "widen", "thread_cpu_ms_median") or {}) for r in rs])
    row["s300_mount_js"] = med([js_thread(v, g(r, "screen_300", "mount", "thread_cpu_ms_median") or {}) for r in rs])
    row["s300_mount"] = med([g(r, "screen_300", "mount", "process_cpu_ms", "median") for r in rs])
    row["s300_unmount"] = med([g(r, "screen_300", "unmount", "process_cpu_ms", "median") for r in rs])
    row["load"] = sorted(float(x) for r in rs for x in (r.get("load_before") or [])[:1])
    out["variants"][v] = row
    ld = f"{row['load'][0]}–{row['load'][-1]}" if row["load"] else "–"
    print(f"| {v} | {row['rounds']} | {row['cpu_first_frame_min']} / {row['cpu_first_frame_median']} | {row['one_row_cpu']} | {row['one_row_js']} | {row['rune_view_us']} | "
          f"{row['one_row_cpu_adj']} | {row['one_row_js_adj']} | {row['filter_narrow']} / {row['filter_widen']} ({row['filter_widen_js']}) | {row['s300_mount']} / {row['s300_unmount']} ({row['s300_mount_js']}) | {ld} |")
if a.out:
    json.dump(out, open(a.out, "w"), indent=1)
