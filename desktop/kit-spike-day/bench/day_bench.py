#!/usr/bin/env python3
"""Runs desktop/bench/bench.py unchanged, with Day's apps added to its candidate table.

    day_bench.py prep|startup|memory|rows [same options as bench.py]

Apps: day-min (label and button), day-tasks (the SQLite task list), and the GTK 4 C reference
(gtk-min) rebuilt in this machine so it is measured under the same load. Binaries are read from
$DAY_BENCH_BIN (stripped copies, see run.sh).
"""
import os, sqlite3, shutil, sys, time

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(HERE, "..", "..", "bench"))
import bench  # noqa: E402

BIN = os.environ.get("DAY_BENCH_BIN", os.path.expanduser("~/day-spike/bin"))
_orig_apps = bench.apps


def apps(db=None, tab="tasks"):
    a = dict(_orig_apps(db, tab))
    # GSK_RENDERER=cairo: the CPU renderer, as for the GTK references. DAY_APP_ID is set per
    # instance by the app itself from KIT_AGENT_NAME (GApplication is single-instance per id).
    a["gtk-min"] = ([f"{BIN}/gtk-min"], {"GSK_RENDERER": "cairo"})
    a["day-min"] = ([f"{BIN}/day-min"], {"GSK_RENDERER": "cairo"})
    a["day-tasks"] = ([f"{BIN}/day-demo"], {"GSK_RENDERER": "cairo", "DEMO_SCREEN": "tasks", "APP_DB": db or ""})
    return a


bench.apps = apps
bench.ALL = list(apps().keys())
bench.TASK_APPS = [a for a in bench.ALL if a.endswith("-tasks")]
bench.DB_FAMILY["day-tasks"] = "day"


def prep(sway, out):
    tdir = os.path.join(bench.SCRATCH, "templates")
    os.makedirs(tdir, exist_ok=True)
    path = os.path.join(tdir, "day-base.db")
    for f in (path, path + "-wal", path + "-shm"):
        if os.path.exists(f):
            os.remove(f)
    r = bench.Run(sway, "day-tasks", "default", db=path, tag="prep")
    time.sleep(3)
    r.kill()
    c = sqlite3.connect(path)
    c.execute("PRAGMA wal_checkpoint(TRUNCATE)")
    n0 = c.execute("SELECT count(*) FROM tasks").fetchone()[0]
    c.close()
    for rows in (0, 1000):
        dst = os.path.join(tdir, f"day-{rows}.db")
        shutil.copy(path, dst)
        if rows:
            c = sqlite3.connect(dst)
            for i in range(n0, rows):
                c.execute("INSERT INTO tasks (title, done, position) VALUES (?, 0, ?)", (f"Task number {i + 1}", i + 1))
            c.commit()
            c.execute("PRAGMA wal_checkpoint(TRUNCATE)")
            c.close()
    bench.emit(out, {"kind": "prep", "family": "day", "seed_rows": n0})


bench.prep = prep

if __name__ == "__main__":
    bench.main()
