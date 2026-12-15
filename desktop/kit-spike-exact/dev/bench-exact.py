#!/usr/bin/env python3
"""Run desktop/bench's measurements on this spike's Exact apps, unchanged, so the figures drop into
its tables. It imports desktop/bench/bench.py and only replaces the list of apps, the template
database step and the animation step; every other measurement function is bench.py's own.

    eval "$(desktop/bench/session.sh start 800 600)"
    BENCH_BIN=<folder with stripped min-linux, tasks-linux, demo-linux> ANIM_PLAN=<anim.plan> \
      dev/bench-exact.py prep|memory|startup|rows|anim --size 800x600 --out results/bench/X.jsonl

Apps (all Exact host-dev builds: opt-level 3, no LTO, stripped here):
  exact-min        one heading and a counter button, CPU painter (tiny-skia)
  exact-tasks      the SQLite task list alone, CPU painter
  exact-tasks-gpu  the same on Exact's default painter choice here: Vello on wgpu, on lavapipe
  exact-min-gpu    the minimal app on Vello/lavapipe
The app's database lives at $XDG_DATA_HOME/exact/<app id>/data/tasks.db, so each run gets its own
XDG_DATA_HOME holding a copy of the template.
"""
import argparse, os, shutil, sqlite3, subprocess, sys, time

HERE = os.path.dirname(os.path.abspath(__file__))
sys.dont_write_bytecode = True  # leave desktop/bench untouched
sys.path.insert(0, os.path.join(HERE, "..", "..", "bench"))
import bench  # noqa: E402

BIN = os.environ["BENCH_BIN"]
TASKS_ID = "com.example.kit-tasks"
REL = os.path.join("exact", TASKS_ID, "data", "tasks.db")
BASE = {"EXACT_FEEDBACK": "0"}


def xdg_of(db):
    # db = <xdg>/exact/<id>/data/tasks.db
    return db[: -len(REL) - 1] if db else ""


def apps(db=None, tab="tasks"):
    x = xdg_of(db)
    a = {
        "exact-min": ([f"{BIN}/min-linux"], {"EXACT_PAINTER": "cpu"}),
        "exact-min-gpu": ([f"{BIN}/min-linux"], {"EXACT_PAINTER": "gpu"}),
        "exact-tasks": ([f"{BIN}/tasks-linux"], {"EXACT_PAINTER": "cpu", "XDG_DATA_HOME": x}),
        "exact-tasks-gpu": ([f"{BIN}/tasks-linux"], {"EXACT_PAINTER": "gpu", "XDG_DATA_HOME": x}),
        "exact-anim": ([f"{BIN}/demo-linux"], {"EXACT_PAINTER": "cpu", "EXACT_PLAN": os.environ.get("ANIM_PLAN", ""),
                                               "WAYLAND_DEBUG": "client"}),
        "exact-anim-gpu": ([f"{BIN}/demo-linux"], {"EXACT_PAINTER": "gpu", "EXACT_PLAN": os.environ.get("ANIM_PLAN", ""),
                                                   "WAYLAND_DEBUG": "client"}),
    }
    return {k: (argv, {**env, **BASE}) for k, (argv, env) in a.items()}


def fresh_db(app, rows):
    if app not in bench.DB_FAMILY:
        return None
    src = os.path.join(bench.SCRATCH, "templates", f"exact-{rows}")
    dst = os.path.join(bench.SCRATCH, "db", f"{app}-{time.monotonic_ns()}")
    shutil.copytree(src, dst)
    return os.path.join(dst, REL)


bench.apps = apps
bench.DB_FAMILY = {"exact-tasks": "exact", "exact-tasks-gpu": "exact"}
bench.TASK_APPS = ["exact-tasks", "exact-tasks-gpu"]
bench.fresh_db = fresh_db


def prep(sway, out):
    tdir = os.path.join(bench.SCRATCH, "templates")
    base = os.path.join(tdir, "exact-0")
    shutil.rmtree(base, ignore_errors=True)
    os.makedirs(base)
    db = os.path.join(base, REL)
    r = bench.Run(sway, "exact-tasks", "default", db=db, tag="prep")
    time.sleep(3)
    r.kill()
    c = sqlite3.connect(db)
    cols = [x[1] for x in c.execute("PRAGMA table_info(tasks)")]
    n0 = c.execute("SELECT count(*) FROM tasks").fetchone()[0]
    c.execute("PRAGMA wal_checkpoint(TRUNCATE)")
    c.close()
    big = os.path.join(tdir, "exact-1000")
    shutil.rmtree(big, ignore_errors=True)
    shutil.copytree(base, big)
    c = sqlite3.connect(os.path.join(big, REL))
    for i in range(n0, 1000):
        c.execute("INSERT INTO tasks (title, done) VALUES (?, 0)", (f"Task number {i + 1}",))
    c.commit()
    c.execute("PRAGMA wal_checkpoint(TRUNCATE)")
    c.close()
    files = sorted(os.path.relpath(os.path.join(d, f), base) for d, _, fs in os.walk(base) for f in fs)
    bench.emit(out, {"kind": "prep", "family": "exact", "columns": cols, "seed_rows": n0, "files": files})


def anim(sway, out, app_list, cfgs, size, secs=8):
    """CPU per frame on the demo's Visual tab with the pulse animation running (a plan compiled with
    tab = "visual" and animate = true). Frames are wl_surface.commit requests in the Wayland
    protocol log (WAYLAND_DEBUG=client, which adds a little CPU of its own)."""
    for app in app_list:
        for cfg in cfgs:
            r = bench.Run(sway, app, cfg, tag="anim")
            try:
                time.sleep(2)
                count = lambda: open(r.log, errors="replace").read().count(".commit()")
                f0, c0, t0 = count(), bench.cpu_ns_threads(r.pid), time.monotonic()
                time.sleep(secs)
                f1, c1, t1 = count(), bench.cpu_ns_threads(r.pid), time.monotonic()
                nf = f1 - f0
                bench.emit(out, {"kind": "anim", "app": app, "config": cfg, "size": size, "secs": round(t1 - t0, 2),
                                 "frames": nf, "fps": round(nf / (t1 - t0), 1) if nf else None,
                                 "cpu_pct": round((c1 - c0) / 1e9 / (t1 - t0) * 100, 1),
                                 "cpu_ms_per_frame": round((c1 - c0) / 1e6 / nf, 3) if nf else None,
                                 "threads": bench.mem(r.pid)["threads"]})
            finally:
                r.kill()
                time.sleep(0.5)


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("what", choices=["prep", "startup", "memory", "rows", "anim"])
    ap.add_argument("--apps", default="exact-min,exact-tasks,exact-tasks-gpu")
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
        anim(sway, a.out, al, cf, a.size)
    bench.emit(a.out, {"kind": "end", "what": a.what})


if __name__ == "__main__":
    main()
