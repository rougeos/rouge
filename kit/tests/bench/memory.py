#!/usr/bin/env python3
"""Where the memory of a program of ours goes (T421): a real app, the smallest one, and the desktop's
own program, started in the headless session and read once at rest.

    python3 tests/bench/memory.py [--apps demo,tasks,files,shell] [--painter shipped,cpu] [--rounds 3] [--heap] [--stacks N]
                                  [--settle SECONDS]
                                  [--node PROGRAM --cli FILE --installed FOLDER] [--out FOLDER]

Two readings, each its own start:

- by mapping (/proc/PID/smaps): what the program alone holds and what it shares, for each kind of
  memory: Node's program, our module, the C library's pools, V8's heap, the drivers, the pictures of
  the window. `own` is what one more copy of the program adds: the pages it has written and nobody else has;
- with --heap, by holder: memory/heap.c keeps the call stacks of the allocations still held, so that
  the C library's memory is told by who asked for it, and what it holds with nobody using it. It needs gcc,
  and our module with its symbols (KIT_ADDON; the shipped one has none):
      cargo rustc --release -p kit-node-host -- -C strip=none
  The sampler adds about 1 MB of its own to the pools, so the totals are the first reading's.

--settle is how long a program is left alone before the reading: past its rest (KIT_REST_MS, T1086) for what
it holds once collected. With --env KIT_TRACE=1 what it said of its rests is printed too.

--node, --cli and --installed measure another build, as the image's: its Node, its launcher and the
folder of its apps, each in NAME/dist/app.mjs (KIT_ADDON and the fonts' variables name the rest).
A bench, not a check: it fails only when it cannot measure. Linux, in tests/lib/session.sh's session."""
import argparse, bisect, collections, json, os, re, shutil, statistics, struct, subprocess, sys, tempfile, time

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, os.path.join(HERE, "..", "lib"))
import kitapp  # noqa: E402
from kitapp import App, RESULTS  # noqa: E402

KIT = os.path.abspath(os.path.join(HERE, "..", ".."))
REPO = os.path.dirname(KIT)
POOL = 64 << 20  # the C library's further pools start at a multiple of this
PAGE = os.sysconf("SC_PAGE_SIZE")
SETTLE_S = 6
# Each program: its folder, its entry and its style sheet, and whether it opens a window (a piece of the
# desktop has surfaces, and says no first frame).
APPS = {
    "demo": (f"{KIT}/apps/demo", "src/main.tsx", "src/app.css", True),
    "tasks": (f"{KIT}/apps/tasks", "src/main.tsx", "src/app.css", True),
    "files": (f"{REPO}/apps/files", "src/main.tsx", "src/app.css", True),
    "shell": (f"{KIT}/apps/shell", "src/main.tsx", "src/app.css", False),
}
DRIVER = r"^lib(GL|EGL|GLX|GLES|OpenGL|gbm|drm|glapi|LLVM|vulkan|VkLayer|nvidia|cuda|gallium|spirv|SPIRV|sensors|elf)|vulkan|nvidia|gallium|mesa|_dri\.so"


def kind_of(path, start, end, perms, before):
    """What a mapping is: told by its file, and an anonymous one by its shape."""
    name = path.rsplit("/", 1)[-1]
    if path == "[heap]":
        return "C library: first pool"
    if path.startswith("[stack"):
        return "thread stacks"
    if not path or path.startswith("["):
        # A pool can be several mappings in a row, its first 2 MB one of them (huge pages).
        if perms.startswith("rw") and end - start <= POOL and (start % POOL == 0 or (
                before and before["end"] == start and before["kind"] == "C library: further pools")):
            return "C library: further pools"
        guard = before and not before["path"] and before["perms"] == "---p" and before["end"] == start and before["end"] - before["start"] <= 65536
        return "thread stacks" if guard and perms.startswith("rw") and end - start <= 16 << 20 else "other of its own (V8, large blocks)"
    if name.endswith(".node"):
        return "our native module"
    if re.match(r"node[\d.]*$", name):
        return "Node's program"
    if "libicu" in name:
        return "ICU"
    if re.match(r"/memfd:|/dev/shm/|/SYSV", path):
        return "window's pictures (shared with the compositor)"
    if re.match(r"/dev/(dri|nvidia)|anon_inode:|/dmabuf", path):
        return "graphics device"
    if re.search(DRIVER, name):
        return "graphics drivers"
    if re.search(r"\.(ttf|otf|ttc)$", name) or "fontconfig" in path:
        return "fonts"
    return "other libraries" if ".so" in name else "other files"


