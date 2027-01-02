"""Real Files windows in headless sway. Only the in-process open request is test-driven."""
import contextlib
from contextlib import closing
import json
import math
import os
from pathlib import Path
import shutil
import sqlite3
import subprocess
from unittest.mock import patch
import sys
from statistics import median
import tempfile
import time

from check import APP, KIT, MANIFEST, App, capture, rows, click, check, check_size, failures, launch_env, node
from kitapp import CLI, NODE, window_rect

# The components' first: the bench has a launches.py of its own.
sys.path[:0] = [str(KIT / "packages/components/test"), str(KIT / "tests/bench")]
from bench import proc_cpu_ms
from launches import owner_pid, pause
from lifetime import sway_close
from compositor import wait_for

ID = MANIFEST["kit"]["id"]
ROUNDS = int(os.environ.get("FILES_REOPENS", "3"))


def database_start(root):
    """Fail only the pre-migration copy, then reopen and try a rollback with a readable copy."""
    bundle = str(APP / "dist/app.mjs")
    env = {**launch_env(root), "KIT_LANG": "en"}
    path = Path(env["XDG_DATA_HOME"]) / "windows.sqlite"
    (root / "files" / "Work").mkdir(parents=True)

    def window_data(db):
        return (db.execute("PRAGMA user_version").fetchone(),
                db.execute("SELECT name, sql FROM sqlite_schema WHERE name != 'kit_kept' ORDER BY name").fetchall(),
                db.execute("SELECT * FROM open_windows").fetchall())

    with closing(sqlite3.connect(path)) as db:
        db.executescript("""
            CREATE TABLE open_windows(window_key TEXT PRIMARY KEY, path TEXT NOT NULL,
                selected TEXT NOT NULL, direction TEXT NOT NULL) STRICT;
            INSERT INTO open_windows VALUES ('saved', 'Work', '[]', 'ascending');
            PRAGMA user_version = 1;
        """)
        before = window_data(db)
    original = path.read_bytes()
    kept = path.with_name("windows.sqlite.before-change")
    # --require also runs inside the worker that opens Files' database.
    full = root / "full.cjs"
    full.write_text("""
        const fs = require("node:fs");
        const { join } = require("node:path");
        const copy = fs.copyFileSync;
        fs.copyFileSync = (source, ...rest) => {
            if (source === join(process.env.XDG_DATA_HOME, "windows.sqlite")) {
                throw Object.assign(new Error("no space"), { code: "ENOSPC" });
            }
            return copy(source, ...rest);
        };
    """)

    def refusal(name, title, advice):
        app.wait_sockets()
        assert wait_for(lambda: window_rect(app.p.pid), 8, .02)
        app.inspect.idle(5)
        status = node(app, "files-startup")
        check("files-startup." + name, status.get("label") == title and advice in status.get("description", "")
              and not node(app, "files-table-list"), [status.get("label"), status.get("description")])
        capture(app, "files-startup-" + name)
        click(app, "files-startup-quit")
        assert app.p.wait(5) == 0

    with patch.dict(os.environ, env):
        os.environ.pop("KIT_NEW_INSTANCE", None)
        app = App(bundle=bundle, cwd=APP, size=None, args=["--windowless"],
                  env={"NODE_OPTIONS": "--require=" + json.dumps(str(full))})
        try:
            app.wait_sockets()
            assert wait_for(lambda: owner_pid(ID) == app.p.pid, 8, .05)
            check("files-startup.quiet", window_rect(app.p.pid) is None, "background start")
            subprocess.run([NODE, CLI, "start", "--bundle", bundle], cwd=APP, check=True, timeout=10)
            refusal("full", "Not Enough Disk Space", "Free up space")
        finally:
            app.stop()
    check("files-startup.unchanged", path.read_bytes() == original and not kept.exists(), "version 1")

    app = App(bundle=bundle, cwd=APP, size=None, env=env)
    try:
        app.wait_first_frame()
        app.wait_sockets()
        assert wait_for(lambda: node(app, "files-table-list"))
    finally:
        app.stop()
    # Kit dates the copy inside the database (T2919). Compare the original
    # schema and rows here, then require both files to stay byte-identical.
    with closing(sqlite3.connect(kept.as_uri() + "?mode=ro", uri=True)) as copy:
        dates = copy.execute("SELECT datetime(saved) FROM kit_kept").fetchall()
        check("files-startup.backup", window_data(copy) == before and len(dates) == 1 and dates[0][0] is not None,
              "original version, schema and windows with one save time")
    backup = kept.read_bytes()
    with closing(sqlite3.connect(path)) as db:
        saved = db.execute("SELECT path FROM open_windows WHERE window_key = 'saved'").fetchone()
        check("files-startup.retry", saved == ("Work",)
              and db.execute("PRAGMA user_version").fetchone() == (8,), saved)
        db.execute("PRAGMA user_version = 9")
    newer = path.read_bytes()
    app = App(bundle=bundle, cwd=APP, size=None, env=env)
    try:
        refusal("newer", "Files Needs an Update", "Update Files")
    finally:
        app.stop()
    check("files-startup.no-rollback", path.read_bytes() == newer and kept.read_bytes() == backup,
          "both versions unchanged")


