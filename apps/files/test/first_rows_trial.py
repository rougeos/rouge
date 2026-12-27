"""T2003 hosted trial. Run under dbus-run-session with the Files bundle built."""
import json
import os
from pathlib import Path
import tempfile
import time

from reopen import APP, ID, App, launch_env, opened, owner_pid, rows
from compositor import ask, wait_for
from content_size import Session
from lifetime import activate


def now():
    return time.time_ns() / 1e6


def pair(root, session, painter, number, output):
    home = root / "user"
    home.mkdir()
    # Open either Home or another folder cold. Change Home immediately before Activate.
    folder = home / "Work" if number % 2 else home
    folder.mkdir(exist_ok=True)
    before = [f"Before-{number}-{i}.txt" for i in range(4)]
    after = [f"After-{number}-{i}.txt" for i in range(4)]
    cold = [f"Child-{number}-{i}.txt" for i in range(4)] if folder != home else before
    for name in before:
        (home / name).touch()
    if folder != home:
        for name in cold:
            (folder / name).touch()

    trace = output / f"{painter}-{number}.jsonl"
    meta = trace.with_suffix(".json")
    info = {"painter": painter, "folder": folder.name, "before": before, "cold": cold, "again": after}
    env = {**launch_env(root), **session.env, "KIT_NEW_INSTANCE": None, "KIT_FIRST_ROWS": str(trace)}
    args = ["--files", str(folder)] if folder != home else []
    info["start"] = now()
    env["KIT_LAUNCHED_AT"] = str(info["start"])
    app = App(bundle=str(APP / "dist/app.mjs"), size=None, cwd=APP, painter=painter, args=args, env=env)

    def settle(label, path):
        # Wait for natural presentation before asking anything through inspect.
        assert wait_for(lambda: session.window(), 10, .02), "no mapped window"
        time.sleep(.35)
        app.inspect.idle(5)
        info[label + "Rows"] = rows(app)
        info[label + "Owner"] = owner_pid(ID) == app.p.pid
        info[label + "Path"] = [r[1] for r in opened(root)] == [path]
        info[label + "End"] = now()

    try:
        app.wait_sockets(20)
        settle("cold", "Work" if folder != home else "")
        window, = [w for w in ask(session.ctl, {"cmd": "windows"})["windows"] if w["mapped"]]
        ask(session.ctl, {"cmd": "close", "id": window["id"]})
        assert wait_for(lambda: not any(w["mapped"] for w in ask(session.ctl, {"cmd": "windows"})["windows"])
                        and not opened(root), 8, .02), "window stayed open"
        info["retained"] = owner_pid(ID) == app.p.pid
        if folder != home:
            folder.rename(root / "closed")
        for old, new in zip(before, after):
            (home / old).rename(home / new)
        info["activate"] = now()
        if activate(ID) != 0:
            raise RuntimeError("Activate failed")
        settle("again", "")
    finally:
        meta.write_text(json.dumps(info, indent=2) + "\n")
        app.stop()
    print(trace.stem, "captured", len(trace.read_text().splitlines()), "frame records", flush=True)
    return (info["retained"] and all(info[label + "Owner"] and info[label + "Path"]
                                    and info[label + "Rows"] == info[label]
                                    for label in ("cold", "again")))


def main():
    output = Path(os.environ["KIT_JOB_FILES"]) / "rows"
    output.mkdir()
    with tempfile.TemporaryDirectory(prefix="rows-", dir="/tmp") as work:
        session = Session(work, 1)
        try:
            assert session.started(), "headless compositor did not start"
            for painter in ("cpu", "gpu"):
                for number in range(1, 5):
                    with tempfile.TemporaryDirectory(dir=work) as root:
                        if not pair(Path(root), session, painter, number, output):
                            raise RuntimeError("check settled rows, path and bus owner")
        finally:
            session.stop()


if __name__ == "__main__":
    main()
