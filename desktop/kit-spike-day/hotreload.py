#!/usr/bin/env python3
"""Day has no hot reload, so the inner loop is: save, incremental build, restart. This times
that loop for three kinds of edit, three runs each, on a copy of the app (the tracked sources are
not touched): save -> `cargo build` finished -> the restarted app's window mapped (sway IPC).

    hotreload.py [debug|release]      (inside a headless session; see hotreload.sh)
"""
import json, os, re, shutil, subprocess, sys, time

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(HERE, "..", "bench"))
import bench  # noqa: E402

profile = sys.argv[1] if len(sys.argv) > 1 else "debug"
SRC = os.path.join(HERE, "app")
WORK = os.path.expanduser("~/day-spike/hr-app")
TARGET = os.environ.get("DAY_SPIKE_TARGET", os.path.expanduser("~/day-spike/target"))
OUT = os.path.join(HERE, "results", f"hotreload-{profile}.jsonl")

EDITS = {
    # A style edit: the counter's font and the column's padding.
    "style": [(".font(Font::Title)\n            .id(id!(counter))", ".font(Font::LargeTitle)\n            .id(id!(counter))")],
    # Logic in an event handler.
    "handler": [("count.update(|c| *c += 1)", "count.update(|c| *c += 2)")],
    # New state in a component, shown in a new label.
    "state": [("    let loading = Signal::new(false);\n",
               "    let loading = Signal::new(false);\n    let extra = Signal::new(7i64);\n"),
              ("        label(res::str::greeting(name)).id(id!(greeting)),\n",
               "        label(res::str::greeting(name)).id(id!(greeting)),\n        label(move || format!(\"extra {}\", extra.get())).id(id!(extra)),\n")],
}


def build():
    env = dict(os.environ, CARGO_TARGET_DIR=TARGET, CARGO_BUILD_JOBS=os.environ.get("CARGO_BUILD_JOBS", "2"), DAY_NO_UPDATE_CHECK="1")
    args = ["cargo", "+1.100.1", "build", "--bin", "day-demo"] + (["--release"] if profile == "release" else [])
    t0 = time.monotonic()
    p = subprocess.run(args, cwd=WORK, env=env, capture_output=True, text=True, timeout=1800)
    if p.returncode:
        print(p.stderr[-3000:])
        raise SystemExit("build failed")
    return time.monotonic() - t0


def main():
    shutil.rmtree(WORK, ignore_errors=True)
    shutil.copytree(SRC, WORK, ignore=shutil.ignore_patterns("target"))
    lib = os.path.join(WORK, "src", "lib.rs")
    pristine = open(lib).read()
    print(f"warm-up build ({profile}): {build():.1f} s", flush=True)
    sway = bench.Sway()
    binary = os.path.join(TARGET, profile, "day-demo")
    for kind, subs in EDITS.items():
        for run in range(1, 4):
            # Start from the pristine source, built, then apply the edit.
            open(lib, "w").write(pristine)
            build()
            text = pristine
            for a, b in subs:
                assert a in text, (kind, a)
                text = text.replace(a, b, 1)
            load = open("/proc/loadavg").read().split()[:3]
            t_save = time.monotonic()
            open(lib, "w").write(text)
            t_build = build()
            sway.drain()
            t1 = time.monotonic()
            p = subprocess.Popen([binary], env=dict(os.environ, DEMO_SCREEN="basics"),
                                 stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL, cwd=os.path.expanduser("~/day-spike/run"))
            t_map, _ = sway.wait_new(60)
            total = (t_map - t_save) if t_map else None
            rec = {"profile": profile, "edit": kind, "run": run, "build_s": round(t_build, 2),
                   "start_to_window_s": round(t_map - t1, 3) if t_map else None,
                   "save_to_window_s": round(total, 2) if total else None, "load": load}
            print(json.dumps(rec), flush=True)
            with open(OUT, "a") as f:
                f.write(json.dumps(rec) + "\n")
            p.terminate()
            p.wait(5)
    open(lib, "w").write(pristine)


if __name__ == "__main__":
    main()
