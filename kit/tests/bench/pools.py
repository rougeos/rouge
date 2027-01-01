#!/usr/bin/env python3
"""What the C library's memory pools cost an ordinary app of ours, and what a limit on them does to its
frames (T522). Each app is started with and without the limit (MALLOC_ARENA_MAX), in turns, so that a
slow machine is slow for both. Runs inside a headless session (tests/lib/session.sh).

    python3 tests/bench/pools.py [--apps messages,tasks,files,pictures] [--arms none,2,4,none-small,2-small] [--rounds 6]
                                 [--starts 10] [--painter cpu|shipped] [--out FILE]

The apps, with their window open: Messages (the prototype, its long conversation), the Tasks app over
the repository's own tasks, Files over a folder of 3,000 files, and `pictures` (pools/main.tsx), a long
list with pictures decoded beside it. Told of each:

- `start`: from the process's start to its first frame;
- `private`: its private memory (smaps' Private_Dirty) once open and at rest, and again after scrolling;
  `pools`: how much of it is in the pools of threads other than the first, and how many there are;
- `frame`: from one frame to the next while the list glides; `work`: a frame's own update and encoding.
  The longest ones are what a person sees, so p99 and the longest are told beside the middle.

`none` gives the variable a value the C library refuses, so that it uses its own limit. That it holds is seen from the count of pools. `-small` also has the C library ask for no huge pages:
where it does ask, each pool that is touched at all holds a whole one, 2 MB (`huge`). A bench, not a check: it fails only when it cannot measure.
"""
import argparse, json, os, random, re, shutil, statistics, subprocess, sys, tempfile, time

sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "lib"))
from kitapp import App, CLI, DEMO, NODE, RESULTS, RUN, Others, find  # noqa: E402

