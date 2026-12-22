#!/usr/bin/env python3
"""An app that runs without a window (T486; docs/app-structure.md, "An app that runs without a
window"), on sway and on our compositor.

The app (test/app/lifetime.tsx, built by behaviour.sh) renders its window as a `<Window>` holding
a page of rows, and takes commands on a socket (open, close, quit, state). It is started in a
folder whose package.json declares `kit.runsWithoutWindow`, or one that does not. Checked:

- **kept**: the person's close (sway's `kill`) leaves the process running with no window, tells
  the app (its `onClose`), and sends no `closing`.
- **reopen**: the app renders its `<Window>` again: the window is back with its content (the
  inspect tree holds the page) and its first frame is on screen within REOPEN_MS of the command;
  REOPENS times, closed by the person between. The reopen's times and the cold start's are in the
  PASS line, the same measure: from the ask (the command; the process's start) to the first frame
  with the content on screen.
- **memory**: the kept process's private memory (smaps' Private_Dirty) with no window, under
  KEPT_PRIVATE_KB; its figure with the window open is in the line.
- **cycles**: a page of 1,000 buttons opened and closed 60 times, kept between: from close 40 to
  60 the memory grows within LATE_ROOM_KB, and after the last close it is within LEVEL_ROOM_KB of
  the windowless start's (T541: nothing of a closed window is kept, its room in the core's tables
  included).
- **list-cycles**: a list of 1,000 rows built from a template, opened and closed 30 times: the
  memory after the last close is within LIST_ROOM_KB of the tenth close's (T541: a list that goes
  takes its rows with it).
- **rest**: a page of 1,000 buttons opened and closed REST_CLOSES times, kept between, its
  private memory read with no collection of the check's own (what the machine holds): after the
  last close within REST_ROOM_KB of the REST_FROM-th, each read after a collection at rest (T541:
  the framework collects the worker's heap at the last close; react's release.ts). Its cycles
  reopen at once, which holds each of their closes' collection.
- **arenas**: the process runs with MALLOC_ARENA_MAX=2 (the launcher's one new start, `execve`,
  keeps its process id) and an app that does not declare it runs with the allocator's default.
- **quit**: asked to quit with its window open, then with none: `closing` with `quit`, status 0.
- **ended**: SIGTERM with no window: `closing` with `ended`, status 0.
- **windowless**: started with `--windowless`, it has no window until it renders one.
- **refused**: `--windowless` for an app that does not declare it, and the interface thread for
  one that does: the start ends with status 1 and one line saying why.
- **unchanged**: the same app, not declaring it, with its content in a `<Window>`: the close ends
  the process with `closing` `closed` and status 0, as before.
- **ours**: under our compositor, its polite close leaves the process and no mapped window, and
  the app's reopen maps one again.
- **declared** (T561): started with no `--size` and no `--title-bar`, the window takes the
  package.json's `kit.size` and `kit.titleBar`: at a plain start, after a start with no window,
  and at a reopen after the person's close; a flag goes over them. The size on sway and on ours,
  the title bar on ours (its `decorated`: the compositor's frame).

Our compositor's binary as for the painter's check (painter.py): KIT_COMPOSITOR, or
target/compositor/rouge-compositor; without one its half prints UNJUDGED, except on arm64 in the
workflow, where a missing one is a FAIL. Linux, in the shard's sway session:

    python3 packages/components/test/lifetime.py

Each check prints PASS or FAIL with what it saw; the exit status is the number of failures."""
import json, os, shutil, signal, subprocess, sys, tempfile, time

HERE = os.path.dirname(os.path.abspath(__file__))
KIT = os.path.abspath(os.path.join(HERE, "..", "..", ".."))
sys.path.insert(0, HERE)
sys.path.insert(0, os.path.join(KIT, "tests", "lib"))
from behaviour import check, failures  # noqa: E402
from kitapp import App, CLI, NODE, find, line_call, window_rect  # noqa: E402
from painter import COMPOSITOR, ask, wait_for  # noqa: E402

