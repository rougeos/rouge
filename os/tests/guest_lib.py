"""What the scripts that run inside a test's machine share. Standard library
only. A script that imports it is pushed with this file in its own folder
(accounts.py's Box.push and integrity.py's push_file do that), and finds it
there, also under `python3 -I`:

    sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
    import guest_lib  # noqa: E402

A new guest script uses it. One that powers off, restarts, partitions or
formats begins with test_machine_only(). One that waits, waits with wait_for().
"""
import collections
import os
import subprocess
import sys
import time

# Only the TEST image carries this folder (os/elements/test).
TEST_IMAGE = "/usr/libexec/rouge-test"


def test_machine_only():
    """End the script at once unless this is a test's own virtual machine: a
    virtual machine that runs the TEST image. No build machine has the image's
    folder, and no real computer is a virtual machine. Both are needed: build
    machines are virtual too, and the TEST image may be put on a computer. The
    maker's name in the firmware is no sign: one test sets another (SR1)."""
    try:
        virtual = os.path.isdir(TEST_IMAGE) and subprocess.run(["systemd-detect-virt", "--vm", "--quiet"]).returncode == 0
    except OSError:
        virtual = False
    if not virtual:
        sys.exit(f"{os.path.basename(sys.argv[0])}: refused: not a test's virtual machine (os/tests/guest_lib.py)")


class Waited(collections.namedtuple("Waited", "held state seconds")):
    """What wait_for() saw last. True if it was right; str() says what it was."""

    def __bool__(self):
        return self.held

    def __str__(self):
        said = repr(self.state)
        said = said if len(said) <= 600 else "..." + said[-600:]
        return f"{'seen' if self.held else 'NOT seen'} after {self.seconds:.1f} s: {said}"


def wait_for(read, right=bool, seconds=30, every=0.2):
    """Calls `read` until `right` holds for what it gave, or `seconds` have
    passed. The result's `state` is the very reading that was judged: judge
    that, and do not read it again. `read` gives everything that is judged, in
    one value. A wait that fails is also said on standard error. The end is
    looked at between readings, so `read` needs a time limit of its own."""
    began = time.monotonic()
    while True:
        state = read()
        held = bool(right(state))
        waited = Waited(held, state, time.monotonic() - began)
        if held or waited.seconds >= seconds:
            if not held:
                print(f"guest_lib.wait_for: {waited}", file=sys.stderr, flush=True)
            return waited
        time.sleep(every)


def _owner(pid):
    try:
        return os.stat(f"/proc/{pid}").st_uid
    except OSError:
        return None


class Verdicts:
    """Mandatory checks per result: a result passes only if each was noted
    and held."""

    def __init__(self, required):
        self.required = required
        self.done = {tid: {} for tid in required}
        self.ev = {tid: [] for tid in required}

    def note(self, tid, key, good, line):
        good = bool(good)
        self.done[tid][key] = self.done[tid].get(key, True) and good
        self.ev[tid].append(("" if good else "FAIL: ") + f"[{key}] " + str(line))
        return good

    def passed(self, tid):
        missing = [k for k in self.required[tid] if k not in self.done[tid]]
        if missing:
            self.ev[tid].append(f"FAIL: checks not reached: {missing}")
        return not missing and all(self.done[tid].values())

    def results(self, order, needs=None):
        out, ok = [], {}
        for tid in order:
            ok[tid] = self.passed(tid)
            for dep in (needs or {}).get(tid, []):
                if not ok.get(dep, False):
                    ok[tid] = False
                    self.ev[tid].append(f"FAIL: its control {dep} failed")
            out.append([tid, ok[tid], "\n".join(self.ev[tid])])
        return out
