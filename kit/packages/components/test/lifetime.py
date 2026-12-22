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
- **early-close** (T569): the person closes the window before the app has drawn into it (the app
  holds its first render LIFETIME_HOLD_MS, so the close lands before its JavaScript has
  connected): the app is told (its `onClose`, once), the process stays with no window and its
  `<Window>` is not rendered; a second start of the app, as its desktop entry starts it, then
  shows the window with its content. On sway and on ours; the window's trace (KIT_TRACE_WINDOW)
  is in the line.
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
# T569: an app of its own id, for a second start that reaches it (the others own no name).
EARLY = {"id": "io.rouge.test.LifetimeEarly", "runsWithoutWindow": True}
# How long the app holds its first render, so that the close lands before it has drawn: its window
# is mapped well within this of the start, and closed at once.
HOLD_MS = 1500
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


def folder(work, name, kit):
    """A folder whose package.json declares `kit`, for the app to start in."""
    d = os.path.join(work, name)
    os.mkdir(d)
    with open(os.path.join(d, "package.json"), "w") as f:
        json.dump({"name": "lifetime-" + name, "private": True, "kit": kit}, f)
    return d


class Started:
    def __init__(self, work, label, kit, args=(), env=None, wait_frame=True, size="400x300", wait_ready=True):
        self.out = os.path.join(work, f"{label}.jsonl")
        self.sock = os.path.join(work, f"{label}.sock")
        self.dir = folder(work, label, kit)
        self.a = App(bundle=BUNDLE, size=size, n=0, painter="cpu", cwd=self.dir, args=args,
                     env={"LIFETIME_OUT": self.out, "LIFETIME_SOCK": self.sock, **(env or {})})
        if not wait_ready:
            return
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


def traced(s):
    """The window's trace (KIT_TRACE_WINDOW) on the app's log, one short text a step: its side
    (b, the backend; a, the app), what, and its fields; a check's line holds 300 characters."""
    out = []
    for line in open(s.a.err_path, errors="replace"):
        if '"trace-window"' in line:
            try:
                t = json.loads(line[line.index("{"):])
            except ValueError:
                continue
            fields = " ".join(f"{k}={json.dumps(v)}" for k, v in t.items() if k not in ("event", "side", "what", "at"))
            out.append(f"{t.get('side', '?')[0]}:{t.get('what')} {fields}".strip())
    return out


def early_close(work, side, env, window, close):
    """T569, on one compositor: `window(s)` the app's window or None, `close(s, w)` the person's close."""
    s = Started(work, f"{side}-early", EARLY, env={"LIFETIME_HOLD_MS": str(HOLD_MS), "KIT_TRACE_WINDOW": "1", "KIT_NEW_INSTANCE": None, **env},
                wait_ready=False)
    try:
        w = wait_for(lambda: window(s), 10, 0.002)
        closed_at = time.time() * 1000
        if w:
            close(s, w)
        gone = bool(w) and wait_for(lambda: window(s) is None, 5, 0.01)
        rendered = wait_for(lambda: next((e["at"] for e in s.events() if e.get("event") == "render"), None), HOLD_MS / 1000 + 10, 0.02)
        if not wait_for(lambda: os.path.exists(s.sock), 10, 0.01):
            check(f"lifetime.{side}.early-close", False, {"socket": "the app's socket never came", "trace": traced(s)})
            return
        time.sleep(KEPT_WAIT_S)
        is_early = rendered is not None and closed_at < rendered
        told = len([e for e in s.events() if e.get("event") == "window-closed"])
        state = s.cmd("state")
        check(f"lifetime.{side}.early-close",
              is_early and gone and s.alive() and told == 1 and not state["isRendered"] and window(s) is None and not s.closings(),
              {"trace": traced(s), "closed_before_render_ms": round(rendered - closed_at) if rendered and w else None, "closed": gone, "alive": s.alive(),
               "onClose": told, "rendered": state["isRendered"], "window": window(s), "closing": s.closings()})
        # A second start, as the app's desktop entry starts it: it hands the running app an activate.
        p = subprocess.run([NODE, CLI, "start", "--bundle", BUNDLE, "--size", "400x300"], cwd=s.dir, capture_output=True, text=True, timeout=20,
                           env={k: v for k, v in dict(os.environ, **env).items() if k != "KIT_NEW_INSTANCE"})
        back = wait_for(lambda: window(s), 5, 0.02)
        check(f"lifetime.{side}.early-close.again", p.returncode == 0 and bool(back) and has_page(s),
              {"status": p.returncode, "window": back, "launches": [e["launch"]["kind"] for e in s.events() if e.get("event") == "launch"],
               "trace": traced(s)[-3:], "said": p.stderr.strip()[-200:]})
    finally:
        s.stop()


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
        early_close(work, "ours", ours, lambda s: next(iter(mapped()), None), lambda s, w: ask(ctl, {"cmd": "close", "id": w["id"]}))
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
        early_close(work, "sway", {}, lambda s: window_rect(s.pid), lambda s, w: sway_close(s.pid))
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
