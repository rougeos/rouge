#!/usr/bin/env python3
"""Where the memory of the locked screen's program goes (T2484): the program as it ships, under our
compositor with no graphics card, read once at rest, beside the desktop's one program, an empty
program of ours and Node alone.

    python3 tests/bench/lock_memory.py [--only NAME,...] [--runs N] [--heap] [--settle SECONDS] [--out DIR]

Every figure is the proportional set size (Pss) of one process, in MB, by mapping as
tests/bench/memory.py tells them. With --heap, also by holder (memory/heap.c, and V8's own account):
it needs our module with its symbols (KIT_ADDON). The variants of the program are built from its
sources with one thing taken out, and are not kept. The program closes itself to the person's other
programs (launch.mjs), which would close it to this reader too: that call is taken out while the
bench runs, and put back. Linux, in tests/lib/session.sh's session, with
the compositor built (KIT_COMPOSITOR). A bench, not a check: it fails only when it cannot measure."""
import argparse, collections, contextlib, json, os, shutil, statistics, subprocess, sys, tempfile, time

HERE = os.path.dirname(os.path.abspath(__file__))
KIT = os.path.abspath(os.path.join(HERE, "..", ".."))
TESTS = os.path.join(KIT, "packages", "components", "test")
LOCK = os.path.join(KIT, "apps", "lock")
sys.path[:0] = [os.path.join(KIT, "tests", "lib"), HERE, os.path.join(LOCK, "test")]
from kitapp import CLI, NODE, PAINTER_ENV, Inspect  # noqa: E402
from compositor import COMPOSITOR, ask, stop, wait_for  # noqa: E402
import memory  # noqa: E402
import signIn  # noqa: E402

# name: (what runs, its bundle, the displays, their scale, the painter)
LOCK_OPEN = dict(kind="lock", bundle="app", size=(1920, 1080), scale=1, painter="shipped", screens=1)
SCENARIOS = {
    "node": dict(kind="node"),
    "empty": dict(kind="surface", size=(1920, 1080), scale=1, painter="shipped"),
    "desktop": dict(kind="desktop", size=(1920, 1080), scale=1, painter="shipped"),
    "lock-open": LOCK_OPEN,
    "lock-locked": LOCK_OPEN | dict(stage="locked"),
    "sign-in": LOCK_OPEN | dict(stage="sign-in"),
    "lock-two-screens": LOCK_OPEN | dict(screens=2),
    "lock-small": LOCK_OPEN | dict(size=(1280, 800)),
    "lock-dense": LOCK_OPEN | dict(size=(2880, 1800), scale=2),
    "lock-cpu": LOCK_OPEN | dict(painter="cpu"),
    "empty-cpu": dict(kind="surface", size=(1920, 1080), scale=1, painter="cpu"),
    "desktop-cpu": dict(kind="desktop", size=(1920, 1080), scale=1, painter="cpu"),
    "lock-locked-cpu": LOCK_OPEN | dict(stage="locked", painter="cpu"),
    # No Vulkan and no EGL driver to load: what is left when none is, drawn by the processor.
    "empty-no-driver": dict(kind="surface", size=(1920, 1080), scale=1, painter="cpu", env="no-driver"),
    "lock-no-driver": LOCK_OPEN | dict(painter="cpu", env="no-driver"),
    # The software driver alone, in place of every driver that the image carries.
    "empty-one-driver": dict(kind="surface", size=(1920, 1080), scale=1, painter="shipped", env="one-driver"),
    "lock-one-driver": LOCK_OPEN | dict(env="one-driver"),
    # The C library's pools: the launcher of an installed program sets two (os/files/kit-launcher/kit-react).
    "lock-locked-1": LOCK_OPEN | dict(stage="locked", arenas=1),
    "lock-locked-free": LOCK_OPEN | dict(stage="locked", arenas=0),
    "sign-in-1": LOCK_OPEN | dict(stage="sign-in", arenas=1),
    "sign-in-free": LOCK_OPEN | dict(stage="sign-in", arenas=0),
    "desktop-one-driver": dict(kind="desktop", size=(1920, 1080), scale=1, painter="shipped", env="one-driver"),
    "lock-still-clock": LOCK_OPEN | dict(stage="locked", bundle="still-clock"),
    "lock-no-gold": LOCK_OPEN | dict(bundle="no-gold"),
    "lock-bare-surface": LOCK_OPEN | dict(bundle="bare"),
}
LAUNCH = os.path.join(KIT, "packages", "cli", "node", "launch.mjs")
CLOSES = "!host.closeToOthers?.()"


