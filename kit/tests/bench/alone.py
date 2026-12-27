#!/usr/bin/env python3
"""What programs of ours hold over minutes while nobody is there (T1086): their own memory read every
second, as they ship, timers and all. V8 collects by itself some time after an app has worked, so one
reading a few seconds after the start (memory.py) says little about an app that stays open.

    python3 tests/bench/alone.py [--apps tasks,files] [--minutes 10] [--arm KEY=VALUE]... [--out FOLDER]

One copy of each app for each --arm, a setting for the program, '' for none (the default); all are open
at once, side by side. Each is used at the start and again at half time, with the pointer: six lists in
Tasks; in Files, whose home (HOME) needs a folder `user` with a folder Documents in it, that folder opened
and left twice. The desktop's program (shell) is only started: read it one arm at a time, each in a run
of its own.

NODE_OPTIONS="--require .../no-timers.cjs" stops the apps' own clocks.

A bench, not a check: it fails only when it cannot measure. One copy says little about a few MB: two starts
of the same program can differ by more. Linux, in tests/lib/session.sh's session at one pixel a point
(SESS_RES=3000x1500 has room for six windows)."""
import argparse, json, os, statistics, subprocess, sys, tempfile, time

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path[:0] = [HERE, os.path.join(HERE, "..", "lib")]
import kitapp  # noqa: E402
from kitapp import RESULTS, centre, pointer, window_rect  # noqa: E402
from memory import APPS, smaps, start  # noqa: E402

# What is pressed to use an app: twice in a row is a double press.
USES = {
    "tasks": [f"tasks-sidebar-{view}" for view in ("area:kit", "all", "area:os", "reports", "area:apps", "all")],
    "files": ["files-table-h-name", "files-table-Documents", "files-table-Documents", "files-toolbar-back"] * 2,
}
BETWEEN_S = 0.4
FELL_MB = 5


class Copy:
    """A program as it ships but for one setting, and what it held at each second."""

    def __init__(self, n, name, arm, work):
        self.name, self.arm, self.own, self.uses = name, arm, [], []
        os.makedirs(work)
        self.app = start(name, "shipped", work, None, dict([arm.split("=", 1)] if arm else []), [], 0, n)
        if APPS[name][3]:
            subprocess.run(["swaymsg", f"[pid={self.app.p.pid}]", "move", "absolute", "position", str(n % 3 * 1000), str(n // 3 * 710)], check=True, capture_output=True, timeout=10)
        time.sleep(1)

    def use(self):
        ids = USES.get(self.name, [])
        for id, before in zip(ids, [None, *ids]):
            if id != before:
                time.sleep(BETWEEN_S)
                pointer("move", *map(round, centre(self.app, id)))
            pointer("click")
        time.sleep(BETWEEN_S)
        if at := window_rect(self.app.p.pid):
            pointer("move", at["x"] + at["width"] // 2, at["y"] + at["height"] // 2)
        self.uses.append(time.time())

    def read(self):
        self.own.append((time.time(), sum(m["Private_Dirty"] for m in smaps(self.app.p.pid)) / 1024))

    def tell(self):
        print(f"  {self.name}, {self.arm or 'as it ships'}")
        for used, until in zip(self.uses, [*self.uses[1:], time.time()]):
            own = [(at - used, mb) for at, mb in self.own if used <= at < until]
            marks = [0, 15, 30, 60, *range(120, int(until - used) + 1, 60)]
            medians = [(a, b, [mb for at, mb in own if a <= at < b]) for a, b in zip(marks, marks[1:])]
            fell = [f"{b[0]:.0f} s: {b[1] - a[1]:.1f}" for a, b in zip(own, own[1:]) if b[1] - a[1] <= -FELL_MB]
            print("    own MB at the median: " + ", ".join(f"{a} to {b} s {statistics.median(mbs):.1f}" for a, b, mbs in medians if mbs)
                  + f" | fell by {FELL_MB} MB and more at: {', '.join(fell) or 'never'}")


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--apps", default="tasks,files")
    ap.add_argument("--minutes", type=float, default=10, help="in all, half of it after each use")
    ap.add_argument("--arm", action="append", help="a copy with this setting, KEY=VALUE, or '' for none")
    ap.add_argument("--out", default=os.environ.get("KIT_JOB_FILES") or RESULTS)
    args = ap.parse_args()
    names, arms = args.apps.split(","), args.arm or [""]
    for name in names:
        folder, entry, css, _ = APPS[name]
        subprocess.run([kitapp.NODE, kitapp.CLI, "build", "--entry", entry, "--css", css, "--out", "dist/app.mjs"], cwd=folder, check=True, stdout=subprocess.DEVNULL, timeout=120)
    # The kernel counts a mapped file as the process's own until it is on the disk (T1011).
    os.sync()
    work = tempfile.mkdtemp(prefix="kit-alone-", dir="/tmp")
    copies = []
    try:
        for n, (name, arm) in enumerate((name, arm) for name in names for arm in arms):
            copies.append(Copy(n, name, arm, os.path.join(work, str(n))))
        for _ in range(2):
            for c in copies:
                c.use()
            end = time.time() + args.minutes * 30
            while (at := time.time()) < end:
                for c in copies:
                    c.read()
                time.sleep(max(0, at + 1 - time.time()))
        print(f"{os.uname().machine}, {os.cpu_count()} processors; left alone for {args.minutes / 2:g} minutes, twice")
        for c in copies:
            c.tell()
        with open(os.path.join(args.out, f"alone-{'-'.join(names)}-{os.getpid()}.json"), "w") as f:
            json.dump([{"app": c.name, "arm": c.arm, "uses": c.uses, "own_mb": c.own} for c in copies], f)
    finally:
        for c in copies:
            c.app.stop()


if __name__ == "__main__":
    main()
