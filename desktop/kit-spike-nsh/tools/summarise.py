#!/usr/bin/env python3
"""Summarises results/bench-*.jsonl in desktop/bench's shape: medians of warm runs, MB = 1024 kB."""
import glob, json, os, statistics, sys

here = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
files = sys.argv[1:] or sorted(glob.glob(os.path.join(here, "results", "bench-*.jsonl")))
for f in files:
    recs = [json.loads(l) for l in open(f) if l.strip()]
    print(f"\n## {os.path.basename(f)}")
    st = {}
    for r in recs:
        if r.get("kind") == "startup" and not r.get("warmup") and "error" not in r:
            st.setdefault((r["app"], r["config"]), []).append(r)
    for (a, c), rs in st.items():
        ff = statistics.median(x["first_frame_ms"] for x in rs)
        cpu = statistics.median(x["cpu_ff_ms_sched"] for x in rs)
        print(f"startup {a:15} {c:8} n={len(rs):2} first-frame {ff:7.1f} ms  cpu-to-ff {cpu:7.1f} ms (min {min(x['cpu_ff_ms_sched'] for x in rs):.1f})  buffer {rs[0]['first_buffer_size']}")
    for r in recs:
        if r.get("kind") == "memory":
            if "error" in r:
                print("memory ERROR", r["app"], r["config"], r["error"][:200])
                continue
            extra = ""
            if r["instance"] == 1:
                extra = f" idle {r['idle_cpu_pct_sched']}% {r['idle_ctx_switches_per_s']} wake/s libs {len(r.get('libs', []))}"
            print(f"memory  {r['app']:15} {r['config']:8} #{r['instance']} PSS {r['pss_kb']/1024:6.1f} MB  marginal {r['marginal_pss_kb']/1024:6.1f}  RSS {r['rss_kb']/1024:6.1f}  USS {r['uss_kb']/1024:6.1f}  threads {r['threads']}  rect {r['window_rect']} geom {r['window_geometry']}{extra}")
        if r.get("kind") == "rows":
            if "error" in r:
                print("rows ERROR", r["app"], r["config"], r["error"][:200])
                continue
            print(f"rows    {r['app']:15} {r['config']:8} {r['cpu_ms_per_update']:7.2f} ms CPU per one-row change ({r['updates']} updates, {r['secs']} s)  threads {r['threads']}")
    loads = [float(r["load"][0]) for r in recs if "load" in r]
    if loads:
        print(f"load average (1 min) during the run: {min(loads):.2f} to {max(loads):.2f}")
