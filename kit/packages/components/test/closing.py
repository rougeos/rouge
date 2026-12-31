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
- **third-signal**: with a handler that never settles, a second SIGTERM while the first waits is
  the closing already under way (T579: under the app's unit the manager's stop follows the
  release of its name), and a third ends the process at once, by the signal, as a second would
  have without the framework.
- **ignored**: an app started with SIGHUP ignored (as under `nohup`) still ends at a hang-up,
  with the event and its write: the runtime sets the inherited disposition back to its default
  before the framework's code runs.
- **write** (T2231): a transaction of the app's database that is under way or waits for another's
  lock as the app is told to end, by a signal or its window's close, is committed, and the process
  ends as it is over; one that fails lets it end at once; one that takes longer than 4 s is cut
  off there, whole.
- **interface**: the closed window and SIGTERM again with the app on the drawing thread
  (KIT_THREAD=interface, docs/threads.md), where Node's loop is pumped from the renderer's.

Our compositor's binary as for the painter's check (painter.py): KIT_COMPOSITOR, or
target/compositor/rouge-compositor; without one its half prints UNJUDGED, except on arm64 in
the workflow, where a missing one is a FAIL. Linux, in the shard's sway session:

    python3 packages/components/test/closing.py

Each check prints PASS or FAIL with what it saw; the exit status is the number of failures."""
import json, os, re, shutil, signal, sqlite3, subprocess, sys, tempfile, time

HERE = os.path.dirname(os.path.abspath(__file__))
KIT = os.path.abspath(os.path.join(HERE, "..", "..", ".."))
sys.path.insert(0, HERE)
sys.path.insert(0, os.path.join(KIT, "tests", "lib"))
from checks import check, failures  # noqa: E402
from kitapp import App  # noqa: E402
from compositor import COMPOSITOR, ask, wait_for  # noqa: E402

BUNDLE = os.path.join(HERE, "app", "dist", "closing.mjs")
BOUND_MS = 200  # kit_core::backend::CLOSING_BOUND
# How long past the bound a held app may take to end: the process's own end and a loaded runner.
BOUND_LATE_MS = 250
# How long a quick close may take, the handler's 30 ms included.
QUICK_MS = BOUND_MS
HELD_MARGIN_MS = 300  # closing.rs, HELD_MARGIN
LATE_LINE = "did not finish closing within"
LOST_LINE = "a write of the app's database had not ended"
WRITES_WITHIN_MS = 4000  # closing.rs, WRITES_WITHIN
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
            print(f"T2231 at rest, {name}: ended after {ms} ms", flush=True)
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
        # The runtime (Node) sets an inherited ignored signal back to its default as it starts,
        # before any code of ours runs (seen with Node 26 on Linux, T432): so the hang-up ends the
        # app all the same, as it did before T432, and now with the event and its write.
        t = time.monotonic()
        os.kill(a.p.pid, signal.SIGHUP)
        code, ms = ended(a, t)
        w = written(out)
        check("closing.sway.ignored.SIGHUP", code == 0 and ms is not None and ms <= QUICK_MS and w is not None and w.get("reason") == "ended",
              {"status": code, "ms": ms, "written": w})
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
    a, out = start(work, "sway-third-signal", mode="never")
    try:
        t = time.monotonic()
        os.kill(a.p.pid, signal.SIGTERM)
        time.sleep(0.05)
        os.kill(a.p.pid, signal.SIGTERM)
        time.sleep(0.05)
        kept = a.p.poll() is None
        os.kill(a.p.pid, signal.SIGTERM)
        code, ms = ended(a, t)
        check("closing.sway.third-signal", kept and code == -signal.SIGTERM and ms is not None and ms < BOUND_MS,
              {"alive_after_second": kept, "status": code, "ms": ms})
    finally:
        a.stop()


def writes(work, label, end, hold=0, busy=5000, locked=None, env=None):
    """The app is ended by `end(a)` as a write of its own is under way: with `locked`, one that waits
    for our lock, which is let go after that many seconds (never, while the app lives, for 0).
    The rows, the status, the time from `end` and the app."""
    db, go = os.path.join(work, f"{label}.db"), os.path.join(work, f"{label}.go")
    other = sqlite3.connect(db, isolation_level=None)
    other.execute("PRAGMA journal_mode = WAL")
    other.execute("CREATE TABLE rows(n INTEGER)")
    a, out = start(work, label, env={"CLOSING_DB": db, "CLOSING_GO": go, "CLOSING_HOLD": str(hold),
                                     "CLOSING_BUSY": str(busy), **(env or {})})
    try:
        if locked is not None:
            other.execute("BEGIN IMMEDIATE")
        open(go, "w").close()
        if not wait_for(lambda: os.path.exists(go + ".begun"), 5):
            raise RuntimeError(f"{label}: the write did not begin")
        time.sleep(0.05)
        t = time.monotonic()
        end(a)
        is_shown = None
        if hold >= 1500:
            # The window goes at once, so that nobody sees the wait.
            time.sleep(0.5)
            tree = subprocess.run(["swaymsg", "-t", "get_tree", "-r"], capture_output=True, text=True, timeout=10, check=True).stdout
            is_shown = a.p.poll() is None and re.search(rf'"pid": ?{a.p.pid}\b', tree) is not None
        if locked:
            time.sleep(locked)
            other.execute("ROLLBACK")
        try:
            code = a.p.wait(8)
        except subprocess.TimeoutExpired:
            code = None
            a.p.kill()
            a.p.wait()
        ms = round((time.monotonic() - t) * 1000)
        if other.in_transaction:
            other.execute("ROLLBACK")
        rows = [r[0] for r in other.execute("SELECT n FROM rows ORDER BY n")]
        return {"status": code, "ms": ms, "rows": rows, "shown": is_shown, "written": written(out), "log": log_lines(a, LOST_LINE)[:1]}
    finally:
        a.stop()
        other.close()


def on_writes(work):
    term = lambda a: os.kill(a.p.pid, signal.SIGTERM)

    def kept(name, r, reason, least, most):
        check(f"closing.write.{name}", r["status"] == 0 and r["rows"] == [1, 2] and least <= r["ms"] <= most
              and (r["written"] or {}).get("reason") == reason and not r["log"] and (not r["shown"] or name == "interface"), r)

    kept("long", writes(work, "long", term, hold=1500), "ended", 1300, 1500 + QUICK_MS + BOUND_LATE_MS)
    kept("locked", writes(work, "locked", term, locked=0.8), "ended", 800, 800 + QUICK_MS + BOUND_LATE_MS)
    kept("closed", writes(work, "closed", sway_close, hold=600), "closed", 400, 600 + QUICK_MS + BOUND_LATE_MS)
    kept("interface", writes(work, "interface-long", term, hold=1500, env={"KIT_THREAD": "interface"}), "ended", 1300, 1500 + QUICK_MS + BOUND_LATE_MS)
    r = writes(work, "fails", term, busy=800, locked=0)
    check("closing.write.fails", r["status"] == 0 and r["rows"] == [] and r["ms"] <= 800 + QUICK_MS + BOUND_LATE_MS and not r["log"], r)
    r = writes(work, "too-long", term, hold=7000)
    check("closing.write.too-long", r["status"] == 0 and r["rows"] == [] and WRITES_WITHIN_MS <= r["ms"] <= WRITES_WITHIN_MS + HELD_MARGIN_MS + BOUND_LATE_MS
          and bool(r["log"]) and not r["shown"], r)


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
        on_writes(work)
        if os.access(COMPOSITOR, os.X_OK):
            on_ours(work)
        elif os.path.exists(os.path.join(KIT, "target", "compositor", "required")):
            check("closing.ours.compositor", False, f"no compositor at {os.path.relpath(COMPOSITOR, KIT)}, and this run must have one (arm64 in the workflow)")
        else:
            print(f"UNJUDGED closing.ours: SKIPPED, no compositor at {os.path.relpath(COMPOSITOR, KIT)} (KIT_COMPOSITOR; the kit workflow builds it with every run of kit's jobs, T437)", flush=True)
    finally:
        shutil.rmtree(work, ignore_errors=True)
    print(f"{len(failures)} failures", flush=True)
    return len(failures)


if __name__ == "__main__":
    sys.exit(main())
