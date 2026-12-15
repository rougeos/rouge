#!/usr/bin/env python3
"""Step 11, library-crate edits: time from editing livedb (outside the --patch globs) until the
restarted app answers on a new inspect socket. hot_lib.py SOCKET RUNS"""
import json, os, sys, time

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from rune_inspect import call  # noqa: E402

sock, runs = sys.argv[1], int(sys.argv[2])
lib = os.path.expanduser("~/rune-spike/app/livedb/src/lib.rs")
orig = open(lib).read()
for run in range(runs):
    time.sleep(15)
    ino = os.stat(sock).st_ino
    t0 = time.monotonic()
    open(lib, "w").write(orig.replace("pub fn path(&self) -> &Path { &self.path }",
                                      f"pub fn path(&self) -> &Path {{ let _v = {run + 10}; &self.path }}", 1))
    while time.monotonic() - t0 < 600:
        try:
            if os.stat(sock).st_ino != ino and call(sock, "hello", timeout=2)[0]["result"]["frame"] >= 1:
                break
        except Exception:
            pass
        time.sleep(0.05)
    print(json.dumps({"edit": "library", "run": run + 1, "seconds": round(time.monotonic() - t0, 2),
                      "load": open("/proc/loadavg").read().split()[:3]}), flush=True)
open(lib, "w").write(orig)
