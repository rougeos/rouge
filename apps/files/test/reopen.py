"""Real Files windows in headless sway. Only the in-process open request is test-driven."""
from contextlib import closing
import json
import math
import os
from pathlib import Path
import sqlite3
import sys
from statistics import median
import tempfile
import time

from check import APP, KIT, App, rows, click, check, failures
from kitapp import window_rect
from lifetime import sway_close
from painter import wait_for

sys.path.insert(0, str(KIT / "tests/bench"))
from bench import proc_cpu_ms

ID = json.loads((APP / "package.json").read_text())["kit"]["id"]
ROUNDS = int(os.environ.get("FILES_REOPENS", "3"))


def opened(root):
    db = root / "apps" / ID / "data/windows.sqlite"
    with closing(sqlite3.connect(db.as_uri() + "?mode=ro", uri=True)) as connection:
        return connection.execute("select window_key, path, selected from open_windows order by rowid").fetchall()


def usage(pid, home):
    proc = Path(f"/proc/{pid}")
    memory = {name.rstrip(":"): int(value) for name, value, *_ in
              (line.split() for line in (proc / "smaps_rollup").read_text().splitlines()
               if line.startswith(("Private_Dirty:", "Pss:")))}
    inode = f"ino:{home.stat().st_ino:x} "
    watches = []
    for info in (proc / "fdinfo").iterdir():
        try:
            watches.extend(line for line in info.read_text().splitlines() if line.startswith("inotify wd:"))
        except FileNotFoundError:
            pass
    return {**memory, "watches": len(watches), "home": any(inode in line for line in watches)}


def shipping_entry(root, home):
    # Measure idle work without the polling used by our in-process driver.
    bundle = str(APP / "dist/app.mjs")
    app = App(bundle=bundle, cwd=APP, size="980x600", args=["--title-bar", "hidden", "--windowless"],
              env={"HOME": str(root)})
    pid = app.p.pid
    try:
        assert wait_for(lambda: usage(pid, home)["home"], 8, .05)
        start = proc_cpu_ms(pid)
        time.sleep(.5)
        idle = usage(pid, home)
        idle["cpu_ms_in_half_second"] = proc_cpu_ms(pid) - start
        check("files-lifetime.shipping-windowless", window_rect(pid) is None and not opened(root)
              and idle["home"], idle)
    finally:
        app.stop()
    check("files-lifetime.windowless-ended", app.p.returncode == 0 and not opened(root), app.p.returncode)

    # Session end preserves the open row. Every subsequent user close must
    # retire only the new row while leaving this exact saved window intact.
    app = App(bundle=bundle, cwd=APP, size="980x600", args=["--title-bar", "hidden"], env={"HOME": str(root)})
    try:
        app.wait_first_frame()
        app.wait_sockets()
        app.inspect.idle(5)
        click(app, "files-table-File-0001")
        saved = opened(root)
    finally:
        app.stop()
    check("files-lifetime.session-end", app.p.returncode == 0 and len(saved) == 1
          and json.loads(saved[0][2]) == ["File-0001"] and opened(root) == saved, saved)
    return saved