BUNDLE = os.path.join(HERE, "app", "dist", "lifetime.mjs")
KEPT = {"id": "io.rouge.test.Lifetime", "runsWithoutWindow": True}
PLAIN = {"id": "io.rouge.test.Lifetime"}
# The first size and the title bar an app declares (T561): not kit's default, nor the 400 by 300
# the other checks pass as a flag.
DECLARED_SIZE = [520, 340]
DECLARED = {"size": DECLARED_SIZE, "titleBar": "hidden"}
REOPENS = 5
# A reopen's first frame, its content mounted again: 5.1 to 10.7 ms in the workflow's container
# on the remote machine (arm64), against 48 to 57 ms for a cold start there (tests/bench/
# lifetime.py). The bound is for a loaded runner, still under any cold start.
REOPEN_MS = 50
# The kept process's private memory with no window. Set from this check's own figure in the
# workflow's container (see the PASS line), with room argued in the docs (docs/ci.md, `lifetime`).
KEPT_PRIVATE_KB = 48 * 1024
# How long the process is watched after its window's close before it counts as kept.
KEPT_WAIT_S = 1.0
# The kept memory is read once it is steady: two reads STEADY_GAP_S apart within STEADY_WITHIN of
# each other, for at most STEADY_FOR_S. Not the renderer's idle: that is asked of a window, and
# here the app has closed its window on purpose. The renderer keeps the closed window's host, and
# idle needs a frame presented with nothing stale; a closed window presents no frame (on the CPU
# painter there is no offscreen fallback either: it needs a GPU). Whether idle then holds depends
# on when the app's unmount lands against the window's teardown: it timed out on arm64
# behaviour-2 (run 51085737390), and 3 times in 5 on the remote container pinned to 4 CPUs, never
# at 2 CPUs nor with the unmount delayed 300 ms past the close (run 20261222-163256-585e).
# 200 ms is longer than the unmount and the frees after it take in the container (the kept check
# has already seen the content unmounted); 1% of about 33 MB is 330 kB, under any change that
# matters to a bound of 48 MB; 5 s is the wait the idle had.
STEADY_GAP_S = 0.2
STEADY_WITHIN = 0.01
STEADY_FOR_S = 5.0
# The cycles case (T541): a page of CYCLES_ROWS buttons, each with its handler, opened and closed
# BUTTON_CLOSES times, kept between. It levels off by the 20th close, the allocator keeping freed
# memory on pages a live allocation holds; so it is judged where it has levelled. A leak at each
# close shows as growth from close LATE_FROM to the last, within LATE_ROOM_KB; what a closed window
# keeps once (the core's room for its largest tree) shows in the last close over the windowless
# start, within LEVEL_ROOM_KB. Each is read after two forced collections and the release the
# backend asks of the allocator once the tree is empty (closing.rs), RELEASE_WAIT_S being past its
# 200 ms. From the remote machine's container (docs/ci.md, `lifetime`; job 13 of T541): ten runs
# grew -0.3 to 1.8 MB from close 40 to 60 and sat 20.1 to 24.1 MB over the start; with the
# reconciler keeping removed descendants, 51.3 MB and 170 MB; with the core's node map kept,
# -1.4 to 0.3 MB (that fault is bounded) and 47.1 to 50.8 MB.
CYCLES = 30
CYCLES_ROWS = 1000
BUTTON_CLOSES = 60
LATE_FROM = 40
LATE_ROOM_KB = 8 * 1024
LEVEL_ROOM_KB = 34 * 1024
RELEASE_WAIT_S = 0.5
# The list cycles case (T541): a list of LIST_ROWS rows that the core builds from a template,
# opened and closed CYCLES times; the private memory after the last close is within LIST_ROOM_KB
# of the LIST_FROM-th close's, past what the first windows leave loaded. Seven runs on the remote
# machine's container: 0.4 to 1.4 MB; with each list's scratch tree kept (the fault), 18.7 MB.
LIST_ROWS = 1000
LIST_FROM = 10
LIST_ROOM_KB = 4 * 1024
# The rest case (T541): the page of the cycles case, its memory read as it is, with no collection
# of the check's own: the worker's heap is what the framework's collection at rest gave back
# (react's release.ts). Without it Files held 115 to 123 MB at its 60th close, 40 to 43 with it.
# Close 10 to 60, on the remote machine's container: seven runs +2.4 to +4.5 MB (heap pages 7.7 to
# 8.5 MB), and seven more +2.9 to +9.2 MB (job 19); with the collection off (job 16), ten runs +30.9 to +62.3 MB, and with a full
# collection in its place (job 18), seven runs +25.5 to +61.2 MB: a room 6.8 MB above the worst
# good run, 14.9 MB below the lowest run with it off and 9.5 MB below the lowest with a full one.
REST_CLOSES = 60
REST_FROM = 10
REST_ROOM_KB = 16 * 1024


