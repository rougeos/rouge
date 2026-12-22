#!/usr/bin/env python3
"""The app's last moment as its process ends (T432; docs/app-structure.md, "When the process
ends"), on sway and on our compositor.

The app (test/app/closing.tsx, built by behaviour.sh) has two onClosing handlers: one finishes a
held write 30 ms after the event and writes why to a file, one throws. Checked:

- **closed**: the last window closed (sway's `kill`, our compositor's polite close): the write is
  on disk with the reason `closed`, the process ends with status 0 and within the bound, and the
  handler that throws is named in the app's log without stopping the other.
- **ended**: SIGTERM, SIGINT and SIGHUP each give the write with the reason `ended`, status 0.
- **bound**: a handler that never settles, and one that never returns (its thread held), end
  the process at the bound all the same (200 ms; at most BOUND_LATE_MS later), with one line in
  the log. With the app on the drawing thread, a handler that never returns holds the thread that
  would end the process: it is ended HELD_MARGIN_MS after the bound
  (crates/backend-rune/src/closing.rs).
- **second-signal**: a second SIGTERM while the first waits ends the process at once, by the
  signal, as it would have without the framework.
- **ignored**: an app started with SIGHUP ignored (as under `nohup`) is still there after a
  hang-up, and SIGTERM still gives the event. Node resets the inherited disposition at start,
  before the framework's code runs, so today this prints KNOWN with what the hang-up did.
- **interface**: the closed window and SIGTERM again with the app on the drawing thread
  (KIT_THREAD=interface, docs/threads.md), where Node's loop is pumped from the renderer's.

Our compositor's binary as for the painter's check (painter.py): KIT_COMPOSITOR, or
target/compositor/rouge-compositor; without one its half prints UNJUDGED, except on main, where
a missing one is a FAIL. Linux, in the shard's sway session:

    python3 packages/components/test/closing.py

Each check prints PASS or FAIL with what it saw; the exit status is the number of failures."""
import json, os, shutil, signal, subprocess, sys, tempfile, time

HERE = os.path.dirname(os.path.abspath(__file__))
KIT = os.path.abspath(os.path.join(HERE, "..", "..", ".."))
sys.path.insert(0, HERE)
sys.path.insert(0, os.path.join(KIT, "tests", "lib"))
from behaviour import check, failures  # noqa: E402
from kitapp import App  # noqa: E402
from painter import COMPOSITOR, ask, wait_for  # noqa: E402

BUNDLE = os.path.join(HERE, "app", "dist", "closing.mjs")
BOUND_MS = 200  # kit_core::backend::CLOSING_BOUND
# How long past the bound a held app may take to end: the process's own end and a loaded runner.
BOUND_LATE_MS = 250
# How long a quick close may take, the handler's 30 ms included.
QUICK_MS = BOUND_MS
HELD_MARGIN_MS = 300  # closing.rs, HELD_MARGIN
LATE_LINE = "did not finish closing within"
FAILED_LINE = "an onClosing handler failed"


def start(work, label, mode="write", env=None):
    out = os.path.join(work, f"{label}.json")
    a = App(bundle=BUNDLE, size="400x300", n=0, painter="cpu", cwd=KIT,
            env={"CLOSING_OUT": out, "CLOSING_MODE": mode, **(env or {})})
    a.wait_first_frame(30)
    a.wait_sockets()
    a.inspect.idle(5)
    return a, out


def ended(a, since):
    """The process's status and how long after `since` it ended (None, None if it did not within 5 s)."""
    try:
        code = a.p.wait(5)
    except subprocess.TimeoutExpired:
        a.p.kill()
        a.p.wait()
        return None, None
    return code, round((time.monotonic() - since) * 1000)


def signal_ignored(pid, sig):
    """Whether the process ignores `sig` (Linux: its SigIgn mask)."""
    for line in open(f"/proc/{pid}/status"):
        if line.startswith("SigIgn:"):
            return bool(int(line.split()[1], 16) >> (sig - 1) & 1)
    return False


def written(out):
    try:
        return json.load(open(out))
    except (OSError, ValueError):
        return None


def log_lines(a, needle):
    return [l.strip()[:200] for l in open(a.err_path, errors="replace") if needle in l]


def closes(where, work, close, env=None):
    """The last window closed by `close(a)`: the write, the reason, the status, the time."""
    a, out = start(work, f"{where}-closed", env=env)
    try:
        t = time.monotonic()
        close(a)
        code, ms = ended(a, t)
        w = written(out)
        check(f"closing.{where}.closed", code == 0 and ms is not None and ms <= QUICK_MS and w is not None and w.get("reason") == "closed",
              {"status": code, "ms": ms, "written": w})
        check(f"closing.{where}.a-failing-handler-is-logged", bool(log_lines(a, FAILED_LINE)) and w is not None,
              {"log": log_lines(a, FAILED_LINE)[:1]})
    finally:
        a.stop()


def sway_close(a):
    r = subprocess.run(["swaymsg", f"[pid={a.p.pid}] kill"], capture_output=True, text=True, timeout=10)
    if r.returncode:
        raise RuntimeError(f"swaymsg kill: {r.stdout}{r.stderr}")