def run(root):
    home = root / "user"
    home.mkdir()
    names = [f"File-{i:04d}" for i in range(999)]
    for name in names:
        (home / name).touch()
    saved = shipping_entry(root, home)
    app = App(bundle=str(APP / "dist/reopen.mjs"), cwd=APP, size="980x600",
              args=["--title-bar", "hidden", "--windowless"],
              env={"HOME": str(root), "FILES_TRIAL": str(root), "KIT_WATCH_DRAWN": "files-table-*"})
    pid = app.p.pid
    events = root / "events"

    def messages():
        return [json.loads(s) for s in events.read_text().splitlines()] if events.exists() else []

    def wait(condition):
        if not wait_for(lambda: app.p.poll() is not None or condition(), 8, 0.02) or app.p.poll() is not None:
            raise RuntimeError(f"Files did not reach expected state: {messages()[-2:]} "
                               + Path(app.err_path).read_text(errors="replace")[-1200:])

    try:
        wait(lambda: messages())
        app.wait_sockets()
        initial = usage(pid, home)
        check("files-lifetime.windowless", messages()[0].get("ready") == len(names)
              and window_rect(pid) is None and opened(root) == saved and initial["home"], initial)
        durations = {"warm": [], "racing": []}
        seen_keys = set()
        counts = []
        first_wrong = []
        first_rows = {"empty": 0, "previous": 0, "correct": 0}
        idle = []
        for i in range(2 * ROUNDS + 1):
            marker = f".revision-{i}"
            app.inspect.call("lists", record=True)
            racing = i % 2 == 1
            if racing:
                (root / f"rename-{i}").touch()
            elif i:
                (home / f".revision-{i-1}").rename(home / marker)
            else:
                (home / marker).touch()
            wait(lambda: messages()[-1].get("marker") == marker and window_rect(pid))
            event = messages()[-1]
            wait(lambda: rows(app)[:1] == [marker])
            app.inspect.idle(5)
            trace = app.inspect.call("lists", record=False)
            actual = rows(app)
            expected = [marker, *names]
            assert event["count"] == len(expected) and event["ready"] != racing, event
            assert len(actual) >= 16 and actual == expected[:len(actual)], actual[:24]
            # Compare every visible row to the generated order and to the
            # settled viewport. No empty or obsolete frame may precede it.
            def visible(frame):
                found = []
                for key, n in frame["nodes"].items():
                    if not key.startswith(("files-table-File-", "files-table-.revision-")):
                        continue
                    _, y, _, h = n["rect"]
                    if y < 600 and y + h > 0 and n["opacity"] >= .99 and not n["exiting"]:
                        found.append((y, key.removeprefix("files-table-"), n.get("label")))
                return sorted(found)

            drawn = [visible(f) for f in trace["drawn"]]
            assert drawn, "no frames recorded"
            if racing:
                first = drawn[0]
                first_rows["empty" if not first else "correct" if first[0][1] == marker else "previous"] += 1
            settled = drawn[-1]
            counts.append(len(settled))
            if (len(settled) < 16 or [r[1] for r in settled] != expected[:len(settled)]
                    or any(frame != settled for frame in drawn)):
                first_wrong.append([i, [(len(f), f[:1]) for f in drawn[:3]]])
            current = opened(root)
            assert current[:-1] == saved, current
            key, path, selected = current[-1]
            assert key not in seen_keys and not path and selected == "[]"
            seen_keys.add(key)
            if i:
                durations["racing" if racing else "warm"].append(event["ms"])
            if i == 2 * ROUNDS:
                break
            sway_close(pid)
            wait(lambda: window_rect(pid) is None and opened(root) == saved)
            time.sleep(.2)
            idle.append(usage(pid, home))

        check("files-lifetime.first-rows", not first_wrong, {"visible_counts": sorted(set(counts)), "racing": first_rows, "wrong": first_wrong[:2]})
        check("files-lifetime.last-close", all(m["home"] for m in idle) and len(seen_keys) == 2 * ROUNDS + 1,
              {"keys": len(seen_keys), "first_idle_KiB": idle[0], "last_idle_KiB": idle[-1]})
        for case, times in durations.items():
            check(f"files-lifetime.in-process-{case}", min(times) >= 0, {
                "n": len(times), "first_window_ms": round(messages()[1]["ms"], 2),
                "worker_heap_KiB_after_first_and_last_close": [m["heapUsed"] // 1024 for m in (messages()[2], event)],
                "median_ms": round(median(times), 2),
                "p95_ms": round(sorted(times)[math.ceil(.95 * len(times)) - 1], 2)})
        click(app, "files-table-" + marker)
        wait(lambda: json.loads(opened(root)[-1][2]) == [marker])
        (root / "quit").touch()
        code = app.p.wait(5)
        check("files-lifetime.quit", code == 0 and messages()[-1].get("reason") == "quit"
              and opened(root) == saved + [(key, "", json.dumps([marker]))], [messages()[-1], opened(root)])
    finally:
        app.stop()


if __name__ == "__main__":
    with tempfile.TemporaryDirectory(dir=os.environ.get("FILES_TEST_ROOT", KIT.parent / "build")) as name:
        run(Path(name).resolve())
    raise SystemExit(len(failures))