KIT = os.path.abspath(os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", ".."))
REPO = os.path.dirname(KIT)
REFUSED = "0"  # the least it takes is 1
SMALL_PAGES = {"GLIBC_TUNABLES": "glibc.malloc.hugetlb=0"}
ARMS = {
    "none": {"MALLOC_ARENA_MAX": REFUSED},
    "2": {"MALLOC_ARENA_MAX": "2"},
    "4": {"MALLOC_ARENA_MAX": "4"},
    "none-small": {"MALLOC_ARENA_MAX": REFUSED, **SMALL_PAGES},
    "2-small": {"MALLOC_ARENA_MAX": "2", **SMALL_PAGES},
}
POOL_BYTES = 64 << 20  # a pool's memory starts at a multiple of this
APPS = {
    "messages": (f"{KIT}/apps/prototypes/messages", "main.tsx", "../app.css", "messages-thread"),
    "tasks": (f"{KIT}/apps/tasks", "src/main.tsx", "src/app.css", "tasks-list-list"),
    "files": (f"{REPO}/apps/files", "src/main.tsx", "src/app.css", "files-table-list"),
    "pictures": (f"{KIT}/tests/bench/pools", "main.tsx", "app.css", "pools-list"),
}


def bundle_of(name):
    # The bench's own app is no package: its bundle is kept with the runs' files.
    return os.path.join(RUN, "pools.mjs") if name == "pictures" else f"{APPS[name][0]}/dist/app.mjs"


def prepare(names, work):
    """Builds the apps and makes what they show; each one's environment."""
    for name in names:
        folder, entry, css, _ = APPS[name]
        subprocess.run([NODE, CLI, "build", "--entry", entry, "--css", css, "--out", bundle_of(name)], cwd=folder, check=True,
                       stdout=subprocess.DEVNULL, timeout=120)
    # The kernel counts a mapped file as the process's own until it is on the disk: a module built or
    # copied just before would add its 32 MB to the first readings (T486).
    module = os.open(os.environ.get("KIT_ADDON") or os.path.join(KIT, "target", "addon", "kit_node_host.node"), os.O_RDONLY)
    os.fsync(module)
    os.close(module)
    env = {name: {} for name in names}
    if "tasks" in names:
        folder = os.path.join(work, "tasks")
        shutil.copytree(os.path.join(REPO, "tasks"), folder)
        for file in os.listdir(folder):  # all in a group that is open, so that there is a list to scroll
            if re.match(r"T\d+", file):
                path = os.path.join(folder, file)
                text = open(path).read()
                open(path, "w").write(re.sub(r"^status: .*$", "status: queued", text, count=1, flags=re.M))
        env["tasks"] = {"TASKS_DIR": folder, "TASK_TOOL": os.path.join(REPO, "tools", "task")}
    if "files" in names:
        home = os.path.join(work, "home")
        os.makedirs(os.path.join(home, "files"))
        for i in range(3000):
            open(os.path.join(home, "files", f"Document {i:04}.txt"), "w").close()
        # Its launcher gives it a folder of its own, and it does not start without one (T891).
        app_id = json.load(open(os.path.join(APPS["files"][0], "package.json")))["kit"]["id"]
        data = os.path.join(work, app_id, "data")
        os.makedirs(data, mode=0o700)
        env["files"] = {"HOME": home, "XDG_DATA_HOME": data}
    if "pictures" in names:
        from PIL import Image
        r, paths = random.Random(1), []
        for i in range(8):
            paths.append(os.path.join(work, f"{i}.jpg"))
            small = Image.frombytes("RGB", (80, 60), r.randbytes(80 * 60 * 3))
            small.resize((2400, 1800), Image.BICUBIC).save(paths[-1], quality=88)
        env["pictures"] = {"POOLS_PICTURES": ":".join(paths)}
    return env


def memory(pid):
    """In kB: the process's private memory, the part in the pools of threads other than the first, how
    many mappings those have, what of the process is in huge pages, and what of our module it counts as
    the process's own (about 1.3 MB; far more, and it was not on the disk yet)."""
    private = pools = count = huge = module = 0
    in_pool = in_module = False
    for line in open(f"/proc/{pid}/smaps"):
        m = re.match(r"([0-9a-f]+)-[0-9a-f]+ (\S+) \S+ \S+ (\d+)\s*(.*)", line)
        if m:
            in_module = m[4].endswith("kit_node_host.node")
            in_pool = int(m[1], 16) % POOL_BYTES == 0 and m[2] == "rw-p" and m[3] == "0" and not m[4]
            count += in_pool
        elif line.startswith("Private_Dirty:"):
            kb = int(line.split()[1])
            private += kb
            pools += kb if in_pool else 0
            module += kb if in_module else 0
        elif line.startswith("AnonHugePages:"):
            huge += int(line.split()[1])
    return {"private": private, "pools": pools, "count": count, "huge": huge, "module": module}


def start(name, arm, env, args):
    a = App(bundle=bundle_of(name), cwd=DEMO if name == "pictures" else APPS[name][0], size="1000x700", painter=args.painter,
            env={**env[name], **ARMS[arm]})
    try:
        first = a.wait_first_frame()
    except BaseException:
        a.stop()
        raise
    return a, round(first["ms"] - a.spawn_ms, 1)


def glide(a, list_id):
    """The list through its first 9,000 points and back, three times; the frames while it moved."""
    a.inspect.call("scroll", id=list_id, y=0)
    time.sleep(0.6)
    others = Others(os.getpgid(a.p.pid))
    a.inspect.call("lists", record=True)
    for _ in range(3):
        for y in (9000, 0):
            a.inspect.call("scroll", id=list_id, y=y, glide=1200)
            time.sleep(2.0)
    rec = a.inspect.call("lists", record=False)
    cores = others.stop().cores
    frames, work, before = [], [], None
    for f in rec["frames"]:
        at = next((r.get("offset") for r in f["lists"] if r.get("id") == list_id), None)
        began = f.get("started") or f["at"]
        if before and at != before[1] and began - before[0] < 500:
            frames.append(began - before[0])
            work.append((f.get("update") or 0) + (f.get("encode") or 0))
        before = (began, at)
    if len(frames) < 100:
        raise SystemExit(f"{list_id}: only {len(frames)} frames moved it, of {len(rec['frames'])}")
    return frames, work, cores


def run(name, arm, env, args):
    a, first = start(name, arm, env, args)
    list_id = APPS[name][3]
    try:
        a.wait_sockets()
        end = time.time() + 20
        while not find(a.tree(), list_id):
            if time.time() > end:
                raise SystemExit(f"{name}: no {list_id} on the screen in 20 s")
            time.sleep(0.1)
        time.sleep(5)
        opened = memory(a.p.pid)
        frames, work, cores = glide(a, list_id)
        time.sleep(3)
        return {"app": name, "arm": arm, "start": first, "opened": opened, "scrolled": memory(a.p.pid), "threads": len(os.listdir(f"/proc/{a.p.pid}/task")),
                "frames": frames, "work": work, "others": cores}
    finally:
        a.stop()


def spread(xs, digits=1):
    xs = sorted(xs)
    at = lambda q: round(xs[min(len(xs) - 1, int(q * len(xs)))], digits)
    return {"n": len(xs), "median": round(statistics.median(xs), digits), "p95": at(0.95), "p99": at(0.99), "max": at(1)}


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--apps", default=",".join(APPS))
    ap.add_argument("--arms", default="none,2")
    ap.add_argument("--rounds", type=int, default=6)
    ap.add_argument("--starts", type=int, default=10)
    ap.add_argument("--painter", default="cpu", choices=["cpu", "shipped"])
    ap.add_argument("--out", default=os.path.join(RESULTS, "pools.json"))
    args = ap.parse_args()
    names, arms = args.apps.split(","), args.arms.split(",")
    work = tempfile.mkdtemp(prefix="kit-pools-", dir="/tmp")
    runs, starts = [], {(n, arm): [] for n in names for arm in arms}
    try:
        env = prepare(names, work)
        in_turn = lambda i: arms if i % 2 == 0 else arms[::-1]  # so that neither always goes first
        for i in range(args.rounds):
            for name in names:
                for arm in in_turn(i):
                    r = run(name, arm, env, args)
                    runs.append(r)
                    starts[name, arm].append(r["start"])
                    print(json.dumps({k: r[k] for k in ("app", "arm", "start", "opened", "scrolled", "threads", "others")}
                                     | {"frame": spread(r["frames"]), "work": spread(r["work"])}), flush=True)
        for i in range(args.starts):
            for name in names:
                for arm in in_turn(i):
                    a, first = start(name, arm, env, args)
                    a.stop()
                    starts[name, arm].append(first)
    finally:
        shutil.rmtree(work, ignore_errors=True)
    json.dump({"runs": runs, "starts": {f"{n} {arm}": v for (n, arm), v in starts.items()}}, open(args.out, "w"))

    mb = lambda rs, when, key: "{:.1f} ({:.1f} to {:.1f})".format(*[f([r[when][key] for r in rs]) / 1024 for f in (statistics.median, min, max)])
    thp = open("/sys/kernel/mm/transparent_hugepage/enabled").read().strip()
    print(f"\n{os.uname().machine}, {os.cpu_count()} processors, huge pages {thp}, painter {args.painter}, {args.rounds} rounds in turn\n")
    print("| App | Pools | Private, open (MB) | Private, scrolled (MB) | In pools, open (MB) | Count | Huge pages, open (MB) | Start (ms) | Frame: median, p95, p99, longest (ms) | Work: the same | Over 25 ms |")
    print("| --- | --- | --- | --- | --- | --- | --- | --- | --- | --- | --- |")
    for name in names:
        for arm in arms:
            rs = [r for r in runs if (r["app"], r["arm"]) == (name, arm)]
            frames, works = ([x for r in rs for x in r[k]] for k in ("frames", "work"))
            told = lambda xs: "{median}, {p95}, {p99}, {max}".format(**spread(xs))
            s = spread(starts[name, arm])
            print(f"| {name} | {arm} | {mb(rs, 'opened', 'private')} | {mb(rs, 'scrolled', 'private')} | {mb(rs, 'opened', 'pools')} | "
                  f"{statistics.median([r['opened']['count'] for r in rs]):.0f} | {mb(rs, 'opened', 'huge')} | {s['median']} (p95 {s['p95']}, {s['n']}) | {told(frames)} | {told(works)} | "
                  f"{sum(x > 25 for x in frames)} of {len(frames)} |")


if __name__ == "__main__":
    main()