def opened(root, *, full=False, with_proof=False):
    """The saved windows, from a copy: the app keeps the database itself for its own process. The log is
    copied first, so that what goes from it into the database meanwhile is in one of the two at least."""
    db = root / "apps" / ID / "data/windows.sqlite"
    with tempfile.TemporaryDirectory() as into:
        with contextlib.suppress(FileNotFoundError):
            shutil.copy(f"{db}-wal", into)
        shutil.copy(db, into)
        with closing(sqlite3.connect(Path(into) / db.name)) as connection:
            # A selection first has a temporary marker. Only a completed identity
            # capture can bring the highlighted rows back after a session ends.
            where = " where selection_proof like '{%'" if with_proof else ""
            records = connection.execute(
                "select window_key, path, selected, direction from open_windows" + where + " order by rowid").fetchall()
    return records if full else [record[:3] for record in records]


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
    app = App(bundle=bundle, cwd=APP, size=None, args=["--windowless"],
              env=launch_env(root))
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
    app = App(bundle=bundle, cwd=APP, size=None, env=launch_env(root))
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


# The shipping bundle on the session bus, including the second CLI process.
# Remove the harness's opt-out of single-instance dispatch for this test only.
def activate(root, windowless):
    mode = "windowless" if windowless else "ordinary"
    home = root / "files"
    home.mkdir()
    marker = "first"
    (home / marker).touch()
    (home / "Z.txt").touch()
    work = home / "Work"
    child = work / "Child"
    child.mkdir(parents=True)
    (work / marker).touch()
    (child / "nested").touch()
    outside = root / "external-folder"
    outside.mkdir()
    bundle = str(APP / "dist/app.mjs")
    with patch.dict(os.environ, launch_env(root)):
        os.environ.pop("KIT_NEW_INSTANCE", None)
        app = App(bundle=bundle, cwd=APP, size=None,
                  args=["--windowless"] if windowless else ["--files", str(work)],
                  env={"KIT_WATCH_DRAWN": "files-table-*"})
        pid = app.p.pid

        work_rows = ["Child", "first"]

        def showing_work():
            return [row[1:] for row in opened(root)] == [("Work", "[]")] and rows(app) == work_rows

        def outside_refused():
            bus = subprocess.run(
                ["gdbus", "call", "--session", "--dest", ID, "--object-path", "/" + ID.replace(".", "/"),
                 "--method", "org.freedesktop.Application.Open", json.dumps([outside.as_uri()]), "{}"],
                capture_output=True, text=True, timeout=10)
            return (bus.returncode != 0 and "com.rougeos.Launch.NotInHome" in bus.stderr
                    and str(root) not in bus.stdout + bus.stderr and owner_pid(ID) == pid)

        def launch(*extra):
            start = time.time_ns() / 1e6
            result = subprocess.run([NODE, CLI, "start", "--bundle", bundle, *extra],
                                    cwd=APP, capture_output=True, text=True, timeout=10)
            assert result.returncode == 0, result.stderr
            assert wait_for(lambda: window_rect(pid), 8, .02)
            app.inspect.idle(5)
            app.inspect.present()
            return start

        try:
            app.wait_sockets()
            assert wait_for(lambda: usage(pid, home)["home"], 8, .05)
            assert wait_for(lambda: owner_pid(ID) == pid, 8, .05)
            if windowless:
                assert not opened(root) and window_rect(pid) is None
                refused = outside_refused()
                # Allow a wrongly delivered launch time to create a window or a saved row.
                time.sleep(.3)
                check("files-lifetime.windowless.refused-before-first-open",
                      refused and app.p.poll() is None and window_rect(pid) is None and not opened(root),
                      {"refused": refused, "saved": opened(root)})
                launch("--open", str(work))
            else:
                app.wait_first_frame()
                app.inspect.idle(5)
            check_size(app, f"files-lifetime.{mode}.window-size")
            check(f"files-lifetime.{mode}.open-folder", wait_for(showing_work), rows(app))
            click(app, "files-table-first")
            assert wait_for(lambda: json.loads(opened(root)[0][2]) == ["first"])
            original = opened(root, full=True)
            launch()

            def unchanged():
                return (app.p.poll() is None and window_rect(pid) is not None
                        and opened(root, full=True) == original and rows(app) == work_rows
                        and "selected" in node(app, "files-table-first").get("states", []))

            check(f"files-lifetime.{mode}.activate-visible", unchanged(), original)
            launch("--open", str(work))
            check(f"files-lifetime.{mode}.open-current", unchanged(), original)
            # Kit refuses an outside folder before delivery, on both launch routes.
            check(f"files-lifetime.{mode}.outside-home-bus", outside_refused() and unchanged(), rows(app))
            refused = subprocess.run([NODE, CLI, "start", "--bundle", bundle, "--files", str(outside)],
                                     cwd=APP, capture_output=True, text=True, timeout=10)
            check(f"files-lifetime.{mode}.outside-home", refused.returncode == 1
                  and len(refused.stderr.splitlines()) == 1 and "this app opens only what is in Files" in refused.stderr
                  and str(root) not in refused.stdout + refused.stderr and unchanged(),
                  {"status": refused.returncode, "rows": rows(app)})

            # Kit delivers both paths. Files declines a multi-folder request.
            launch("--files", str(home), str(child))
            check(f"files-lifetime.{mode}.multiple-folders", unchanged(), rows(app))

            # Kit refuses a regular file before delivery.
            refused = subprocess.run([NODE, CLI, "start", "--bundle", bundle, "--open", str(work / "first")],
                                     cwd=APP, capture_output=True, text=True, timeout=10)
            diagnostic = Path(app.err_path).read_text(errors="replace")
            said = refused.stderr.splitlines()
            check(f"files-lifetime.{mode}.unsupported-open", refused.returncode == 1
                  and len(said) == 1 and "this app does not open" in said[0] and "inode/directory" in said[0]
                  and unchanged() and str(root) not in diagnostic and "[Files] Open unsupported" not in diagnostic,
                  {"status": refused.returncode, "said": refused.stderr.replace(str(root), "$HOME")[-300:], "rows": rows(app)})

            key = original[0][0]
            # The bus allows ten calls per second. Start the next group in a fresh interval.
            pause()
            launch("--open", str(child))
            check(f"files-lifetime.{mode}.open-visible",
                  wait_for(lambda: opened(root) == [(key, "Work/Child", "[]")] and rows(app) == ["nested"]),
                  opened(root))
            sway_close(pid)
            assert wait_for(lambda: window_rect(pid) is None and not opened(root), 8, .02)
            launch("--files", str(work))
            check(f"files-lifetime.{mode}.open-closed",
                  wait_for(showing_work) and opened(root)[0][0] != key, opened(root))
            # Below the bus caller's rate before the next launch.
            time.sleep(.12)

            times = []
            keys = {opened(root)[0][0]}
            for i in range(int(os.environ.get("FILES_ACTIVATIONS", "1"))):
                sway_close(pid)
                assert wait_for(lambda: window_rect(pid) is None and not opened(root), 8, .02)
                if i == 0:
                    # Keep the original two-file Home workload for timed opens.
                    work.rename(root / "closed")
                # Stay below the bus caller's rate limit in repeated benchmarks.
                # The rename and launch themselves are adjacent.
                if i:
                    time.sleep(.12)
                app.inspect.call("lists", record=True)
                previous, marker = marker, f"revision-{i}"
                (home / previous).rename(home / marker)
                start = launch()
                if i == 0:
                    check_size(app, f"files-lifetime.{mode}.reopen-size")
                trace = app.inspect.call("lists", record=False)["drawn"]
                expected = [marker, "Z.txt"]
                assert rows(app) == expected and trace
                for frame in trace:
                    painted = sorted((n["rect"][1], name) for name in [previous, *expected]
                                     if (n := frame["nodes"].get("files-table-" + name))
                                     and n["opacity"] >= .99 and not n["exiting"])
                    assert [name for _, name in painted] == expected, painted
                # The Kit drawn trace uses wall-clock milliseconds. Includes
                # starting the second CLI, excludes waiting for inspect.idle.
                times.append(trace[0]["at"] - start)
                current = opened(root)
                assert len(current) == 1 and current[0][0] not in keys and current[0][1:] == ("", "[]")
                keys.add(current[0][0])
            check(f"files-lifetime.{mode}.activate-closed", min(times) >= 0, {
                "n": len(times), "keys": len(keys), "rows": expected,
                "median_ms": round(median(times), 2),
                "p95_ms": round(sorted(times)[math.ceil(.95 * len(times)) - 1], 2)})
            click(app, "files-table-" + marker)
            assert wait_for(lambda: json.loads(opened(root)[0][2]) == [marker])
            selected = opened(root)
        finally:
            app.stop()
        check(f"files-lifetime.{mode}.activate-ended", app.p.returncode == 0 and opened(root) == selected, selected)


