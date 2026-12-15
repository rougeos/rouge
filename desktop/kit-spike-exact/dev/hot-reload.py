#!/usr/bin/env python3
"""Step 10: hot reload on the Linux host, three runs each of a style edit, an action-logic edit and
new state. The window runs with EXACT_DEV_PLAN=<plan file>; the host re-reads that file whenever it
changes and carries compatible state. A "save" here is: write app.contract, compile it with
`bun exact.mjs contract build -o` (what a dev loop does on save), replace the plan file.

Timings per run, from the moment the edited app.contract is written:
  compile_ms  the Contract compiler (a fresh `bun exact.mjs contract build` process)
  reload_ms   until the host logs "reloaded <plan>"
  screen_ms   until the edited region's pixels change (grim, polled), for visible edits
State check: the counter value (read over AT-SPI) before and after each reload.

    . /tmp/exact-session/env; dev/hot-reload.py --out results/step10-hot-reload.jsonl
"""
import argparse, hashlib, json, os, re, subprocess, time

HERE = os.path.dirname(os.path.abspath(__file__))
APP = os.path.expanduser("~/exact-spike/apps/demo")
HOT = os.path.expanduser("~/exact-spike/hot")
PLAN = os.path.join(HOT, "demo.plan")
LOG = "/tmp/exact-session/demo.log"
SRC = open(os.path.join(HOT, "app.contract")).read()  # the pristine demo source


def sh(*a, **k):
    return subprocess.run(list(a), capture_output=True, text=True, timeout=120, **k)


def compile_plan(src):
    open(os.path.join(APP, "app.contract"), "w").write(src)
    t_save = time.monotonic()
    r = sh("bun", "exact.mjs", "contract", "build", "app.contract", "-o", PLAN + ".new", "--errors-only", cwd=APP)
    if r.returncode != 0:
        raise SystemExit(r.stdout + r.stderr)
    os.replace(PLAN + ".new", PLAN)
    return t_save, time.monotonic()


def region_md5(geom):
    r = subprocess.run(["grim", "-g", geom, "-t", "ppm", "-"], capture_output=True, timeout=20)
    return hashlib.md5(r.stdout).hexdigest()


def reloads():
    return len(re.findall(r"reloaded", open(LOG).read()))


def count():
    r = sh("python3", os.path.join(HERE, "atctl.py"), "get", "demo-linux", "count")
    return json.loads(r.stdout)["name"]


def click_inc():
    sh(os.path.join(HERE, "input.sh"), "click", "73", "83")
    time.sleep(0.3)


def run_edit(kind, src, geom, out, i):
    n0, before = reloads(), count()
    h0 = region_md5(geom) if geom else None
    t_save, t_plan = compile_plan(src)
    t_reload = t_screen = None
    end = time.monotonic() + 15
    while time.monotonic() < end and (t_reload is None or (geom and t_screen is None)):
        now = time.monotonic()
        if t_reload is None and reloads() > n0:
            t_reload = now
        if geom and t_screen is None and region_md5(geom) != h0:
            t_screen = time.monotonic()
        time.sleep(0.005)
    time.sleep(0.3)
    after = count()
    rec = {"kind": kind, "run": i, "compile_ms": round((t_plan - t_save) * 1000),
           "reload_ms": round((t_reload - t_save) * 1000) if t_reload else None,
           "screen_ms": round((t_screen - t_save) * 1000) if t_screen else None,
           "count_before": before, "count_after_reload": after, "state_kept": before == after,
           "load": open("/proc/loadavg").read().split()[:3]}
    if kind == "action":
        click_inc()
        rec["count_after_click"] = count()
    if kind == "new-state":
        r = sh("python3", os.path.join(HERE, "atctl.py"), "get", "demo-linux", "note")
        rec["new_state_node"] = json.loads(r.stdout)["name"] if r.returncode == 0 else r.stdout + r.stderr
    print(json.dumps(rec, ensure_ascii=False), flush=True)
    with open(out, "a") as f:
        f.write(json.dumps(rec, ensure_ascii=False) + "\n")


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--out", required=True)
    a = ap.parse_args()
    style = [SRC.replace('text "Increment"', 'text "Increment" color="#c00000"'), SRC]
    action = [SRC.replace("count = count + 1", "count = count + 10"), SRC]
    newstate = [SRC.replace('  state animate = false\n', f'  state animate = false\n  state note{n} = "new state {n}"\n')
                   .replace('            text `Count: ${count}` testId="count"\n',
                            '            text `Count: ${count}` testId="count"\n' + f'            text note{n} testId="note"\n')
                for n in (1, 2, 3)]
    try:
        for i in range(3):
            click_inc()
            run_edit("style", style[i % 2], "0,55 220x55", a.out, i + 1)
        for i in range(3):
            run_edit("action", action[i % 2], None, a.out, i + 1)
        for i in range(3):
            run_edit("new-state", newstate[i], "200,55 400x55", a.out, i + 1)
    finally:
        open(os.path.join(APP, "app.contract"), "w").write(SRC)


if __name__ == "__main__":
    main()
