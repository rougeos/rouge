"""The app's thread must not stop behind a window that looks alive (T062, docs/threads.md "Busy
state"). Three checks, each on a window started as the owner starts it:

1. The canvas in dev mode (`kit-canvas dev`, hot reload, its control API) survives a hot update of
   the stage followed by a switch between two entries with a fixture database. That sequence once
   closed the shown entry's database (the hot update re-ran the stage's effects), and the switch
   closed it a second time from a timer; the error ended the app's worker, which removed the
   control API's record and socket, and the window went on drawing while ignoring every click.
   After the switches, the control record must still be there, a press must still change the
   entry, and the log must hold no error of the app's.
2. A built app whose worker ends on an error nothing caught (the `crash` button of
   tests/bench/threads throws from a timer) says so in its log (the error, the exit code, and the
   backend's line that the app's thread has stopped) and is drawn busy for good.
3. A built app whose worker is stuck (a 3 s handler, no list waiting for rows) is drawn busy
   within the busy limit after the press, and not after the handler returns.

Run inside a headless session (tests/lib/session.sh), from kit/: test/worker.sh does both.
"""
import glob, json, os, subprocess, sys, tempfile, time

KIT = os.path.abspath(os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "..", ".."))
sys.path.insert(0, os.path.join(KIT, "tests", "lib"))
from kitapp import App, Inspect, InspectError, RESULTS, RUN, find  # noqa: E402
from waits import at_rest, wait_until  # noqa: E402

NODE = os.environ.get("KIT_NODE", "node")
CANVAS = os.path.join(KIT, "packages", "canvas", "node", "cli.mjs")
REACT = os.path.join(KIT, "packages", "cli", "node", "cli.mjs")
FOLDER = os.path.join(KIT, "apps", "prototypes", "files")
STAGE = os.path.join(KIT, "apps", "canvas", "src", "entryHost.tsx")
failures = []


def check(name, ok, detail):
    print(("PASS " if ok else "FAIL ") + name + ": " + json.dumps(detail)[:800], flush=True)
    if not ok:
        failures.append(name)


def walk(n):
    yield n
    for c in n.get("children", []):
        yield from walk(c)


def lines(path):
    out = []
    for l in open(path, errors="replace"):
        l = l.strip()
        if l.startswith("{"):
            try:
                out.append(json.loads(l))
                continue
            except ValueError:
                pass
        out.append({"text": l})
    return out


def wait(cond, timeout, step=0.1):
    end = time.time() + timeout
    while time.time() < end:
        r = cond()
        if r:
            return r
        time.sleep(step)
    return cond()


# ------------------------------------------------------------------ 1. the canvas

def canvas_check():
    work = tempfile.mkdtemp(prefix="kit-canvas-worker-")
    run = os.path.join(work, "run")
    sock = os.path.join(work, "inspect.sock")
    log = os.path.join(work, "canvas.log")
    env = dict(os.environ, KIT_CANVAS_RUN=run, KIT_CANVAS_STATE=os.path.join(work, "state.json"), KIT_INSPECT=sock, RUNE_CPU_FIRST="only")
    for k in ("KIT_CANVAS_MODE", "KIT_CANVAS_CONTROL", "KIT_CANVAS_SESSION", "KIT_CANVAS_SESSION_NAME"):
        env.pop(k, None)
    err = open(log, "w")
    p = subprocess.Popen([NODE, CANVAS, "dev", FOLDER, "--size", "1200x760"], cwd=KIT, env=env,
                         stdout=subprocess.DEVNULL, stderr=err, start_new_session=True)
    ins = Inspect(sock)
    orig = open(STAGE).read()

    def tree():
        return ins.call("tree")

    def rows():
        try:
            return {x["id"][len("entry:"):]: x for x in walk(tree()) if (x.get("id") or "").startswith("entry:")}
        except (OSError, InspectError):
            return {}

    def selected():
        return next((k for k, x in rows().items() if "selected" in (x.get("states") or [])), None)

    def idle():
        at_rest("worker.idle", lambda: ins.idle(3))
        time.sleep(0.3)

    def press(entry):
        ins.call("act", id="entry:" + entry, action="press")
        idle()

    def refreshes():
        return sum(1 for l in lines(log) if l.get("event") == "refresh" and l.get("updated", 0) > 0)

    try:
        found = wait(lambda: len(rows()) >= 2, 90, 0.3)
        if not found:
            raise RuntimeError("the canvas did not list its entries: " + open(log).read()[-2000:])
        ids = rows()
        main = next(k for k in ids if k.endswith("#Main"))
        photos = next(k for k in ids if k.endswith("#Photos"))
        record = lambda: glob.glob(os.path.join(run, "live-*.json"))
        wait_until("worker.record", record, 20, 0.3)
        before = record()
        press(main)
        # A hot update of the stage: its effects run again while the entry stays shown. The file
        # is put back at once (a second update), and however the test ends.
        n = refreshes()
        with open(STAGE, "w") as f:
            f.write(orig + "\n// a hot update (apps/canvas/test/worker.py)\n")
        wait_until("worker.update", lambda: refreshes() > n, 30, 0.1)
        n = refreshes()
        with open(STAGE, "w") as f:
            f.write(orig)
        wait_until("worker.update-back", lambda: refreshes() > n, 30, 0.1)
        idle()
        time.sleep(2.5)  # the stage closes a database it lets go of 2 s later
        press(photos)
        first = wait(lambda: selected() == photos and photos, 3)
        time.sleep(2.5)
        press(main)
        second = wait(lambda: selected() == main and main, 3)
        time.sleep(2.5)
        after = record()
        errs = [l for l in lines(log) if l.get("event") in ("app-error", "app-exit", "control-closed", "app-gone")
                or "database is not open" in l.get("text", "") or "app's JavaScript thread has stopped" in l.get("text", "")]
        busy = ins.call("busy")
        check("canvas.control-record-kept", bool(before) and after == before, {"before": before, "after": after})
        check("canvas.answers-after-hot-update", bool(first and second), {"pressed": [photos, main], "selected": [first, second]})
        check("canvas.no-app-error", not errs, errs[:5])
        check("canvas.not-busy", not busy.get("shown") and not busy.get("gone"), busy)
    finally:
        with open(STAGE, "w") as f:
            f.write(orig)
        p.terminate()
        try:
            p.wait(10)
        except subprocess.TimeoutExpired:
            os.killpg(p.pid, 9)
            p.wait()


