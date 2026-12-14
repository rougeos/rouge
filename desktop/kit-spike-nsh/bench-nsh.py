#!/usr/bin/env python3
"""desktop/bench's method applied to NSH: imports desktop/bench/bench.py unchanged and adds the NSH
apps to its table, so the numbers drop into the same tables.

    bench-nsh.py prep
    bench-nsh.py startup|memory|rows [--apps a,b] [--configs default,single] [--size WxH] [--runs N] --out FILE
    bench-nsh.py anim --out FILE      (NSH's own frame counter: NSH_FPS=1 logs one line a second)

Apps (packaged with `nsh package --target linux`, release runners, under $NSH_PKG):
- nsh-min:        a label and a button (the TSX template app), prebuilt-runtime package
- nsh-tasks:      the demo with the kit-sqlite nshm on its Tasks screen (virtualised <List>)
- nsh-tasks-each: the same with every row rendered (<Each>), as the other spikes' lists are
All run with GSK_RENDERER=cairo (GTK's CPU renderer) unless NSH_GSK overrides it.
"""
import os, sqlite3, shutil, subprocess, sys, time, json, re

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(HERE, "..", "bench"))
import bench  # noqa: E402

PKG = os.environ.get("NSH_PKG", os.path.expanduser("~/nsh/pkg"))
GSK = os.environ.get("NSH_GSK", "cairo")
_orig_apps = bench.apps


def apps(db=None, tab="tasks"):
    d = db or ""
    a = _orig_apps(db, tab)
    base = {"GSK_RENDERER": GSK} if GSK else {}
    a.update({
        "nsh-min": ([f"{PKG}/min/nshmin"], dict(base)),
        "nsh-tasks": ([f"{PKG}/demo/nshdemo"], dict(base, DEMO_TAB="tasks", APP_DB=d)),
        "nsh-tasks-each": ([f"{PKG}/demo/nshdemo"], dict(base, DEMO_TAB="tasks", APP_DB=d, DEMO_EACH="1")),
        "nsh-visuals": ([f"{PKG}/demo/nshdemo"], dict(base, DEMO_TAB="visuals", NSH_FPS="1")),
    })
    return a


bench.apps = apps
bench.ALL = list(apps().keys())
bench.TASK_APPS = bench.TASK_APPS + ["nsh-tasks", "nsh-tasks-each"]
bench.DB_FAMILY.update({"nsh-tasks": "nsh", "nsh-tasks-each": "nsh"})

SCHEMA = ("CREATE TABLE IF NOT EXISTS tasks (id INTEGER PRIMARY KEY, title TEXT NOT NULL, "
          "done INTEGER NOT NULL DEFAULT 0, position INTEGER NOT NULL DEFAULT 0)")
SEED = ["Read the vision", "Try NSH on GTK 4", "Measure memory", "Test hot reload", "Write the verdict"]


def prep():
    """Template databases in the schema the app creates (src/tasks.tsx): 5 seed rows, and 1,000."""
    tdir = os.path.join(bench.SCRATCH, "templates")
    os.makedirs(tdir, exist_ok=True)
    for rows in (0, 1000):
        p = os.path.join(tdir, f"nsh-{rows}.db")
        for f in (p, p + "-wal", p + "-shm"):
            if os.path.exists(f):
                os.remove(f)
        c = sqlite3.connect(p)
        c.execute("PRAGMA journal_mode=WAL")
        c.execute(SCHEMA)
        n = max(rows, len(SEED))
        for i in range(n):
            title = SEED[i] if i < len(SEED) else f"Task number {i + 1}"
            c.execute("INSERT INTO tasks (title, position) VALUES (?, ?)", (title, i + 1))
        c.commit()
        c.execute("PRAGMA wal_checkpoint(TRUNCATE)")
        c.close()
        print("template", p, n)


def anim(out, sizes_label, cfgs, secs=8):
    """CPU per frame for the Visuals screen's continuous spin, frames from NSH's fps log."""
    sway = bench.Sway()
    for cfg in cfgs:
        r = bench.Run(sway, "nsh-visuals", cfg, tag="anim")
        try:
            time.sleep(3)
            log0 = open(r.log).read()
            c0, t0 = bench.cpu_ns_threads(r.pid), time.monotonic()
            time.sleep(secs)
            c1, t1 = bench.cpu_ns_threads(r.pid), time.monotonic()
            log1 = open(r.log).read()
            new = log1[len(log0):]
            fps = [float(m) for m in re.findall(r"fps[=: ]+([0-9.]+)", new)]
            frames = sum(fps) if fps else None
            bench.emit(out, {"kind": "anim", "app": "nsh-visuals", "config": cfg, "size": sizes_label,
                             "secs": round(t1 - t0, 2), "fps_lines": fps[:12], "frames_est": frames,
                             "cpu_pct": round((c1 - c0) / 1e9 / (t1 - t0) * 100, 1),
                             "cpu_ms_per_frame": round((c1 - c0) / 1e6 / frames, 3) if frames else None,
                             "threads": bench.mem(r.pid)["threads"], "log_tail": new[-600:]})
        finally:
            r.kill()
            time.sleep(0.5)


if __name__ == "__main__":
    if sys.argv[1] == "prep":
        prep()
    elif sys.argv[1] == "anim":
        import argparse
        ap = argparse.ArgumentParser()
        ap.add_argument("what")
        ap.add_argument("--configs", default="default,single")
        ap.add_argument("--size", default="800x600")
        ap.add_argument("--out", required=True)
        a = ap.parse_args()
        anim(a.out, a.size, a.configs.split(","))
    else:
        sys.argv[0] = os.path.join(HERE, "..", "bench", "bench.py")
        bench.main()
