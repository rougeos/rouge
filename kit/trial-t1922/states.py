"""A trial, never lands (T1922). What /proc says of a process from its end until it is gone, as someone
who only looks at it sees it: how often it is Z first and then X, and what has_ended makes of each."""
import os, sys, time
from collections import Counter
from pathlib import Path
sys.path.insert(0, "desktop/portal/test")
from check import GONE, has_ended
seen, flips, wrong = Counter(), 0, 0
for _ in range(6000):
    r, w = os.pipe()
    middle = os.fork()
    if middle == 0:
        child = os.fork()
        if child == 0:
            time.sleep(0.0005)
            os._exit(0)
        os.write(w, str(child).encode())
        os.waitpid(child, 0)
        os._exit(0)
    pid = int(os.read(r, 20))
    os.close(r), os.close(w)
    ended_before, now_before = False, False
    while True:
        now = has_ended(pid)
        wrong += now_before and not now
        now_before = now
        try:
            state = Path(f"/proc/{pid}/status").read_text().split("State:\t")[1][0]
        except GONE:
            break
        seen[state] += 1
        flips += ended_before and state != "Z"   # as it was asked until now: ended, and then not
        ended_before = ended_before or state == "Z"
    os.waitpid(middle, 0)
print(f"6000 ends; states seen {dict(seen)}; as before, ended and then not: {flips}; with has_ended as it is now: {wrong}")
sys.exit(0 if seen["X"] and not wrong else 1)