@contextlib.contextmanager
def readable():
    """The program as one that can be read: see above."""
    text = open(LAUNCH).read()
    assert text.count(CLOSES) == 1, f"{CLOSES!r} is not once in {LAUNCH}"
    try:
        with open(LAUNCH, "w") as f:
            f.write(text.replace(CLOSES, "false"))
        yield
    finally:
        with open(LAUNCH, "w") as f:
            f.write(text)


ENVS = {
    "no-driver": {"VK_ICD_FILENAMES": "/nonexistent", "VK_DRIVER_FILES": "/nonexistent", "__EGL_VENDOR_LIBRARY_FILENAMES": "/nonexistent"},
    "one-driver": {"VK_DRIVER_FILES": f"/usr/share/vulkan/icd.d/lvp_icd.{os.uname().machine}.json"},
}


# Each variant: a file of the program, and what is written for what.
VARIANTS = {
    "still-clock": ("../../../packages/lock-look/src/lockClock.tsx",
                    '<AnimatedNumber value={minutes % (24 * 60)} format={HOURS_MINUTES} direction="up" hasSteadyWidth testID={`${timeID}-number`} />',
                    "{String(minutes % (24 * 60)) as never}"),
    "no-gold": ("lockGold.tsx", "  return (\n    <GoldBackground", "  return false && (\n    <GoldBackground"),
    "bare": ("lockProgram.tsx", "{(w, h) => <LockScreen ", "{(w, h) => false && <LockScreen "),
}


def build(folder, entry, css, out):
    subprocess.run([NODE, CLI, "build", "--entry", entry, "--css", css, "--out", out], cwd=folder, check=True, stdout=subprocess.DEVNULL, timeout=180)


def build_all():
    for name, (file, old, new) in VARIANTS.items():
        path = os.path.join(LOCK, "src", file)
        text = open(path).read()
        assert text.count(old) == 1, f"{name}: {old!r} is not once in {file}"
        try:
            with open(path, "w") as f:
                f.write(text.replace(old, new))
            build(LOCK, "src/main.tsx", "src/app.css", f"dist/{name}.mjs")
        finally:
            with open(path, "w") as f:
                f.write(text)
    build(LOCK, "src/main.tsx", "src/app.css", "dist/app.mjs")
    build(os.path.join(KIT, "apps", "shell"), "src/main.tsx", "src/app.css", "dist/app.mjs")
    build(os.path.join(TESTS, "app"), "severalSurfaces.tsx", "app.css", "dist/severalSurfaces.mjs")


def program(comp, bundle):
    """The process of the compositor's child that draws `bundle`."""
    for p in filter(str.isdigit, os.listdir("/proc")):
        with contextlib.suppress(OSError):
            args = open(f"/proc/{p}/cmdline").read().split("\0")
            above = int(open(f"/proc/{p}/stat").read().rsplit(")", 1)[1].split()[1])
            if above == comp and bundle in args:
                return int(p)
    return None


def busy(pid):
    """The processor time each thread of `pid` has had, in seconds."""
    used = collections.Counter()
    for thread in os.listdir(f"/proc/{pid}/task"):
        with contextlib.suppress(OSError):
            said = open(f"/proc/{pid}/task/{thread}/stat").read()
            name, rest = said[said.index("(") + 1:said.rindex(")")], said[said.rindex(")") + 2:].split()
            used[name] += (int(rest[11]) + int(rest[12])) / os.sysconf("SC_CLK_TCK")
    return used


def key_to_frame(told, times=8, rest=4, before=lambda: None):
    """The median milliseconds from a letter typed, after `rest` s with nothing to draw, to the program's picture of it."""
    took = []
    for i in range(times):
        time.sleep(rest)
        before()
        n = told(cmd="lock_state")["program"]["told"]
        start = time.monotonic()
        assert told(cmd="test_key", code=14 if i % 2 else 30).get("ok")
        def drawn():
            p = told(cmd="lock_state")["program"]
            return p["told"] > n and p["drawn"] == p["told"] and not told(cmd="frames")["due"]
        if not wait_for(drawn, 5, 0.001):
            return None
        took.append((time.monotonic() - start) * 1000)
    return round(statistics.median(took), 1)