def smaps(pid):
    out = []
    for line in open(f"/proc/{pid}/smaps"):
        m = re.match(r"([0-9a-f]+)-([0-9a-f]+) (\S+) ([0-9a-f]+) \S+ \d+\s*(.*)", line)
        if m:
            start, end = int(m[1], 16), int(m[2], 16)
            out.append({"start": start, "end": end, "perms": m[3], "offset": int(m[4], 16), "path": m[5].removesuffix(" (deleted)"),
                        "kind": kind_of(m[5].removesuffix(" (deleted)"), start, end, m[3], out[-1] if out else None)})
            continue
        m = re.match(r"(\w+):\s+(\d+) kB", line)
        if m:
            out[-1][m[1]] = int(m[2])
    return out


def by_mapping(maps):
    rows = collections.defaultdict(lambda: collections.Counter())
    for m in maps:
        r = rows[m["kind"]]
        r["own"] += m["Private_Dirty"]
        r["clean"] += m["Private_Clean"]
        r["pss"] += m["Pss"]
        r["rss"] += m["Rss"]
        r["huge"] += m.get("AnonHugePages", 0)
    return {k: dict(v) for k, v in rows.items() if v["rss"]}


class Symbols:
    """An address of the process as `file!function`, from the files' own symbol tables."""

    def __init__(self, maps):
        self.maps = [m for m in maps if m["path"].startswith("/")]
        self.starts = [m["start"] for m in self.maps]
        self.tables, self.seen = {}, {}

    def table(self, path):
        if path in self.tables:
            return self.tables[path]
        loads, names = [], []
        try:
            with open(path, "rb") as f:
                head = f.read(64)
                if head[:4] == b"\x7fELF":
                    at, size, count = struct.unpack_from("<Q", head, 32)[0], *struct.unpack_from("<HH", head, 54)
                    f.seek(at)
                    for raw in (f.read(size) for _ in range(count)):
                        kind, _, offset, address, _, length = struct.unpack_from("<IIQQQQ", raw)
                        if kind == 1:
                            loads.append((offset, length, address))
            for more in ([], ["-D"]):
                for line in subprocess.run(["nm", "-C", "-n", "--defined-only", *more, path], capture_output=True, text=True).stdout.splitlines():
                    bits = line.split(" ", 2)
                    if len(bits) == 3 and bits[1] in "tTwWiuV":
                        names.append((int(bits[0], 16), bits[2]))
                if names:
                    break
        except OSError:
            pass
        names.sort()
        self.tables[path] = loads, [n[0] for n in names], [n[1] for n in names]
        return self.tables[path]

    def name(self, address):
        address -= 1  # a return address is the instruction after the call
        if address in self.seen:
            return self.seen[address]
        i = bisect.bisect_right(self.starts, address) - 1
        said = "?"
        if i >= 0 and address < self.maps[i]["end"]:
            m = self.maps[i]
            offset = address - m["start"] + m["offset"]
            loads, at, names = self.table(m["path"])
            address_in_file = next((offset - o + a for o, n, a in loads if o <= offset < o + n), offset)
            j = bisect.bisect_right(at, address_in_file) - 1
            said = f"{os.path.basename(m['path'])}!{names[j] if j >= 0 else '?'}"
        self.seen[address] = said
        return said