# ------------------------------------------------------------------ 2 and 3. a built app

def built_checks():
    bundle = os.path.join(RUN, "threads.mjs")
    subprocess.run([NODE, REACT, "build", "--entry", "tests/bench/threads/main.tsx", "--out", bundle, "--css", "tests/bench/threads/app.css"],
                   cwd=KIT, check=True, capture_output=True, timeout=120)

    # 3. Stuck: a 3 s handler, nothing waiting for rows.
    a = App(bundle=bundle, size="900x700", n=21)
    try:
        a.wait_first_frame()
        a.wait_sockets()
        time.sleep(1.0)
        ins = a.inspect
        limit = ins.call("busy")["limit_ms"]
        t0 = time.time() * 1000
        ins.call("act", id="slow-3000", action="press")
        shown_at = None
        while time.time() * 1000 - t0 < 6000:
            b = ins.call("busy")
            if b["shown"] and shown_at is None:
                shown_at = round(time.time() * 1000 - t0)
            if shown_at is not None and not b["busy"]:
                break
            time.sleep(0.05)
        ins.idle(5)
        b = ins.call("busy")
        check("stuck.drawn-busy", shown_at is not None and shown_at <= limit + 500, {"limit_ms": limit, "shown_after_ms": shown_at})
        check("stuck.answered", not b["shown"] and not b["busy"] and not b.get("gone") and b.get("unanswered_events", 0) == 0, b)
        # An idle app is not drawn busy, however long it waits.
        time.sleep(limit / 1000 + 1)
        b = ins.call("busy")
        check("stuck.idle-not-busy", not b["shown"], b)
    finally:
        a.stop()

    # 2. Gone: an error nothing caught ends the worker.
    a = App(bundle=bundle, size="900x700", n=22)
    try:
        a.wait_first_frame()
        a.wait_sockets()
        time.sleep(0.5)
        ins = a.inspect
        ins.call("act", id="crash", action="press")
        b = wait(lambda: (lambda r: r if r.get("gone") else None)(ins.call("busy")), 5)
        b = b or ins.call("busy")
        log = lines(a.err_path)
        error = next((l for l in log if l.get("event") == "app-error"), None)
        exited = next((l for l in log if l.get("event") == "app-exit"), None)
        gone = next((l for l in log if l.get("event") == "app-gone"), None)
        check("gone.logged", bool(error and "on purpose" in error.get("error", "") and exited and exited.get("code") == 1 and gone),
              {"error": error, "exit": exited, "gone": gone})
        check("gone.drawn-busy", bool(b.get("gone") and b.get("shown")), b)
        # The picture, for a person to look at: the window dimmed, with the loader.
        shot = os.path.join(RESULTS, "worker-gone.png")
        time.sleep(0.5)  # the loader turns for as long as the window is open: it is never at rest
        ins.call("snapshot", path=shot)
        print("picture: " + shot, flush=True)
        check("gone.window-open", a.p.poll() is None and find(a.tree(), "count") is not None, {"exit": a.p.poll()})
    finally:
        a.stop()


def main():
    only = sys.argv[1:] or ["canvas", "built"]
    if "canvas" in only:
        canvas_check()
    if "built" in only:
        built_checks()
    print(f"{'FAIL' if failures else 'PASS'}: {len(failures)} failed" + (f" ({', '.join(failures)})" if failures else ""))
    sys.exit(1 if failures else 0)


if __name__ == "__main__":
    main()