def folder(work, name, kit):
    """A folder whose package.json declares `kit`, for the app to start in."""
    d = os.path.join(work, name)
    os.mkdir(d)
    with open(os.path.join(d, "package.json"), "w") as f:
        json.dump({"name": "lifetime-" + name, "private": True, "kit": kit}, f)
    return d


class Started:
    def __init__(self, work, label, kit, args=(), env=None, wait_frame=True, size="400x300"):
        self.out = os.path.join(work, f"{label}.jsonl")
        self.sock = os.path.join(work, f"{label}.sock")
        self.a = App(bundle=BUNDLE, size=size, n=0, painter="cpu", cwd=folder(work, label, kit), args=args,
                     env={"LIFETIME_OUT": self.out, "LIFETIME_SOCK": self.sock, **(env or {})})
        if wait_frame:
            self.a.wait_first_frame(30)
        if not wait_for(lambda: os.path.exists(self.sock) or self.a.p.poll() is not None, 30, 0.01) or self.a.p.poll() is not None:
            raise RuntimeError("the app did not start: " + open(self.a.err_path, errors="replace").read()[-1500:])
        self.a.wait_sockets()

    @property
    def pid(self):
        return self.a.p.pid

    def cmd(self, c, timeout=10):
        return line_call(self.sock, {"cmd": c}, timeout)

    def events(self):
        try:
            return [json.loads(l) for l in open(self.out) if l.strip()]
        except OSError:
            return []

    def closings(self):
        return [e["reason"] for e in self.events() if e.get("event") == "closing"]

    def alive(self):
        return self.a.p.poll() is None

    def ended(self, timeout=5):
        try:
            return self.a.p.wait(timeout)
        except subprocess.TimeoutExpired:
            return None

    def private_kb(self):
        for line in open(f"/proc/{self.pid}/smaps_rollup"):
            if line.startswith("Private_Dirty:"):
                return int(line.split()[1])

    def environ(self, key):
        for kv in open(f"/proc/{self.pid}/environ", "rb").read().split(b"\0"):
            k, _, v = kv.decode(errors="replace").partition("=")
            if k == key:
                return v
        return None

    def stop(self):
        self.a.stop()

    def steady_private_kb(self):
        """Private memory once two reads STEADY_GAP_S apart agree within STEADY_WITHIN; the last
        read if they never do within STEADY_FOR_S (the bound then judges it)."""
        end = time.monotonic() + STEADY_FOR_S
        last = self.private_kb()
        while time.monotonic() < end:
            time.sleep(STEADY_GAP_S)
            now = self.private_kb()
            if last and abs(now - last) <= STEADY_WITHIN * last:
                return now
            last = now
        return last


def sway_close(pid):
    r = subprocess.run(["swaymsg", f"[pid={pid}] kill"], capture_output=True, text=True, timeout=10)
    if r.returncode:
        raise RuntimeError(f"swaymsg kill: {r.stdout}{r.stderr}")


def has_page(s):
    """The window's content is in the inspect tree."""
    try:
        return find(s.a.tree(), "page") is not None
    except Exception:
        return False