# Who holds an allocation: the first of its callers, from the inside out, that one of these knows.
HOLDERS = [(name, re.compile(pattern)) for name, pattern in (
    ("the software GPU", r"^lib(vulkan|LLVM|gallium|drm|EGL|GL)"),
    ("V8, new objects", r"SemiSpace|NewLargeObjectSpace|PagedNewSpace"),
    ("V8, kept objects", r"PagedSpace|LargeObjectSpace|OldGeneration"),
    ("V8, code and built-in objects", r"CodeRange|ReadOnly|EmbeddedData"),
    ("SQLite", r"!sqlite3|!pcache1|!btree"),
    ("ICU", r"!(icu_|u[a-z]+_)|^libicu"),
    ("fonts", r"rune_text_fonts|skrifa|fontique|read_fonts|fontconfig"),
    ("autocorrect", r"autocorrect"),
    ("accessibility", r"accesskit|atspi|rune_a11y"),
    ("text and glyphs", r"rune_text|parley|swash|zeno|glyph"),
    ("the CPU painter", r"cpu_boot|CpuPainter"),
    ("our tree", r"!<*kit_core::"),
    ("our elements", r"!<*kit_backend_rune::"),
    ("the renderer's elements", r"!<*rune_el::"),
    ("the renderer's tree and layout", r"!<*rune_(runtime|taffy|motion)|taffy"),
    ("the window and the display's protocol", r"wayland|winit|xkb|zbus|dbus"),
    ("the renderer, the rest", r"!<*rune"),
    ("Node, the rest", r"^node!"),
)]
REST = 2  # the last of them, only where no other knows any caller
NOBODY = re.compile(r"^heap\.so!|!(<?alloc::|<?core::|<?std::|<?hashbrown|__rust|__rdl|__rg|malloc|calloc|realloc|operator new|<alloc|<core|<std|<hashbrown)")


def holder_of(stack):
    for known in (HOLDERS[:-REST], HOLDERS[-REST:]):
        for frame in stack:
            for name, pattern in known:
                if pattern.search(frame):
                    return name
    return next((f.split("!")[0] for f in stack if not NOBODY.search(f)), "?")