def run(root):
    home = root / "files"
    home.mkdir()
    names = [f"File-{i:04d}" for i in range(999)]
    # A drawing inside a row shares the row's ID prefix. Count only the
    # generated rows, including every old revision so stale frames still fail.
    row_ids = {"files-table-" + name for name in names}
    row_ids.update(f"files-table-.revision-{i}" for i in range(2 * ROUNDS + 1))
    for name in names:
        (home / name).touch()
    saved = shipping_entry(root, home)
    app = App(bundle=str(APP / "dist/reopen.mjs"), cwd=APP, size=None,
              args=["--windowless"],
              env={**launch_env(root), "FILES_TRIAL": str(root), "KIT_WATCH_DRAWN": "files-table-*"})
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
            # The regular table starts with an 8 pt inset. Include a partial last row.
            _, top, _, height = node(app, "files-table-list")["bounds"]
            row_height = node(app, "files-table-" + marker)["bounds"][3]
            assert row_height == 24, row_height
            visible_count = math.ceil((height - 8) / row_height)
            assert len(actual) >= visible_count >= 16 and actual == expected[:len(actual)], actual[:24]
            # Compare every visible row to the generated order and to the
            # settled viewport. No empty or obsolete frame may precede it.
            def visible(frame):
                found = []
                for key, n in frame["nodes"].items():
                    if key not in row_ids:
                        continue
                    _, y, _, h = n["rect"]
                    if y < top + height and y + h > top and n["opacity"] >= .99 and not n["exiting"]:
                        found.append((y, key.removeprefix("files-table-"), n.get("label")))
                return sorted(found)

            drawn = [visible(f) for f in trace["drawn"]]
            assert drawn, "no frames recorded"
            if racing:
                first = drawn[0]
                first_rows["empty" if not first else "correct" if first[0][1] == marker else "previous"] += 1
            settled = drawn[-1]
            counts.append(len(settled))
            if ([r[1] for r in settled] != expected[:visible_count]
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
        database_start(Path(name).resolve())
    with tempfile.TemporaryDirectory(dir=os.environ.get("FILES_TEST_ROOT", KIT.parent / "build")) as name:
        run(Path(name).resolve())
    for windowless in (False, True):
        with tempfile.TemporaryDirectory(dir=os.environ.get("FILES_TEST_ROOT", KIT.parent / "build")) as name:
            activate(Path(name).resolve(), windowless)
    raise SystemExit(len(failures))
