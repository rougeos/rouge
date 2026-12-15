#!/usr/bin/env python3
"""One Markdown row per results file of the optimisation round (opt/results/*.json written by
bench_opt.py): memory, start-up, interactions, idle. Every figure in opt/README.md's tables comes
from here.     opt/dev/summarize_opt.py [GLOB...]   (default: all s*.json)"""
import glob, json, os, sys

HERE = os.path.dirname(os.path.abspath(__file__))
RES = os.path.join(os.path.dirname(HERE), "results")


def g(r, *p):
    for k in p:
        if not isinstance(r, dict) or k not in r:
            return None
        r = r[k]
    return r


def f(x, nd=0):
    return "–" if x is None else (f"{x:.{nd}f}" if isinstance(x, (int, float)) else str(x))


def mb(kb):
    return None if kb is None else kb / 1024


COLS = ["file", "PSS 1 app 800", "2nd/3rd 800", "PSS 1 app 1080", "2nd/3rd 1080", "JS heap MB", "threads",
        "CPU 1st frame min/med", "wall min/med", "1-row CPU med (JS thr)", "toggle CPU med", "filter narrow/widen",
        "300 mount", "renders 1-row/300", "idle wake/s", "load"]


def js_thread(variant, threads):
    """The thread that runs the app's JavaScript in each design."""
    if "qjs" in variant:
        return "qjs"
    if "jsc" in variant:
        return "jsc"
    if "anythread" in variant or "-at-" in variant or variant in ("bun-exe", "node-snapshot"):
        return "main"
    if variant == "libnode":
        return "rr-node"
    return "WorkerThread" if "WorkerThread" in threads else "Worker"


def row(name, r):
    m8, m10 = g(r, "memory", "800x600"), g(r, "memory", "1920x1080")
    def marg(m):
        return "–" if not m else f'{f(mb(m.get("marginal_kb_2")))} / {f(mb(m.get("marginal_kb_3")))}'
    one = g(r, "one_row_change_1000")
    js = g(one, "thread_cpu_ms_median", js_thread(r.get("variant", ""), g(one, "thread_cpu_ms_median") or {})) if one else None
    heap = g(m8, "js_heap_bytes")
    return [name,
            f(mb(g(m8, "pss_kb_1"))), marg(m8), f(mb(g(m10, "pss_kb_1"))), marg(m10),
            f(heap / 1e6, 1) if heap and heap > 0 else "–", f(g(m8, "threads_1")),
            f'{f(g(r, "startup", "cpu_ms", "min"))} / {f(g(r, "startup", "cpu_ms", "median"))}',
            f'{f(g(r, "startup", "wall_ms", "min"))} / {f(g(r, "startup", "wall_ms", "median"))}',
            f'{f(g(one, "all_threads_cpu_ms", "median"), 1)} ({f(js, 1)})' if one else "–",
            f(g(r, "toggle_task", "all_threads_cpu_ms", "median"), 1),
            f'{f(g(r, "filter_1000", "narrow", "all_threads_cpu_ms", "median"))} / {f(g(r, "filter_1000", "widen", "all_threads_cpu_ms", "median"))}',
            f(g(r, "screen_300", "mount", "all_threads_cpu_ms", "median")),
            f'{f(g(one, "component_renders", "median"))} / {f(g(r, "screen_300", "mount", "component_renders", "median"))}',
            f(g(r, "idle", "wakeups_per_s"), 1),
            f'{(r.get("load_before") or ["?"])[0]}–{(r.get("load_after") or ["?"])[0]}']


if __name__ == "__main__":
    pats = sys.argv[1:] or ["s*.json"]
    files = sorted({p for pat in pats for p in glob.glob(os.path.join(RES, pat))})
    print("| " + " | ".join(COLS) + " |")
    print("|" + " --- |" * len(COLS))
    for p in files:
        r = json.load(open(p))
        if "variant" not in r:
            continue
        print("| " + " | ".join(row(os.path.basename(p)[:-5], r)) + " |")