def read(name, spec, work, settle, heap, stacks, minute, trim):
    rt = tempfile.mkdtemp(prefix="r", dir=work)
    if spec["kind"] == "node":
        p = subprocess.Popen([NODE, "-e", "setInterval(() => {}, 1e9)"])
        try:
            time.sleep(5)
            return {"maps": memory.by_mapping(memory.smaps(p.pid))}
        finally:
            p.kill()
            p.wait()
    sock, state = os.path.join(rt, "i"), os.path.join(rt, "s")
    folder, credentials = (os.path.join(rt, n) for n in ("shell.d", "credentials"))
    os.makedirs(folder)
    os.makedirs(credentials)
    env = dict(os.environ, XDG_RUNTIME_DIR=rt, KIT_LANG="en", ROUGE_COMPOSITOR_TEST_INPUT="1", CREDENTIALS_DIRECTORY=credentials)
    env.setdefault("KIT_ADDON", os.path.join(KIT, "target", "addon", "kit_node_host.node"))
    env.pop("WAYLAND_DISPLAY", None)
    env.pop("NOTIFY_SOCKET", None)
    mine = {"KIT_INSPECT": sock, "KIT_ADDON": env["KIT_ADDON"], **PAINTER_ENV[spec["painter"]]}
    if heap:
        mine |= {"LD_PRELOAD": heap, "KIT_HEAP": os.path.join(rt, "heap"), "KIT_HEAP_V8": os.path.join(rt, "v8")}
    mine |= ENVS.get(spec.get("env"), {})
    if spec.get("arenas", 2):
        mine["MALLOC_ARENA_MAX"] = str(spec.get("arenas", 2))
    stage = spec.get("stage", "open")
    args = ["--shell-folders", folder]
    if spec["kind"] == "lock":
        bundle = os.path.join(LOCK, "dist", f"{spec['bundle']}.mjs")
        source = LOCK
    elif spec["kind"] == "desktop":
        source = os.path.join(KIT, "apps", "shell")
        bundle = os.path.join(source, "dist", "app.mjs")
        mine |= {"KIT_SHELL": "1", "KIT_SYSTEM_HELPER": "/nonexistent"}
    else:
        source = None
        bundle = os.path.join(TESTS, "app", "dist", "severalSurfaces.mjs")
        mine |= {"KIT_SHELL": "1", "SEVERAL_STATE": state}
        with open(state, "w") as f:
            json.dump({"mounted": ["background"]}, f)
    if heap:
        # The app's own code runs in a worker, which no preload of Node's reaches.
        added = os.path.join(os.path.dirname(bundle), "memory.mjs")
        with open(added, "w") as f:
            f.write("\n".join(open(p).read() for p in (bundle, os.path.join(HERE, "memory", "v8.mjs"))))
        bundle = added
    said = " ".join(f"{k}={v}" for k, v in mine.items())
    command = f"/usr/bin/env {said} {NODE} {CLI} start {f'--app {source} ' if source else ''}--bundle {bundle}"
    with open(os.path.join(folder, "part.shell"), "w") as f:
        f.write(f"command = {command}\n" + ("lock = yes\n" if spec["kind"] == "lock" else ""))
    accounts = None
    if spec["kind"] == "lock":
        path = os.path.join(rt, "accounts")
        env["ROUGE_COMPOSITOR_TEST_CHECK"] = path
        args += ["--start", "locked"]
        if stage == "sign-in":
            accounts = signIn.Accounts(path)
            accounts.people = signIn.EVERYONE
            env |= {"XDG_SESSION_CLASS": "greeter", "HOME": rt, "USER": "greeter-of-the-bench"}
        if stage == "open":
            # The permission to start open, once.
            with open(os.path.join(credentials, "permit"), "w") as f:
                f.write(f"{int((time.clock_gettime(time.CLOCK_BOOTTIME) + 60) * 1e6)}\n")
    log_path = os.path.join(rt, "log")
    log = open(log_path, "w")
    w, h = spec["size"]
    comp = subprocess.Popen([COMPOSITOR, "--headless", "--size", f"{w}x{h}", "--scale", str(spec["scale"]), "--renderer", "pixman", "--socket", "wl",
                             "--control", "--wallpaper", "none", *args], cwd=KIT, env=env, stdout=log, stderr=subprocess.STDOUT)
    control = os.path.join(rt, "wl.control")
    told = lambda **order: ask(control, order)
    tail = lambda: open(log_path, errors="replace").read()[-3000:]
    try:
        def ready():
            if spec["kind"] == "lock":
                p = told(cmd="lock_state")["program"]
                return p["runs"] and p["told"] and p["drawn"] == p["told"]
            try:
                return any("shown" in (s.get("states") or []) for s in Inspect(sock).tree().get("children") or [])
            except Exception:  # not serving yet
                return False

        start = time.monotonic()
        if not wait_for(lambda: os.path.exists(control), 15) or not wait_for(ready, 60, 0.02):
            sys.exit(f"{name}: nothing drawn in a minute\n{tail()}")
        drawn_after = time.monotonic() - start
        if spec.get("screens", 1) > 1:
            assert told(cmd="test_screen_add", width=w, height=h).get("ok"), "no second display"
        time.sleep(settle)
        pid = program(comp.pid, bundle)
        if pid is None:
            sys.exit(f"{name}: its program is not found\n{tail()}")
        maps = memory.smaps(pid)
        files = collections.Counter()
        # The Vulkan drivers that are not the processor's own: what each would cost nobody.
        others = collections.Counter()
        for m in maps:
            if "/libvulkan_" in m["path"] and "libvulkan_lvp" not in m["path"]:
                others.update(pss=m["Pss"], own=m["Private_Dirty"])
            files[m["path"].rsplit("/", 1)[-1] or "(anonymous)"] += m["Pss"]
        one = {"maps": memory.by_mapping(maps), "kit": Inspect(sock).call("memory"), "files": dict(files.most_common(14)), "drawn_after_s": round(drawn_after, 2), "others": {k: round(v / 1024, 1) for k, v in others.items()}}
        if trim:
            total = lambda: round(sum(m["Pss"] for m in memory.smaps(pid)) / 1024, 1)
            typing = spec["kind"] == "lock" and stage != "open"
            latency = key_to_frame(told) if typing else None
            time.sleep(5)
            was = total()
            said = Inspect(sock).call("memory", trim=True)["malloc"]
            one["trim"] = {"before_mb": was, "after_mb": total(), "trim_ms": round(said["trim_ms"], 2), "free_held_mb_before": round(one["kit"]["malloc"]["free_held"] / 1048576, 1)}
            if typing:
                # Each letter is drawn after the memory was given back.
                one["trim"] |= {"key_ms": latency, "key_ms_after_trim": key_to_frame(told, rest=4, before=lambda: (Inspect(sock).call("memory", trim=True), time.sleep(0.5)))}
                one["trim"]["after_typing_mb"] = total()
        if minute:
            # 65 s hold one change of the minute, or two.
            before = busy(pid)
            time.sleep(65)
            one["cpu_in_65_s"] = {k: round(v, 2) for k, v in (busy(pid) - before).most_common(8)}
        if spec["kind"] == "lock":
            one["stage"] = told(cmd="lock_state")["lock"]["stage"]
            one["shown"] = told(cmd="lock_state")["program"]["shown"]
            with open(os.path.join(OUT, f"{name}.png"), "wb") as f:
                f.write(told(cmd="picture")["png"])
        if heap:
            print(f"\n#### {name}, who holds it", flush=True)
            one["holders"] = memory.by_holder(pid, os.path.join(rt, "heap"), stacks)
            one["v8"] = json.load(open(os.path.join(rt, f"v8.{pid}")))
        return one
    finally:
        stop(comp, log, log_path, f"lock-memory-{name}.log")
        shutil.copy(log_path, os.path.join(OUT, f"{name}.log"))
        for line in open(log_path, errors="replace"):
            if "is drawn on" in line or "surface is drawn" in line:
                print(f"PAINTER {name}: {line.split('kit: ', 1)[-1].strip()}", flush=True)
                break