def median(xs):
    xs = sorted(xs)
    return xs[len(xs) // 2] if xs else None


def kept_on_sway(work):
    s = Started(work, "sway-kept", KEPT)
    try:
        cold_ms = round(s.a.first["ms"] - s.a.spawn_ms, 1)
        open_kb = s.private_kb()
        check("lifetime.sway.arenas", s.environ("MALLOC_ARENA_MAX") == "2", {"MALLOC_ARENA_MAX": s.environ("MALLOC_ARENA_MAX")})
        reopens, problems, kept_kb, first_outside = [], [], None, None
        for i in range(REOPENS):
            before = len([e for e in s.events() if e.get("event") == "window-closed"])
            sway_close(s.pid)
            time.sleep(KEPT_WAIT_S)
            closed = len([e for e in s.events() if e.get("event") == "window-closed"]) - before
            if i == 0:
                check("lifetime.sway.kept", s.alive() and window_rect(s.pid) is None and closed == 1 and not s.closings() and not s.cmd("state")["isRendered"],
                      {"alive": s.alive(), "window": window_rect(s.pid), "onClose": closed, "closing": s.closings()})
                kept_kb = s.steady_private_kb()
            if not s.alive():
                problems.append(f"round {i}: the process ended at the close")
                break
            t = time.monotonic()
            r = s.cmd("open")
            outside = round((time.monotonic() - t) * 1000, 1)
            shown = wait_for(lambda: window_rect(s.pid), 5, 0.02)
            if not shown or not has_page(s):
                problems.append(f"round {i}: window {shown}, page {has_page(s)}")
            reopens.append(r.get("ms"))
            if i == 0:
                first_outside = outside
        check("lifetime.sway.reopen", not problems and all(m is not None and m <= REOPEN_MS for m in reopens),
              {"reopen_ms": reopens, "median_ms": median(reopens), "first_outside_ms": first_outside,
               "cold_start_ms": cold_ms, "bound_ms": REOPEN_MS, "problems": problems})
        check("lifetime.sway.memory", kept_kb is not None and kept_kb <= KEPT_PRIVATE_KB,
              {"kept_private_kb": kept_kb, "open_private_kb": open_kb, "bound_kb": KEPT_PRIVATE_KB})
        # Asked to quit with its window open.
        s.cmd("quit")
        code = s.ended()
        check("lifetime.sway.quit.open", code == 0 and s.closings() == ["quit"], {"status": code, "closing": s.closings()})
    finally:
        s.stop()
    return cold_ms


def ends_on_sway(work):
    s = Started(work, "sway-quit-windowless", KEPT)
    try:
        sway_close(s.pid)
        wait_for(lambda: window_rect(s.pid) is None, 5, 0.02)
        time.sleep(0.2)
        s.cmd("quit")
        code = s.ended()
        check("lifetime.sway.quit.windowless", code == 0 and s.closings() == ["quit"], {"status": code, "closing": s.closings()})
    finally:
        s.stop()
    s = Started(work, "sway-ended", KEPT)
    try:
        sway_close(s.pid)
        wait_for(lambda: window_rect(s.pid) is None, 5, 0.02)
        time.sleep(0.2)
        t = time.monotonic()
        os.kill(s.pid, signal.SIGTERM)
        code = s.ended()
        ms = round((time.monotonic() - t) * 1000)
        check("lifetime.sway.ended.windowless", code == 0 and s.closings() == ["ended"], {"status": code, "ms": ms, "closing": s.closings()})
    finally:
        s.stop()


def settled_kb(s):
    """The kept process's private memory with no window, after two forced collections (the app's
    `memory` command) and the allocator's release (RELEASE_WAIT_S), once steady; with the
    collection's figures and the native side's (the core's tables, the allocator's bytes)."""
    js = s.cmd("memory")
    time.sleep(RELEASE_WAIT_S)
    kb = s.steady_private_kb()
    native = s.a.inspect.call("memory")
    return kb, {"heap_kb": js.get("heapUsedKb"), "host_nodes": js.get("nodes"), "tree_nodes": native["tree"]["nodes"],
                "template": native["tree"].get("template"), "malloc": native.get("malloc")}


def one_cycle(s):
    """The window opened by the app and closed by the person; its first frame's time."""
    r = s.cmd("open", 30)
    if not wait_for(lambda: window_rect(s.pid), 10, 0.02):
        raise RuntimeError("no window after open")
    sway_close(s.pid)
    wait_for(lambda: window_rect(s.pid) is None, 10, 0.02)
    wait_for(lambda: not s.cmd("state")["isRendered"], 10, 0.02)
    return r.get("ms")


def cycles_on_sway(work):
    """BUTTON_CLOSES opens and closes of a page of CYCLES_ROWS buttons, kept with no window between."""
    s = Started(work, "sway-cycles", KEPT, args=["--windowless"], env={"LIFETIME_ROWS": str(CYCLES_ROWS)}, wait_frame=False)
    try:
        time.sleep(KEPT_WAIT_S)
        start_kb, start = settled_kb(s)
        t = time.monotonic()
        opens = [one_cycle(s) for _ in range(LATE_FROM)]
        late_kb, late = settled_kb(s)
        opens += [one_cycle(s) for _ in range(BUTTON_CLOSES - LATE_FROM)]
        last_kb, last = settled_kb(s)
        secs = round(time.monotonic() - t, 1)
        check("lifetime.sway.cycles", last_kb - late_kb <= LATE_ROOM_KB and last_kb - start_kb <= LEVEL_ROOM_KB,
              {"start_kb": start_kb, f"close_{LATE_FROM}_kb": late_kb, f"close_{BUTTON_CLOSES}_kb": last_kb, "late_growth_kb": last_kb - late_kb,
               "late_room_kb": LATE_ROOM_KB, "over_start_kb": last_kb - start_kb, "level_room_kb": LEVEL_ROOM_KB,
               "median_open_ms": median([m for m in opens if m is not None]), "s": secs})
        # Whole, past the verdict line's length: the collection's and the native side's figures.
        print("  lifetime.sway.cycles " + json.dumps({"start": start, "late": late, "last": last}), flush=True)
    finally:
        s.stop()


def list_cycles_on_sway(work):
    """CYCLES opens and closes of a list of LIST_ROWS rows built from a template, kept with no
    window between: what a list that goes leaves behind (T541)."""
    s = Started(work, "sway-list-cycles", KEPT, args=["--windowless"], env={"LIFETIME_LIST": str(LIST_ROWS)}, wait_frame=False)
    try:
        time.sleep(KEPT_WAIT_S)
        t = time.monotonic()
        for _ in range(LIST_FROM):
            one_cycle(s)
        from_kb, at_from = settled_kb(s)
        for _ in range(CYCLES - LIST_FROM):
            one_cycle(s)
        last_kb, last = settled_kb(s)
        secs = round(time.monotonic() - t, 1)
        check("lifetime.sway.list-cycles", last_kb - from_kb <= LIST_ROOM_KB,
              {f"close_{LIST_FROM}_kb": from_kb, f"close_{CYCLES}_kb": last_kb, "growth_kb": last_kb - from_kb, "room_kb": LIST_ROOM_KB, "s": secs})
        print("  lifetime.sway.list-cycles " + json.dumps({"from": at_from, "last": last}), flush=True)
    finally:
        s.stop()


def rest_on_sway(work):
    """REST_CLOSES opens and closes of the cycles case's page, kept with no window between, read
    with no collection of the check's own."""
    s = Started(work, "sway-rest", KEPT, args=["--windowless"], env={"LIFETIME_ROWS": str(CYCLES_ROWS)}, wait_frame=False)

    def rest_kb():
        time.sleep(RELEASE_WAIT_S)
        return s.steady_private_kb()

    try:
        time.sleep(KEPT_WAIT_S)
        start_kb = rest_kb()
        t = time.monotonic()
        for _ in range(REST_FROM):
            one_cycle(s)
        from_kb = rest_kb()
        at_from = s.cmd("rest")
        for _ in range(REST_CLOSES - REST_FROM):
            one_cycle(s)
        last_kb = rest_kb()
        last = s.cmd("rest")
        secs = round(time.monotonic() - t, 1)
        # Each cycle reopens at once, so its close's collection is held (react's release.ts); the
        # reads wait past it, so each read follows one.
        check("lifetime.sway.rest", last_kb - from_kb <= REST_ROOM_KB and at_from.get("releases", 0) >= 1 and last.get("releases", 0) > at_from.get("releases", 0),
              {"start_kb": start_kb, f"close_{REST_FROM}_kb": from_kb, f"close_{REST_CLOSES}_kb": last_kb, "growth_kb": last_kb - from_kb,
               "room_kb": REST_ROOM_KB, "collections": last.get("releases"), "held": last.get("held"), "max_collection_ms": last.get("maxMs"), "s": secs})
        print("  lifetime.sway.rest " + json.dumps({"from": at_from, "last": last}), flush=True)
    finally:
        s.stop()


def windowless_on_sway(work):
    s = Started(work, "sway-windowless", KEPT, args=["--windowless"], wait_frame=False)
    try:
        time.sleep(KEPT_WAIT_S)
        none_at_start = s.alive() and window_rect(s.pid) is None and not s.cmd("state")["isRendered"]
        r = s.cmd("open")
        shown = wait_for(lambda: window_rect(s.pid), 5, 0.02)
        check("lifetime.sway.windowless", none_at_start and bool(shown) and has_page(s) and r.get("ms") is not None,
              {"no_window_at_start": none_at_start, "window": shown, "first_frame_ms": r.get("ms")})
    finally:
        s.stop()


def sized(rect):
    """A window's size, [width, height], from sway's rect or our compositor's answer."""
    return [rect["width"], rect["height"]] if rect else None


def declared_on_sway(work):
    """T561: the declared first size, at each way of starting, with no --size."""
    s = Started(work, "sway-declared", {**PLAIN, **DECLARED}, size=None)
    try:
        w = window_rect(s.pid)
        check("lifetime.sway.declared.start", sized(w) == DECLARED_SIZE, {"window": sized(w), "declared": DECLARED_SIZE})
    finally:
        s.stop()
    s = Started(work, "sway-declared-flag", {**PLAIN, **DECLARED}, size="600x400")
    try:
        w = window_rect(s.pid)
        check("lifetime.sway.declared.flag", sized(w) == [600, 400], {"window": sized(w), "flag": [600, 400], "declared": DECLARED_SIZE})
    finally:
        s.stop()
    s = Started(work, "sway-declared-windowless", {**KEPT, **DECLARED}, args=["--windowless"], wait_frame=False, size=None)
    try:
        time.sleep(KEPT_WAIT_S)
        s.cmd("open")
        w = wait_for(lambda: window_rect(s.pid), 5, 0.02)
        check("lifetime.sway.declared.windowless", sized(w) == DECLARED_SIZE, {"window": sized(w), "declared": DECLARED_SIZE})
        sway_close(s.pid)
        wait_for(lambda: window_rect(s.pid) is None, 5, 0.02)
        time.sleep(0.2)
        s.cmd("open")
        w = wait_for(lambda: window_rect(s.pid), 5, 0.02)
        check("lifetime.sway.declared.reopen", s.alive() and sized(w) == DECLARED_SIZE, {"alive": s.alive(), "window": sized(w), "declared": DECLARED_SIZE})
    finally:
        s.stop()


def refused(work):
    for label, kit, args, env, needle in (
        ("refused-windowless", PLAIN, ["--windowless"], {}, "--windowless is for an app that runs without a window"),
        ("refused-interface", KEPT, [], {"KIT_THREAD": "interface"}, "runs its JavaScript in a worker"),
    ):
        d = folder(work, label, kit)
        p = subprocess.run([NODE, CLI, "start", "--bundle", BUNDLE, "--size", "400x300", *args], cwd=d, env=dict(os.environ, **env),
                           capture_output=True, text=True, timeout=60)
        check(f"lifetime.{label}", p.returncode == 1 and needle in p.stderr and len(p.stderr.strip().splitlines()) == 1,
              {"status": p.returncode, "stderr": p.stderr.strip()[-300:]})


def unchanged_on_sway(work, kept_cold_ms):
    s = Started(work, "sway-plain", PLAIN)
    try:
        cold_ms = round(s.a.first["ms"] - s.a.spawn_ms, 1)
        check("lifetime.sway.plain-arenas", s.environ("MALLOC_ARENA_MAX") != "2", {"MALLOC_ARENA_MAX": s.environ("MALLOC_ARENA_MAX")})
        sway_close(s.pid)
        code = s.ended()
        check("lifetime.sway.unchanged", code == 0 and s.closings() == ["closed"] and not [e for e in s.events() if e.get("event") == "window-closed"],
              {"status": code, "closing": s.closings(), "cold_start_ms": cold_ms, "kept_cold_start_ms": kept_cold_ms})
    finally:
        s.stop()


def on_ours(work):
    name = "lifetime"
    rt = os.path.join(work, name)
    os.mkdir(rt, 0o700)
    env = dict(os.environ, XDG_RUNTIME_DIR=rt, ROUGE_COMPOSITOR_TEST_INPUT="1")
    env.pop("WAYLAND_DISPLAY", None)
    env.pop("NOTIFY_SOCKET", None)
    log_path = os.path.join(rt, "compositor.log")
    log = open(log_path, "w")
    comp = subprocess.Popen([COMPOSITOR, "--headless", "--size", "1200x800", "--scale", "1", "--renderer", "pixman",
                             "--socket", name, "--control", "--no-shell-folders"], cwd=KIT, env=env, stdout=log, stderr=subprocess.STDOUT)
    ctl = os.path.join(rt, name + ".control")
    try:
        if not wait_for(lambda: os.path.exists(ctl), 15):
            check("lifetime.ours.start", False, {"log": open(log_path, errors="replace").read()[-1500:]})
            return

        def mapped():
            return [w for w in ask(ctl, {"cmd": "windows"}).get("windows", []) if w.get("mapped")]

        ours = {"XDG_RUNTIME_DIR": rt, "WAYLAND_DISPLAY": name}
        declared_on_ours(ours, mapped, ctl, work)
        s = Started(work, "ours-kept", KEPT, env=ours)
        try:
            w = wait_for(lambda: next(iter(mapped()), None), 10)
            if not w:
                check("lifetime.ours.kept", False, "our compositor shows no window of the app")
                return
            r = ask(ctl, {"cmd": "close", "id": w["id"]})
            time.sleep(KEPT_WAIT_S)
            check("lifetime.ours.kept", s.alive() and not mapped() and not s.closings() and not r.get("error"),
                  {"alive": s.alive(), "mapped": mapped(), "closing": s.closings(), "close": r})
            a = s.cmd("open")
            back = wait_for(lambda: next(iter(mapped()), None), 5, 0.02)
            check("lifetime.ours.reopen", bool(back) and has_page(s) and a.get("ms") is not None,
                  {"window": back, "first_frame_ms": a.get("ms")})
        finally:
            s.stop()
    finally:
        comp.send_signal(signal.SIGTERM)
        try:
            comp.wait(10)
        except subprocess.TimeoutExpired:
            comp.kill()
        log.close()
        saved = os.path.join(KIT, "tests", "results", "lifetime")
        os.makedirs(saved, exist_ok=True)
        shutil.copy(log_path, os.path.join(saved, "compositor.log"))


def declared_on_ours(ours, mapped, ctl, work):
    """T561 under our compositor: the declared size and the title bar it hides, at the start and
    at the reopen after the close; --title-bar shown goes over the declared hidden."""
    def window():
        return wait_for(lambda: next(iter(mapped()), None), 10, 0.02)

    def seen(w):
        return {"size": sized(w), "decorated": (w or {}).get("decorated")}

    s = Started(work, "ours-declared", {**KEPT, **DECLARED}, env=ours, size=None)
    try:
        w = window()
        check("lifetime.ours.declared.start", sized(w) == DECLARED_SIZE and w.get("decorated") is False, {**seen(w), "declared": DECLARED})
        if w:
            ask(ctl, {"cmd": "close", "id": w["id"]})
            wait_for(lambda: not mapped(), 5, 0.02)
            time.sleep(0.2)
            s.cmd("open")
            w = window()
            check("lifetime.ours.declared.reopen", sized(w) == DECLARED_SIZE and w.get("decorated") is False, {**seen(w), "declared": DECLARED})
    finally:
        s.stop()
        wait_for(lambda: not mapped(), 5, 0.05)
    s = Started(work, "ours-declared-flag", {**PLAIN, **DECLARED}, args=["--title-bar", "shown"], env=ours, size=None)
    try:
        w = window()
        check("lifetime.ours.declared.flag", sized(w) == DECLARED_SIZE and w.get("decorated") is True, {**seen(w), "flag": "shown", "declared": DECLARED})
    finally:
        s.stop()
        wait_for(lambda: not mapped(), 5, 0.05)


def main():
    if not os.path.exists(BUNDLE):
        check("lifetime.app", False, f"no bundle at {os.path.relpath(BUNDLE, KIT)} (behaviour.sh builds it)")
        return len(failures)
    work = tempfile.mkdtemp(prefix="kit-lifetime-", dir="/tmp")
    try:
        kept_cold = kept_on_sway(work)
        ends_on_sway(work)
        windowless_on_sway(work)
        declared_on_sway(work)
        cycles_on_sway(work)
        list_cycles_on_sway(work)
        rest_on_sway(work)
        refused(work)
        unchanged_on_sway(work, kept_cold)
        if os.access(COMPOSITOR, os.X_OK):
            on_ours(work)
        elif os.path.exists(os.path.join(KIT, "target", "compositor", "required")):
            check("lifetime.ours.compositor", False, f"no compositor at {os.path.relpath(COMPOSITOR, KIT)}, and this run must have one (arm64 in the workflow)")
        else:
            print(f"UNJUDGED lifetime.ours: SKIPPED, no compositor at {os.path.relpath(COMPOSITOR, KIT)} (KIT_COMPOSITOR; the kit workflow builds it with every run of kit's jobs, T437)", flush=True)
    finally:
        shutil.rmtree(work, ignore_errors=True)
    print(f"{len(failures)} failures", flush=True)
    return len(failures)


if __name__ == "__main__":
    sys.exit(main())
