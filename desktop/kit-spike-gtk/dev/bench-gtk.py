#!/usr/bin/env python3
"""Run desktop/bench's measurements on this spike's apps, unchanged, so the figures drop into its
tables. It imports desktop/bench/bench.py and only replaces the list of apps and the template
database step; every measurement function is bench.py's own.

    eval "$(desktop/bench/session.sh start 800 600)"
    BENCH_BIN=<folder with stripped gtk-rs-min, gtk-rs-demo, gtk-min> \
      dev/bench-gtk.py prep|memory|startup|rows|anim --size 800x600 --out results/bench/X.jsonl

Apps: gtk-min (the C reference, rebuilt here so it runs in the same session), gtkrs-min (Relm4
minimal app with the spike theme) and gtkrs-tasks (the demo on its Tasks tab); all on GTK's CPU
renderer (GSK_RENDERER=cairo). gtkrs-tasks-vk is the demo on GTK's default renderer choice, which
in this machine is Vulkan on lavapipe (software); it is measured for memory only.
"""
import argparse, os, shutil, sqlite3, subprocess, sys, time

HERE = os.path.dirname(os.path.abspath(__file__))
sys.dont_write_bytecode = True  # leave desktop/bench untouched
sys.path.insert(0, os.path.join(HERE, "..", "..", "bench"))
import bench  # noqa: E402

BIN = os.environ["BENCH_BIN"]


# This machine has xdg-desktop-portal installed but no portal backend runs in the headless
# session, so GTK would wait 2 x 25 s for the portals at start-up. Every GTK app here, the C
# reference included, runs with portals off.
NP = {"GDK_DEBUG": "no-portals"}


def apps(db=None, tab="tasks"):
    d = db or ""
    a = {
        "gtk-min": ([f"{BIN}/gtk-min"], {"GSK_RENDERER": "cairo"}),
        "gtkrs-min": ([f"{BIN}/gtk-rs-min"], {"GSK_RENDERER": "cairo"}),
        "gtkrs-tasks": ([f"{BIN}/gtk-rs-demo"], {"GSK_RENDERER": "cairo", "APP_DB": d}),
        "gtkrs-tasks-vk": ([f"{BIN}/gtk-rs-demo"], {"APP_DB": d}),
    }
    return {k: (argv, {**env, **NP}) for k, (argv, env) in a.items()}


bench.apps = apps
bench.DB_FAMILY = {"gtkrs-tasks": "gtkrs", "gtkrs-tasks-vk": "gtkrs"}
bench.TASK_APPS = ["gtkrs-tasks"]


def prep(sway, out):
    tdir = os.path.join(bench.SCRATCH, "templates")
    os.makedirs(tdir, exist_ok=True)
    path = os.path.join(tdir, "gtkrs-base.db")
    for f in (path, path + "-wal", path + "-shm"):
        if os.path.exists(f):
            os.remove(f)
    r = bench.Run(sway, "gtkrs-tasks", "default", db=path, tag="prep")
    time.sleep(3)
    r.kill()
    c = sqlite3.connect(path)
    c.execute("UPDATE ui_state SET value = 'tasks' WHERE key = 'tab'")
    c.commit()
    cols = [x[1] for x in c.execute("PRAGMA table_info(tasks)")]
    n0 = c.execute("SELECT count(*) FROM tasks").fetchone()[0]
    c.execute("PRAGMA wal_checkpoint(TRUNCATE)")
    c.close()
    for rows in (0, 1000):
        dst = os.path.join(tdir, f"gtkrs-{rows}.db")
        shutil.copy(path, dst)
        if rows:
            c = sqlite3.connect(dst)
            for i in range(n0, rows):
                c.execute("INSERT INTO tasks (title, done, position) VALUES (?, 0, ?)", (f"Task number {i + 1}", i + 1))
            c.commit()
            c.execute("PRAGMA wal_checkpoint(TRUNCATE)")
            c.close()
    bench.emit(out, {"kind": "prep", "family": "gtkrs", "columns": cols, "seed_rows": n0})


def anim(sway, out, cfgs, size, secs=8):
    """CPU per frame on the Visuals tab (CSS keyframes, frame-clock motion and the blurred
    panel), frames counted by the demo's own 'frame' log line per painted frame."""
    for cfg in cfgs:
        db = bench.fresh_db("gtkrs-tasks", 0)
        c = sqlite3.connect(db)
        c.execute("UPDATE ui_state SET value = 'visual' WHERE key = 'tab'")
        c.commit(); c.close()
        r = bench.Run(sway, "gtkrs-tasks", cfg, db=db, extra_env={"APP_FRAME_LOG": "1"}, tag="anim")
        try:
            time.sleep(2)
            count = lambda: sum(1 for l in open(r.log).read().splitlines() if l.startswith("frame"))
            f0, c0, t0 = count(), bench.cpu_ns_threads(r.pid), time.monotonic()
            time.sleep(secs)
            f1, c1, t1 = count(), bench.cpu_ns_threads(r.pid), time.monotonic()
            nf = f1 - f0
            bench.emit(out, {"kind": "anim", "app": "gtkrs-tasks", "config": cfg, "size": size, "secs": round(t1 - t0, 2),
                             "frames": nf, "fps": round(nf / (t1 - t0), 1) if nf else None,
                             "cpu_pct": round((c1 - c0) / 1e9 / (t1 - t0) * 100, 1),
                             "cpu_ms_per_frame": round((c1 - c0) / 1e6 / nf, 3) if nf else None,
                             "threads": bench.mem(r.pid)["threads"]})
        finally:
            r.kill()
            bench.cleanup_dbs()
            time.sleep(0.5)


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("what", choices=["prep", "startup", "memory", "rows", "anim"])
    ap.add_argument("--apps", default="gtk-min,gtkrs-min,gtkrs-tasks")
    ap.add_argument("--configs", default="default,single")
    ap.add_argument("--size", default="800x600")
    ap.add_argument("--runs", type=int, default=15)
    ap.add_argument("--out", required=True)
    a = ap.parse_args()
    sway = bench.Sway()
    al, cf = a.apps.split(","), a.configs.split(",")
    bench.emit(a.out, {"kind": "begin", "what": a.what, "apps": al, "configs": cf, "size": a.size})
    if a.what == "prep":
        prep(sway, a.out)
    elif a.what == "startup":
        bench.m_startup(sway, a.out, al, cf, a.size, a.runs)
    elif a.what == "memory":
        bench.m_memory(sway, a.out, al, cf, a.size)
    elif a.what == "rows":
        bench.m_rows(sway, a.out, [x for x in al if x in bench.TASK_APPS], cf, a.size)
    elif a.what == "anim":
        anim(sway, a.out, cf, a.size)
    bench.emit(a.out, {"kind": "end", "what": a.what})


if __name__ == "__main__":
    main()