def present(pid, start, end):
    """Which pages of a range are in memory."""
    with open(f"/proc/{pid}/pagemap", "rb") as f:
        f.seek(start // PAGE * 8)
        raw = f.read((end - start) // PAGE * 8)
    return [i for i, (v,) in enumerate(struct.iter_unpack("<Q", raw)) if v >> 63]


def by_holder(pid, path, stacks):
    open(f"{path}.{pid}.ask", "w").close()
    end = time.time() + 30
    while not os.path.exists(f"{path}.{pid}"):
        if time.time() > end:
            raise SystemExit("the sampler wrote nothing in 30 s: is it loaded?")
        time.sleep(0.1)
    maps = smaps(pid)
    symbols = Symbols(maps)
    held, own_maps, itself = [], [], None
    for line in open(f"{path}.{pid}"):
        bits = line.split()
        if bits[0] == "own":
            itself = int(bits[1], 16)
            if bits[4] != "0":
                print(f"the sampler lost {bits[4]} samples")
            continue
        (held if bits[0] == "h" else own_maps).append((int(bits[1], 16), int(bits[2]), int(bits[3]), [int(b, 16) for b in bits[4:]]))
    pools = sorted((m["start"], m["end"]) for m in maps if m["kind"].startswith("C library"))
    in_pool = lambda at: (i := bisect.bisect_right(pools, (at, 1 << 63)) - 1) >= 0 and at < pools[i][1]
    told, seen = collections.Counter(), collections.Counter()

    def tell(where, kb, stack):
        names = [symbols.name(a) for a in stack]
        told[where, holder_of(names)] += kb
        short = tuple(n for i, n in enumerate(names) if not NOBODY.search(n) and n != names[i - 1])[:stacks[1]]
        seen[where, holder_of(names), short] += kb

    blocks = []
    for at, size, _, stack in held:
        if in_pool(at):
            tell("pools", size / 1024, stack)
        elif size >= 64 << 10:
            blocks.append((at // PAGE * PAGE, at + size, "large blocks", stack))
    # A page of the other anonymous memory is the newest thing asked for there.
    ranges = [(at, at + size, "mappings", stack) for at, size, _, stack in own_maps] + blocks
    for m in maps:
        if m["kind"] != "other of its own (V8, large blocks)" or m["start"] == itself or not m["Private_Dirty"]:
            continue
        inside = [r for r in ranges if r[0] < m["end"] and r[1] > m["start"]]
        pages = collections.Counter()
        for i in present(pid, m["start"], m["end"]):
            at = m["start"] + i * PAGE
            pages[next((n for n in range(len(inside) - 1, -1, -1) if inside[n][0] <= at < inside[n][1]), None)] += 1
        for n, count in pages.items():
            if n is None:
                told["mappings", "not told"] += count * PAGE / 1024
                if stacks[0] and count * PAGE >= 256 << 10:
                    near = [f"{x['path'] or 'anonymous'} {x['perms']} {(x['end'] - x['start']) >> 10} KB" for x in maps if x["end"] == m["start"] or x["start"] == m["end"]]
                    print(f"{count * PAGE / 1048576:7.2f} MB  not told  {m['start']:x} {m['perms']} {(m['end'] - m['start']) >> 10} KB, beside {near}")
            else:
                tell(inside[n][2], count * PAGE / 1024, inside[n][3])
    resident = sum(m["Private_Dirty"] for m in maps if m["kind"].startswith("C library"))
    told["pools", "held by the C library, in use by nobody"] = resident - sum(v for (w, _), v in told.items() if w == "pools")
    for (where, holder, stack), kb in seen.most_common(stacks[0]):
        print(f"{kb / 1024:7.2f} MB  {where}  {holder}\n" + "\n".join(f"             {s[:230]}" for s in stack))
    return {f"{w}: {h}": kb for (w, h), kb in told.items()}


def start(name, painter, work, heap, more, added, settle, n=0):
    folder, _, _, _ = APPS[name]
    bundle = f"{folder}/dist/app.mjs"
    env = {"KIT_SYSTEM_HELPER": "/nonexistent"} if name in ("shell", "menu-bar") else {}
    if name == "tasks":
        env |= {"TASKS_DIR": os.path.join(REPO, "tasks"), "TASK_TOOL": os.path.join(REPO, "tools", "task")}
    if name == "files":
        # Its launcher gives it a folder of its own, and it does not start without one (T891).
        app_id = json.load(open(f"{folder}/package.json"))["kit"]["id"]
        env["XDG_DATA_HOME"] = os.path.join(work, app_id, "data")
        os.makedirs(env["XDG_DATA_HOME"], mode=0o700, exist_ok=True)
    if heap:
        env |= {"LD_PRELOAD": heap, "KIT_HEAP": os.path.join(work, "heap"), "KIT_HEAP_V8": os.path.join(work, "v8")}
    if added:
        # The app's own code runs in a worker, which no preload of Node's reaches.
        with open(f"{folder}/dist/memory.mjs", "w") as f:
            f.write("\n".join(open(p).read() for p in (bundle, *added)))
        bundle = f"{folder}/dist/memory.mjs"
    a = App(bundle=bundle, cwd=folder, size="1000x700" if APPS[name][3] else None, n=n, painter=painter, env=env | more)
    try:
        if APPS[name][3]:
            a.wait_first_frame(60)
        a.wait_sockets(30)
        end = time.time() + 30
        while True:
            try:
                if a.tree().get("children"):
                    break
            except OSError:  # it does not answer yet, or has ended
                pass
            if a.p.poll() is not None or time.time() > end:
                raise SystemExit(f"{name}: nothing on the screen\n" + open(a.err_path, errors="replace").read()[-3000:])
            time.sleep(0.1)
        time.sleep(settle)
        return a
    except BaseException:
        a.stop()
        raise


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--apps", default=",".join(APPS))
    ap.add_argument("--painter", default="shipped,cpu")
    ap.add_argument("--rounds", type=int, default=3)
    ap.add_argument("--heap", action="store_true")
    ap.add_argument("--stacks", default="0,8", help="with --heap: how many of the largest call stacks to print, and how deep")
    ap.add_argument("--node", default=kitapp.NODE)
    ap.add_argument("--cli", default=kitapp.CLI)
    ap.add_argument("--installed")
    ap.add_argument("--add", action="append", default=[], help="a file of JavaScript to run at the end of the app's bundle: a trial too")
    ap.add_argument("--env", action="append", default=[], help="KEY=VALUE for the program: a trial of a setting")
    ap.add_argument("--settle", type=float, default=SETTLE_S)
    ap.add_argument("--out", default=os.environ.get("KIT_JOB_FILES") or RESULTS)
    args = ap.parse_args()
    more = dict(e.split("=", 1) for e in args.env)
    added = args.add + ([os.path.join(HERE, "memory", "v8.mjs")] if args.heap else [])
    names, painters = args.apps.split(","), args.painter.split(",")
    for name in names:
        if args.installed:
            APPS[name] = (os.path.join(args.installed, name), None, None, name not in ("shell", "menu-bar"))
            continue
        folder, entry, css, _ = APPS[name]
        subprocess.run([kitapp.NODE, kitapp.CLI, "build", "--entry", entry, "--css", css, "--out", "dist/app.mjs"], cwd=folder, check=True, stdout=subprocess.DEVNULL, timeout=120)
    kitapp.NODE, kitapp.CLI = args.node, args.cli
    # The kernel counts a mapped file as the process's own until it is on the disk (T1011).
    os.sync()
    work = tempfile.mkdtemp(prefix="kit-memory-", dir="/tmp")
    heap = None
    said = []
    try:
        if args.heap:
            heap = os.path.join(work, "heap.so")
            subprocess.run(["gcc", "-O2", "-shared", "-fPIC", "-o", heap, os.path.join(HERE, "memory", "heap.c"), "-lm"], check=True)
        for r in range(args.rounds):
            for name in names:
                for painter in painters:
                    a = start(name, painter, work, heap, more, added, args.settle)
                    try:
                        one = {"app": name, "painter": painter, "first_ms": round(a.first["ms"] - a.spawn_ms) if a.first else None, "threads": len(os.listdir(f"/proc/{a.p.pid}/task")), "maps": by_mapping(smaps(a.p.pid)),
                               "kit": a.inspect.call("memory")}
                        if heap:
                            print(f"\n#### {name}, {painter}, who holds it", flush=True)
                            one["holders"] = by_holder(a.p.pid, os.path.join(work, "heap"), [int(x) for x in args.stacks.split(",")])
                            one["v8"] = json.load(open(os.path.join(work, f"v8.{a.p.pid}")))
                        said.append(one)
                        print(json.dumps({"app": name, "painter": painter, "own": round(sum(m["own"] for m in one["maps"].values()) / 1024, 1), "threads": one["threads"], "first_ms": one["first_ms"]}), flush=True)
                        for line in re.findall(r'\{"event":"trace-rest"[^{}]*\}', open(a.err_path, errors="replace").read()):
                            said_of = json.loads(line)
                            print(f"  {said_of['at'] / 1000 - a.spawn_ms / 1000:6.1f} s", {k: round(v, 1) if isinstance(v, float) else v for k, v in said_of.items() if k not in ("event", "at")}, flush=True)
                    finally:
                        a.stop()
    finally:
        shutil.rmtree(work, ignore_errors=True)
    with open(os.path.join(args.out, "memory.json"), "w") as f:
        json.dump(said, f)
    thp = open("/sys/kernel/mm/transparent_hugepage/enabled").read().strip()
    print(f"\n{os.uname().machine}, {os.cpu_count()} processors, huge pages {thp}, Node {subprocess.run([args.node, '--version'], capture_output=True, text=True).stdout.strip()}, MB, the median of {args.rounds} starts")
    for name in names:
        for painter in painters:
            runs = [s for s in said if (s["app"], s["painter"]) == (name, painter)]
            mid = lambda f: statistics.median([f(r) for r in runs]) / 1024
            kinds = sorted({k for r in runs for k in r["maps"]}, key=lambda k: -mid(lambda r: r["maps"].get(k, {}).get("own", 0)))
            print(f"\n**{name}**, painter {painter}, {runs[0]['threads']} threads, first frame after {[r['first_ms'] for r in runs]} ms\n\n| | Its own | of it in huge pages | Read from files, by it alone | With its share of what is shared |\n| --- | --- | --- | --- | --- |")
            cell = lambda k, f: f"{mid(lambda r: r['maps'].get(k, {}).get(f, 0)):.1f}"
            for k in kinds:
                print(f"| {k} | " + " | ".join(cell(k, f) for f in ("own", "huge", "clean", "pss")) + " |")
            print("| **In all** | " + " | ".join(f"{mid(lambda r: sum(m[f] for m in r['maps'].values())):.1f}" for f in ("own", "huge", "clean", "pss")) + " |")
            k = runs[-1]["kit"]
            print(f"\nmalloc: {json.dumps(k.get('malloc'))}\ntree: {json.dumps(k.get('tree'))}\npixels: {json.dumps(k.get('pixels'))}")
            if heap:
                print(f"V8: {json.dumps(runs[-1]['v8'])}\n\n| Who holds it | MB |\n| --- | --- |")
                for h in sorted({h for r in runs for h in r["holders"]}, key=lambda h: -mid(lambda r: r["holders"].get(h, 0))):
                    if (v := mid(lambda r: r["holders"].get(h, 0))) >= 0.05:
                        print(f"| {h} | {v:.1f} |")


if __name__ == "__main__":
    main()
