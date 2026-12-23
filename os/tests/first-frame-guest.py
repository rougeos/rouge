#!/usr/bin/env python3
"""Guest side of G8's comparison (T704): the first frame of several starts of
Files, the image's own beside the one main last published, on one machine.

Runs as root inside the image, with a user's graphical session running and
KIT_TRACE_LAUNCH=1 in the user's manager:

    first-frame-guest.py USER N [MAIN.tar]      prints one line of JSON

MAIN.tar is a file or a disk (os/tests/published_desktop.py makes it). The two
are started from the same kind of place, so that only what they hold differs:
each side's files are in memory (a tmpfs) and mounted over the image's own for
its starts, and each has a data folder of its own. Each side first starts once
uncounted, which makes that folder and reads its files; then the sides take
turns, so that a machine that slows down slows both. Whatever happens, the
image's own files and the user's data folder are back at the end.

The figures are the framework's own (launches.rs): milliseconds from the
launcher's start to the first content applied and to the first frame shown.
"""
import json
import os
import pwd
import re
import shutil
import statistics
import subprocess
import sys
import time

UNIT = "app-com.rougeos.Files.service"
WORK = "/run/first-frame"
PARTS = ("usr/lib/rouge/kit", "usr/lib/rouge/apps/files", "usr/bin/kit-react", f"usr/lib/systemd/user/{UNIT}")
PROCESS = "kit-react[.]mjs start --app /usr/lib/rouge/apps/files( |$)"


def sh(*cmd, check=True, timeout=60):
    p = subprocess.run(cmd, capture_output=True, text=True, timeout=timeout)
    if check and p.returncode:
        raise RuntimeError(f"{' '.join(cmd)[:200]}: rc {p.returncode}: {(p.stdout + p.stderr).strip()[-400:]}")
    return p.stdout


# Two writers of the unit's stderr can cut into each other's lines, as each is
# written in pieces: only a whole line of the two wanted is read, wherever it
# stands, and a cut one is passed over (both are printed more than once).
LINE = re.compile(r'\{"event":"trace-launch","what":"(first-commit|first-frame)","ms":([0-9.]+)[^{}]*\}')


def times(log):
    """The first figure of each of the two moments, from the unit's journal."""
    got = {}
    for m in LINE.finditer(log):
        got.setdefault(m.group(1), float(m.group(2)))
    return got


class Files:
    def __init__(self, user):
        self.p = pwd.getpwnam(user)
        rt = f"/run/user/{self.p.pw_uid}"
        self.mgr = ["setpriv", f"--reuid={self.p.pw_uid}", f"--regid={self.p.pw_gid}", "--init-groups", "--", "env",
                    f"HOME={self.p.pw_dir}", f"XDG_RUNTIME_DIR={rt}", f"DBUS_SESSION_BUS_ADDRESS=unix:path={rt}/bus"]
        self.data = f"{self.p.pw_dir}/apps/com.rougeos.Files/data"
        self.mounted, self.side = [], None

    def ctl(self, *cmd, check=True):
        return sh(*self.mgr, "systemctl", "--user", *cmd, check=check)

    def stop(self):
        self.ctl("stop", UNIT)
        for _ in range(100):
            if not sh("pgrep", "-u", str(self.p.pw_uid), "-f", PROCESS, check=False).strip():
                return
            time.sleep(0.1)
        raise RuntimeError("Files did not end")

    def use(self, side):
        """The files and the data folder of `side`, or the image's own (None)."""
        self.stop()
        if side != self.side:
            while self.mounted:
                sh("umount", self.mounted[-1])
                self.mounted.pop()
            if os.path.exists(self.data):
                os.rename(self.data, f"{self.data}.{self.side or 'own'}")
            self.side = side
            if os.path.exists(f"{self.data}.{side or 'own'}"):
                os.rename(f"{self.data}.{side or 'own'}", self.data)
            for part in PARTS if side else ():
                sh("mount", "--bind", f"{WORK}/{side}/{part}", f"/{part}")
                self.mounted.append(f"/{part}")
            self.ctl("daemon-reload")
        # A unit made before T693 (main's, until this pin is there) allows three
        # starts a minute.
        self.ctl("reset-failed", UNIT, check=False)

    def start(self, side):
        self.use(side)
        since = f"--since=@{time.time():.6f}"
        sh(*self.mgr, "busctl", "--user", "--timeout=30", "call", "com.rougeos.Files", "/com/rougeos/Files",
           "org.freedesktop.Application", "Activate", "a{sv}", "0")
        got, end = {}, time.time() + 20
        while "first-frame" not in got and time.time() < end:
            time.sleep(0.2)
            log = sh("journalctl", "-b", f"_UID={self.p.pw_uid}", f"_SYSTEMD_USER_UNIT={UNIT}", since, "--no-pager", "-o", "cat")
            got = times(log)
        on = re.findall(r"the window is drawn on: (\S+)", log)
        # The rest of its start is not left to the next one.
        time.sleep(0.5)
        return got.get("first-commit"), got.get("first-frame"), on[-1] if on else "cpu, or not said"


def main(user, n, tar=None):
    t0 = time.time()
    f, res = Files(user), {}
    os.makedirs(WORK)
    sh("mount", "-t", "tmpfs", "-o", "mode=755,size=300M", "first-frame", WORK)
    sides = ["image"] + (["main"] if tar else [])
    try:
        for part in PARTS:
            os.makedirs(os.path.dirname(f"{WORK}/image/{part}"), exist_ok=True)
            sh("cp", "-a", f"/{part}", f"{WORK}/image/{part}")
        if tar:
            os.makedirs(f"{WORK}/main")
            sh("tar", "-xf", tar, "-C", f"{WORK}/main")
        for s in sides:
            res[s] = {"commit": open(f"{WORK}/{s}/usr/lib/rouge/kit/source-commit").read().strip()[:12],
                      "uncounted": f.start(s), "first-commit": [], "first-frame": [], "on": []}
        for i in range(n):
            # Each side goes first every other turn.
            for s in sides if i % 2 == 0 else sides[::-1]:
                # A start whose figure could not be read is made again, once.
                r = f.start(s)
                if r[1] is None:
                    res[s]["made again"] = res[s].get("made again", 0) + 1
                    r = f.start(s)
                for k, v in zip(("first-commit", "first-frame", "on"), r):
                    res[s][k].append(v)
        for s in sides:
            ms = [v for v in res[s]["first-frame"] if v is not None]
            res[s]["median"] = statistics.median(ms) if len(ms) == n else None
    except Exception as e:  # noqa: BLE001
        res["failed"] = f"{type(e).__name__}: {e}"
    finally:
        try:
            f.use(None)
            for s in sides:
                shutil.rmtree(f"{f.data}.{s}", ignore_errors=True)
            sh("umount", WORK)
        except Exception as e:  # noqa: BLE001
            res["not put back"] = f"{type(e).__name__}: {e}"
    res["seconds"] = round(time.time() - t0, 1)
    print(json.dumps(res))


if __name__ == "__main__":
    main(sys.argv[1], int(sys.argv[2]), *sys.argv[3:4])
