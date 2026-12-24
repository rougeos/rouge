#!/usr/bin/env python3
"""T566, before against after (a trial, never lands): two builds of the native module by turns.
    ab.py BEFORE.node AFTER.node OUT.json [--rounds N] [--mem N]"""
import argparse, json, os, re, shutil, statistics, subprocess, sys, tempfile, time
sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "lib"))
from kitapp import App, InspectError, CLI, NODE, RUN, find

KIT = os.path.abspath(os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", ".."))
REPO = os.path.dirname(KIT)
ap = argparse.ArgumentParser()
ap.add_argument("before"); ap.add_argument("after"); ap.add_argument("out")
ap.add_argument("--rounds", type=int, default=6); ap.add_argument("--mem", type=int, default=3)
args = ap.parse_args()
# `again`: the module of `before` once more, which says what is noise.
again = args.before + ".again.node"
shutil.copy(args.before, again)
SIDES = {"before": args.before, "after": args.after, "again": again}
for f in SIDES.values():
    fd = os.open(f, os.O_RDONLY); os.fsync(fd); os.close(fd)


def build(folder, entry, css, out):
    subprocess.run([NODE, CLI, "build", "--entry", entry, "--css", css, "--out", out], cwd=folder, check=True, stdout=subprocess.DEVNULL, timeout=120)
    return out


def private(pid):
    return sum(int(l.split()[1]) for l in open(f"/proc/{pid}/smaps") if l.startswith("Private_Dirty:")) / 1024


def held(a):
    return {"private": private(a.p.pid), "in_use": a.inspect.call("memory")["malloc"]["in_use"] / 2**20}


def ready(a, list_id):
    a.wait_sockets()
    end = time.time() + 20
    while not find(a.tree(), list_id):
        if time.time() > end:
            raise SystemExit(f"no {list_id} in 20 s")
        time.sleep(0.05)
    time.sleep(1.5)


def recorded(a, do, rest=0.35):
    """The frames `do` made: their work, and from the ask to the last batch applied and to the first frame after it."""
    a.inspect.call("lists", record=True)
    at = time.time() * 1000
    do()
    time.sleep(rest)
    try:
        a.inspect.idle(3)
    except InspectError:  # a glide's last points
        pass
    rec = a.inspect.call("lists", record=False)
    work = [f["update"] + (f["encode"] or 0) for f in rec["frames"] if f.get("update") is not None]
    applied = [b["applied"] - b["submitted"] for b in rec["batches"] if b.get("applied")]
    return work, applied


def bench(side, bundle, is_tree):
    a = App(bundle=bundle, cwd=f"{KIT}/apps/demo", size="700x800", env={"KIT_ADDON": SIDES[side], "T566_TREE": "yes" if is_tree else "no"})
    try:
        a.wait_first_frame()
        ready(a, "rows-list")
        out = {"start": a.first["ms"] - a.spawn_ms, "open": held(a), "show": [], "all": [], "all_apply": [], "show_apply": []}
        press = lambda id: lambda: a.inspect.act(id)
        for i in range(8):
            recorded(a, press("show"))  # taken away
            work, applied = recorded(a, press("show"))
            if i > 1:
                out["show"].append(sum(work)); out["show_apply"].append(sum(applied))
        for i in range(14):
            work, applied = recorded(a, press("all"))
            if i > 1:
                out["all"].append(sum(work)); out["all_apply"].append(sum(applied))
        if not is_tree:
            far = 1200 * 46
            glide = lambda y: lambda: a.inspect.call("scroll", id="rows-list", y=y, glide=3000)
            out["scroll_new"] = recorded(a, glide(far), 4)[0]
            out["scrolled"] = held(a)
            out["scroll_back"] = recorded(a, glide(0), 4)[0]
        return out
    finally:
        a.stop()


APPS = {"tasks": (f"{KIT}/apps/tasks", "tasks-list-list"), "files": (f"{REPO}/apps/files", "files-table-list")}


def app_env(name, work):
    if name == "files":
        home = os.path.join(work, "home")
        os.makedirs(os.path.join(home, "user"))
        data = os.path.join(home, "apps", "com.rougeos.Files", "data")
        os.makedirs(data)
        for i in range(3000):
            open(os.path.join(home, "user", f"Document {i:04}.txt"), "w").close()
        return {"HOME": home, "XDG_DATA_HOME": data}
    d = os.path.join(work, "tasks")
    shutil.copytree(os.path.join(REPO, "tasks"), d)
    for f in os.listdir(d):  # in a group that is open, so that there is a list to scroll
        if re.match(r"T\d+", f):
            p = os.path.join(d, f)
            text = open(p).read()
            open(p, "w").write(re.sub(r"^status: .*$", "status: queued", text, count=1, flags=re.M))
    return {"TASKS_DIR": d, "TASK_TOOL": os.path.join(REPO, "tools", "task")}


def memory(side, name, env):
    folder, list_id = APPS[name]
    a = App(bundle=f"{folder}/dist/app.mjs", cwd=folder, size="1000x700", env={**env, "KIT_ADDON": SIDES[side]})
    try:
        a.wait_first_frame()
        ready(a, list_id)
        time.sleep(3)
        out = {"open": held(a)}
        for y in list(range(0, 9001, 500)) + [0]:
            a.inspect.call("scroll", id=list_id, y=y, glide=150)
            time.sleep(0.3)
        time.sleep(1)
        out["scrolled"] = held(a)
        return out
    finally:
        a.stop()


work, got = tempfile.mkdtemp(prefix="t566-", dir="/tmp"), {}
turn = lambda i: list(SIDES)[i % 3:] + list(SIDES)[:i % 3]
bundle = build(KIT, "tests/trial-t566/main.tsx", "tests/trial-t566/app.css", os.path.join(RUN, "t566.mjs"))
for i in range(args.rounds):
    for is_tree in (False, True):
        for side in turn(i):
            got.setdefault("tree" if is_tree else "list", {}).setdefault(side, []).append(bench(side, bundle, is_tree))
if args.mem:
    for name, (folder, _) in APPS.items():
        build(folder, "src/main.tsx", "src/app.css", f"{folder}/dist/app.mjs")
        env = app_env(name, work)
        for i in range(args.mem):
            for side in turn(i):
                try:
                    got.setdefault(name, {}).setdefault(side, []).append(memory(side, name, env))
                except Exception as e:
                    print(name, side, "failed:", str(e)[-600:])
json.dump(got, open(args.out, "w"))
shutil.rmtree(work, ignore_errors=True)

print(f"{os.uname().machine}, {os.cpu_count()} processors, {args.rounds} rounds")
at = lambda xs, q: sorted(xs)[min(len(xs) - 1, int(q * len(xs)))]
mean = statistics.mean
print("\nMean of the rounds' medians (ms), +- the error of that mean; then the p95")
for shape in ("list", "tree"):
    for key in ("start", "show", "show_apply", "all", "all_apply", "scroll_new", "scroll_back"):
        line = f"{shape} {key:12}"
        for side in SIDES:
            rounds = [r[key] if isinstance(r.get(key), list) else [r[key]] for r in got[shape][side] if key in r]
            if not rounds:
                continue
            ms = [statistics.median(x) for x in rounds]
            line += f"  {side} {mean(ms):7.2f} +-{statistics.stdev(ms) / len(ms) ** 0.5 if len(ms) > 1 else 0:5.2f} p95 {at([x for r in rounds for x in r], .95):7.2f}"
        print(line)
print("\nMemory (MB), medians: private, and in use by the C library")
for name in ("list", "tree", "tasks", "files"):
    for when in ("open", "scrolled"):
        for side in ("before", "after", "again"):
            rs = [r[when] for r in got.get(name, {}).get(side, []) if when in r]
            if rs:
                ps = [r['private'] for r in rs]
                print(f"  mean {statistics.mean(ps):.2f} +- {statistics.stdev(ps) / len(ps) ** 0.5 if len(ps) > 1 else 0:.2f}, {len(ps)} runs")
                print(f"{name} {when:8} {side:6} private {statistics.median(r['private'] for r in rs):6.1f} ({min(r['private'] for r in rs):.1f} to {max(r['private'] for r in rs):.1f})  in use {statistics.median(r['in_use'] for r in rs):6.1f}")
