#!/usr/bin/env python3
"""What the image's Files and Files under a trial's id each keep in a test
account (DL5; written from the apps side's reader, T1238).

    app-data-apart.py STEP REPORT      as the signed-in user

STEP is one of STEPS, each run once and in that order, after the window it
names was opened or closed. REPORT is a new file, kept from step to step: for
each app the saved windows, as fingerprints. The step holds if only the app it
names has changed, by the one window. Nothing of an account is printed but how
many windows are saved, and nothing is written but REPORT. It starts no app.
"""
import hashlib
import json
import os
import shutil
import sqlite3
import sys
import tempfile
import time

HOME = os.path.expanduser("~")
MARKER = f"{HOME}/files/SharedHomeMarker.txt"
IDS = ("com.rougeos.Files", "org.example.FilesTrial")
# The app that each step opens (+1) or closes (-1) a window of.
STEPS = {"baseline": None, "image": (0, 1), "trial": (1, 1), "close-image": (0, -1), "close-trial": (1, -1),
         "reopen-trial": (1, 1), "reopen-image": (0, 1)}


def database(app):
    return f"{HOME}/apps/{app}/data/windows.sqlite"


def need(holds, why):
    if not holds:
        sys.exit(f"does not hold: {why}")


def windows(app):
    """Its saved windows: [fingerprint of the key, fingerprint of the row].

    Read from a copy: a running app keeps its database for itself (T1694).
    The log is copied first, so that what goes from it into the database
    meanwhile is in one of the two; a copy that caught the app in the middle
    of a write is made again."""
    path = database(app)
    if not os.path.exists(path):
        return []
    need(os.path.realpath(path) == os.path.realpath(HOME) + path[len(HOME):], "a link leads to an app's data")
    for left in reversed(range(5)):
        with tempfile.TemporaryDirectory() as into:
            if os.path.exists(f"{path}-wal"):
                shutil.copy(f"{path}-wal", into)
            db = sqlite3.connect(shutil.copy(path, into))
            try:
                if db.execute("PRAGMA integrity_check").fetchone()[0] == "ok":
                    return sorted([hashlib.sha256(str(key).encode()).hexdigest(), hashlib.sha256(repr(row).encode()).hexdigest()]
                                  for key, *row in db.execute("SELECT window_key, * FROM open_windows"))
            except sqlite3.Error:
                if not left:
                    raise
            finally:
                db.close()
        time.sleep(1)
    need(False, "a database is damaged")


def main(step, report):
    try:
        with open(MARKER) as f:
            marked = f.read() == "generated"
    except OSError:
        marked = False
    need(marked, "this is no account made for the test")
    n = list(STEPS).index(step)
    now = [windows(app) for app in IDS]
    before = []
    if n == 0:
        need(now == [[], []], "no window is saved yet")
    else:
        with open(report) as f:
            before = json.load(f)
        need(len(before) == n, "the steps are run in order")
        which, change = STEPS[step]
        last = before[-1]
        need(now[1 - which] == last[1 - which], "the other app's data is as it was")
        need(len(last[which]) == (change < 0) and len(now[which]) == (change > 0), "one window more, or one less")
        if step.startswith("reopen"):
            first = before[2][which][0]
            need(now[which][0][0] != first[0], "a window opened again is a new one")
        if now[0] and now[1]:
            need(now[0][0][0] != now[1][0][0], "each app has a key of its own")
            need(not os.path.samefile(*map(database, IDS)), "each app has a file of its own")
    with open(report, "x" if n == 0 else "w") as f:
        json.dump([*before, now], f)
    print(f"{step} holds; windows saved: {len(now[0])} by the image's, {len(now[1])} by the trial")


if __name__ == "__main__":
    try:
        main(*sys.argv[1:])
    except (OSError, sqlite3.Error) as e:
        sys.exit(f"not read: {type(e).__name__}: {e}")