def on_sway(work):
    closes("sway", work, sway_close)
    for sig in (signal.SIGTERM, signal.SIGINT, signal.SIGHUP):
        name = signal.Signals(sig).name
        a, out = start(work, f"sway-{name}")
        try:
            t = time.monotonic()
            os.kill(a.p.pid, sig)
            code, ms = ended(a, t)
            w = written(out)
            check(f"closing.sway.ended.{name}", code == 0 and ms is not None and ms <= QUICK_MS and w is not None and w.get("reason") == "ended",
                  {"status": code, "ms": ms, "written": w})
        finally:
            a.stop()
    # Started with the hang-up ignored, as `nohup` starts it: the child inherits the disposition.
    was = signal.signal(signal.SIGHUP, signal.SIG_IGN)
    try:
        a, out = start(work, "sway-ignored")
    finally:
        signal.signal(signal.SIGHUP, was)
    try:
        # Node itself sets an inherited ignored signal back to its default as it starts, before any
        # code of ours runs, so the framework cannot see that it was ignored (seen with Node 26 on
        # Linux, T432): then the hang-up ends the app, with the event, and this is KNOWN.
        ignored = signal_ignored(a.p.pid, signal.SIGHUP)
        os.kill(a.p.pid, signal.SIGHUP)
        time.sleep(0.5)
        kept = a.p.poll() is None
        if ignored:
            t = time.monotonic()
            os.kill(a.p.pid, signal.SIGTERM)
            code, ms = ended(a, t)
            w = written(out)
            check("closing.sway.ignored.SIGHUP", kept and code == 0 and w is not None and w.get("reason") == "ended",
                  {"alive-after-hangup": kept, "then-SIGTERM": {"status": code, "ms": ms, "written": w}})
        else:
            code, _ = ended(a, time.monotonic())
            print("KNOWN closing.sway.ignored.SIGHUP: Node resets an inherited ignored SIGHUP to its default at start, so the hang-up "
                  f"ended the app (status {code}, written {written(out)}); remove this mark if Node keeps it", flush=True)
    finally:
        a.stop()
    for mode in ("never", "hang"):
        a, out = start(work, f"sway-{mode}", mode=mode)
        try:
            t = time.monotonic()
            sway_close(a)
            code, ms = ended(a, t)
            check(f"closing.sway.bound.{mode}", code == 0 and ms is not None and BOUND_MS <= ms <= BOUND_MS + BOUND_LATE_MS and bool(log_lines(a, LATE_LINE)),
                  {"status": code, "ms": ms, "bound": BOUND_MS, "log": log_lines(a, LATE_LINE)[:1]})
        finally:
            a.stop()
    a, out = start(work, "sway-interface-hang", mode="hang", env={"KIT_THREAD": "interface"})
    try:
        t = time.monotonic()
        sway_close(a)
        code, ms = ended(a, t)
        late = BOUND_MS + HELD_MARGIN_MS
        check("closing.sway.bound.interface-hang", code == 0 and ms is not None and late <= ms <= late + BOUND_LATE_MS and bool(log_lines(a, LATE_LINE)),
              {"status": code, "ms": ms, "ended-by": late, "log": log_lines(a, LATE_LINE)[:1]})
    finally:
        a.stop()
    for label, end in (("closed", sway_close), ("ended", lambda a: os.kill(a.p.pid, signal.SIGTERM))):
        a, out = start(work, f"sway-interface-{label}", env={"KIT_THREAD": "interface"})
        try:
            t = time.monotonic()
            end(a)
            code, ms = ended(a, t)
            w = written(out)
            check(f"closing.sway.interface.{label}", code == 0 and ms is not None and ms <= QUICK_MS and w is not None and w.get("reason") == label,
                  {"status": code, "ms": ms, "written": w})
        finally:
            a.stop()
    a, out = start(work, "sway-second-signal", mode="never")
    try:
        t = time.monotonic()
        os.kill(a.p.pid, signal.SIGTERM)
        time.sleep(0.05)
        os.kill(a.p.pid, signal.SIGTERM)
        code, ms = ended(a, t)
        check("closing.sway.second-signal", code == -signal.SIGTERM and ms is not None and ms < BOUND_MS,
              {"status": code, "ms": ms})
    finally:
        a.stop()


def on_ours(work):
    name = "closing"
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
            check("closing.ours.start", False, {"log": open(log_path, errors="replace").read()[-1500:]})
            return

        def close(a):
            w = wait_for(lambda: next((w for w in ask(ctl, {"cmd": "windows"}).get("windows", []) if w.get("mapped")), None), 10)
            if not w:
                raise RuntimeError("our compositor shows no window of the app")
            r = ask(ctl, {"cmd": "close", "id": w["id"]})
            if not r.get("ok", True) or r.get("error"):
                raise RuntimeError(f"close: {r}")
        closes("ours", work, close, env={"XDG_RUNTIME_DIR": rt, "WAYLAND_DISPLAY": name})
    finally:
        comp.send_signal(signal.SIGTERM)
        try:
            comp.wait(10)
        except subprocess.TimeoutExpired:
            comp.kill()
        log.close()
        saved = os.path.join(KIT, "tests", "results", "closing")
        os.makedirs(saved, exist_ok=True)
        shutil.copy(log_path, os.path.join(saved, "compositor.log"))


def main():
    if not os.path.exists(BUNDLE):
        check("closing.app", False, f"no bundle at {os.path.relpath(BUNDLE, KIT)} (behaviour.sh builds it)")
        return len(failures)
    work = tempfile.mkdtemp(prefix="kit-closing-", dir="/tmp")
    try:
        on_sway(work)
        if os.access(COMPOSITOR, os.X_OK):
            on_ours(work)
        elif os.path.exists(os.path.join(KIT, "target", "compositor", "required")):
            check("closing.ours.compositor", False, f"no compositor at {os.path.relpath(COMPOSITOR, KIT)}, and this run must have one (main)")
        else:
            print(f"UNJUDGED closing.ours: SKIPPED, no compositor at {os.path.relpath(COMPOSITOR, KIT)} (KIT_COMPOSITOR; `ci painter` builds it)", flush=True)
    finally:
        shutil.rmtree(work, ignore_errors=True)
    print(f"{len(failures)} failures", flush=True)
    return len(failures)


if __name__ == "__main__":
    sys.exit(main())
