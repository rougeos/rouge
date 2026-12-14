#!/usr/bin/env python3
"""The desktop/bench method (bench.py, unchanged and imported) applied to React on GTK 4
through GTKX, so the numbers drop into desktop/bench/README.md's tables.

    bench/bench_gtkx.py prep|startup|memory|rows [--apps a,b] [--configs default,single]
                        [--size 800x600] [--runs 15] [--out FILE]

Only the candidate list and the template databases differ from bench.py:
- react-gtkx-{node,bun}-min: the minimal app (a label and a button), APP_MIN=1;
- react-gtkx-{node,bun}-tasks: the demo app opened on its task list (GTK's virtualised
  Gtk.ListView through @gtkx/components);
- react-gtkx-node-tasks-plain: the same task list with every row in a plain GtkBox
  (TASKS_PLAIN=1), as the React-on-Blitz proof renders it, for the one-row-change test;
- gtk-min: desktop/bench/apps/gtk-min.c built in this machine, as a same-session reference.
Every candidate runs with GSK_RENDERER=cairo, the CPU renderer, as the GTK references in
desktop/bench did. Names start with "react-" so bench.py's rows phase makes the change inside
the process, as it did for the React-on-Blitz proof (desktop/bench/apps/react-rows.tsx); the
app's own rowsBench() in src/main.tsx does the same thing.
"""
import os, shutil, sqlite3, sys, time

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(HERE, "..", "..", "bench"))
import bench  # noqa: E402  desktop/bench/bench.py

HOME = os.path.expanduser("~")
BUNDLE = os.environ.get("GTKX_BUNDLE", os.path.join(HOME, "rgtk", "app", "dist", "bundle.mjs"))
GTK_MIN = os.environ.get("GTK_MIN", os.path.join(HOME, "rgtk", "bin", "gtk-min"))
CPU = {"GSK_RENDERER": "cairo", "NODE_ENV": "production"}


def apps(db=None, tab="tasks"):
    d = db or ""
    return {
        "gtk-min": ([GTK_MIN], {"GSK_RENDERER": "cairo"}),
        "react-gtkx-node-min": ([bench.NODE, BUNDLE], {**CPU, "APP_MIN": "1"}),
        "react-gtkx-node-tasks": ([bench.NODE, BUNDLE], {**CPU, "APP_DB": d}),
        "react-gtkx-node-tasks-plain": ([bench.NODE, BUNDLE], {**CPU, "APP_DB": d, "TASKS_PLAIN": "1"}),
        "react-gtkx-bun-min": ([bench.BUN, BUNDLE], {**CPU, "APP_MIN": "1"}),
        "react-gtkx-bun-tasks": ([bench.BUN, BUNDLE], {**CPU, "APP_DB": d}),
        "react-gtkx-bun-tasks-plain": ([bench.BUN, BUNDLE], {**CPU, "APP_DB": d, "TASKS_PLAIN": "1"}),
    }


bench.apps = apps
bench.ALL = [a for a in apps() if not a.endswith("-plain")]
bench.TASK_APPS = [a for a in apps() if "-tasks" in a]
bench.DB_FAMILY = {a: "gtkx" for a in bench.TASK_APPS}


def prep(sway, out):
    """Template databases: the app creates and seeds its own database on first start; then the
    task tab is selected through its UI-state row and, for the 1,000-row variant, rows added."""
    tdir = os.path.join(bench.SCRATCH, "templates")
    os.makedirs(tdir, exist_ok=True)
    path = os.path.join(tdir, "gtkx-base.db")
    for f in (path, path + "-wal", path + "-shm"):
        if os.path.exists(f):
            os.remove(f)
    r = bench.Run(sway, "react-gtkx-node-tasks", "default", db=path, tag="prep")
    time.sleep(3)
    r.kill()
    c = sqlite3.connect(path)
    c.execute("PRAGMA wal_checkpoint(TRUNCATE)")
    c.execute("""INSERT INTO ui_state (key, value) VALUES ('app.tab', '"tasks"') """
              "ON CONFLICT(key) DO UPDATE SET value = excluded.value")
    c.commit()
    cols = [x[1] for x in c.execute("PRAGMA table_info(tasks)")]
    n0 = c.execute("SELECT count(*) FROM tasks").fetchone()[0]
    c.execute("PRAGMA wal_checkpoint(TRUNCATE)")
    c.close()
    for rows in (0, 1000):
        dst = os.path.join(tdir, f"gtkx-{rows}.db")
        shutil.copy(path, dst)
        if rows:
            c = sqlite3.connect(dst)
            first = c.execute(f"SELECT {', '.join(cols)} FROM tasks ORDER BY id LIMIT 1").fetchone()
            proto = dict(zip(cols, first))
            for i in range(n0, rows):
                row = dict(proto)
                row.pop("id")
                row["title"] = f"Task number {i + 1}"
                row["position"] = i + 1
                row["done"] = 0
                c.execute(f"INSERT INTO tasks ({', '.join(row)}) VALUES ({', '.join('?' * len(row))})", list(row.values()))
            c.commit()
            c.execute("PRAGMA wal_checkpoint(TRUNCATE)")
            c.close()
    bench.emit(out, {"kind": "prep", "family": "gtkx", "columns": cols, "seed_rows": n0})


if __name__ == "__main__":
    if len(sys.argv) > 1 and sys.argv[1] == "prep":
        out = sys.argv[sys.argv.index("--out") + 1] if "--out" in sys.argv else os.path.join(HERE, "..", "results", "bench", "prep.jsonl")
        prep(bench.Sway(), out)
    else:
        bench.main()