def main():
    global OUT
    a = argparse.ArgumentParser()
    a.add_argument("--only", default=",".join(SCENARIOS))
    a.add_argument("--runs", type=int, default=2)
    a.add_argument("--heap", action="store_true")
    a.add_argument("--trim", action="store_true", help="also what the C library gives back when asked (malloc_trim), and the letter after it")
    a.add_argument("--minute", action="store_true", help="also each program's processor time over 65 s at rest")
    a.add_argument("--stacks", default="0,8")
    a.add_argument("--settle", type=float, default=35, help="V8 collects by itself for the first time 20 to 30 s after the start")
    a.add_argument("--out", default=os.environ.get("KIT_JOB_FILES") or os.path.join(KIT, "tests", "results", "lock-memory"))
    a = a.parse_args()
    if not os.access(COMPOSITOR, os.X_OK):
        sys.exit(f"no compositor at {COMPOSITOR} (KIT_COMPOSITOR)")
    OUT = a.out
    os.makedirs(OUT, exist_ok=True)
    build_all()
    os.sync()
    work = tempfile.mkdtemp(prefix="lm-", dir="/tmp")  # short: sockets
    heap = None
    try:
        if a.heap:
            heap = os.path.join(work, "heap.so")
            subprocess.run(["gcc", "-O2", "-shared", "-fPIC", "-o", heap, os.path.join(HERE, "memory", "heap.c"), "-lm"], check=True)
        rows = {}
        for name in a.only.split(","):
            with readable():
                runs = [read(name, SCENARIOS[name], work, a.settle, heap, [int(x) for x in a.stacks.split(",")], a.minute, a.trim) for _ in range(a.runs)]
            rows[name] = runs
            total = [sum(m["pss"] for m in r["maps"].values()) / 1024 for r in runs]
            print(f"RESULT {name}: {statistics.median(total):.1f} MB Pss {[round(t, 1) for t in total]} {runs[-1].get('stage', '')} shown={runs[-1].get('shown', '')} drawn after {[r.get('drawn_after_s') for r in runs]} s", flush=True)
            print(f"FILES {name}: " + ", ".join(f"{k} {v / 1024:.1f}" for k, v in runs[-1].get("files", {}).items()), flush=True)
            print(f"DRIVERS {name}: other drivers' MB {[r.get('others') for r in runs]}; drivers in all {[round(r['maps'].get('graphics drivers', {}).get('pss', 0) / 1024, 1) for r in runs]} Pss, {[round(r['maps'].get('graphics drivers', {}).get('own', 0) / 1024, 1) for r in runs]} own", flush=True)
            if a.trim:
                print(f"TRIM {name}: {[r.get('trim') for r in runs]}", flush=True)
            if a.minute:
                print(f"CPU {name}: {[round(sum(r['cpu_in_65_s'].values()), 2) for r in runs]} s of processor in 65 s; {runs[-1]['cpu_in_65_s']}", flush=True)
    finally:
        shutil.rmtree(work, ignore_errors=True)
    with open(os.path.join(OUT, f"lock-memory{'-heap' if a.heap else ''}.json"), "w") as f:
        json.dump(rows, f)
    mid = lambda runs, f: statistics.median([f(r) for r in runs]) / 1024
    kinds = sorted({k for runs in rows.values() for r in runs for k in r["maps"]},
                   key=lambda k: -max(mid(runs, lambda r: r["maps"].get(k, {}).get("pss", 0)) for runs in rows.values()))
    print(f"\n{os.uname().machine}, MB of Pss, the median of {a.runs} starts, {a.settle:.0f} s after the first picture\n")
    print("| | " + " | ".join(rows) + " |\n| --- |" + " --- |" * len(rows))
    for k in kinds:
        print(f"| {k} | " + " | ".join(f"{mid(runs, lambda r: r['maps'].get(k, {}).get('pss', 0)):.1f}" for runs in rows.values()) + " |")
    print("| **In all** | " + " | ".join(f"{mid(runs, lambda r: sum(m['pss'] for m in r['maps'].values())):.1f}" for runs in rows.values()) + " |")
    for name, runs in rows.items():
        k = runs[-1].get("kit")
        if k:
            print(f"\n{name}: malloc {json.dumps(k.get('malloc'))}, tree {json.dumps(k.get('tree'))}, pixels {json.dumps(k.get('pixels'))}")
        if "holders" in runs[-1]:
            print(f"{name}: V8 {json.dumps(runs[-1]['v8'])}\n\n| Who holds it | MB |\n| --- | --- |")
            for h, kb in sorted(runs[-1]["holders"].items(), key=lambda x: -x[1]):
                if kb >= 512:
                    print(f"| {h} | {kb / 1024:.1f} |")


if __name__ == "__main__":
    main()
