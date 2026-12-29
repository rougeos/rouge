#!/usr/bin/env python3
"""What the typing method's program may do (T1922, piece 2; src/engine_limits.rs), tried from inside, and
fcitx5 itself in the same limits. The headless check cannot do this: its container lets no program make a
user namespace, which bubblewrap needs. The workflow `desktop` runs it on the bare machine of its job with the
virtual card, where one setting is made for it (Ubuntu keeps such namespaces from most programs).

    engine-limits-check.py --target DIR             each thing tried once by test/engine-probe.py in fcitx5's
                                                    place, then Korean and pinyin typed with fcitx5
    engine-limits-check.py --target DIR --refused   on a machine that does not let the limits be made: nothing
                                                    is started without them

Ends 0 with PASS lines and 1 with a FAIL line. Where the limits can't be made it says NOT RUN and ends 3: that
is no pass. It takes SECONDS, and its packages ten more."""
import argparse
import importlib.util
import json
import os
import shutil
import signal
import socket
import subprocess
import sys
import tempfile
import time

SECONDS = 3

HERE = os.path.dirname(os.path.abspath(__file__))
spec = importlib.util.spec_from_file_location("hc", os.path.join(HERE, "headless-check.py"))
hc = importlib.util.module_from_spec(spec)
spec.loader.exec_module(hc)

G, K, S, SPACE, CTRL, ONE = 34, 37, 31, 57, 29, 2
LETTERS = dict(zip("qwertyuiopasdfghjklzxcvbnm", [*range(16, 26), *range(30, 39), *range(44, 51)]))
failed = 0


def check(ok, what):
    global failed
    failed += not ok
    print(f"{'PASS' if ok else 'FAIL'} engine limits: {what}", flush=True)


def walls():
    """Whether this machine lets a program put up the walls; why not."""
    made = subprocess.run(["/usr/bin/bwrap", "--unshare-all", "--unshare-user", "--disable-userns", "--ro-bind", "/", "/", "/usr/bin/true"], capture_output=True, text=True)
    return None if made.returncode == 0 else made.stderr.strip()


class Desktop:
    def __init__(self, target, name, **env):
        self.rt = os.path.join(work, name)
        os.mkdir(self.rt, 0o700)
        self.data = os.path.join(self.rt, "data")
        self.comp, self.ctl, self.cenv, self.log = hc.start("pixman", target, self.rt, "wayland-limits", {"ROUGE_COMPOSITOR_TEST_INPUT": "1", "XDG_DATA_HOME": self.data, **env})
        self.ask(cmd="test_typing", added=True)

    def ask(self, **q):
        return hc.told_to(self.ctl, q)

    def method(self, **q):
        return self.ask(cmd="test_typing", **q)

    def text(self):
        self.log.flush()
        with open(self.log.name) as f:
            return f.read()


def fcitx5s():
    """Every fcitx5 of this user's that runs."""
    found = subprocess.run(["pgrep", "-u", str(os.getuid()), "-x", "fcitx5"], capture_output=True, text=True).stdout
    return [int(pid) for pid in found.split()]


def tried(target, name, without=(), without_pairs=()):
    """What the probe says that it could do, with these of bubblewrap's arguments left out."""
    beside = os.path.join(work, name + "-probe")
    os.mkdir(beside)
    shutil.copy(os.path.join(HERE, "engine-probe.py"), os.path.join(beside, "bwrap"))
    os.chmod(os.path.join(beside, "bwrap"), 0o755)
    with open(os.path.join(beside, "plan"), "w") as f:
        json.dump({"outer": os.getpid(), "secret": secret, "without": list(without), "without_pairs": list(without_pairs)}, f)
    d = Desktop(target, name, ROUGE_COMPOSITOR_TEST_ENGINE=os.path.join(beside, "bwrap"))
    rows = os.path.join(beside, "tried")

    def all_of_it():
        if not os.path.exists(rows):
            return None
        with open(rows) as f:
            lines = f.read().splitlines()
        return lines[:lines.index('["end", true]')] if '["end", true]' in lines else None
    try:
        d.method(on=True, method="korean")
        lines = hc.wait_for(all_of_it, 10, 0.02)
        if lines is None:
            with open(rows) as f:
                sys.exit(f"BROKEN: the probe did not end: {f.read()[-600:]}")
        return dict(json.loads(line) for line in lines)
    finally:
        hc.stop(d.comp, d.log)


def limits(target):
    seen = tried(target, "tried")
    is_all = lambda prefix, wanted: all(v == wanted for k, v in seen.items() if k.startswith(prefix))
    of = lambda prefix: {k[len(prefix):]: v for k, v in seen.items() if k.startswith(prefix)}
    links = {link for link in ("bin", "sbin", "lib", "lib64") if os.path.islink("/" + link)}
    check(set(seen["the root"]) == links | {"etc", "line", "probe", "room", "settings", "usr", "words"}, f"there is nothing of the system but its files, and no /proc and /dev: {seen['the root']}")
    written = {k for k, v in of("write ").items() if v == "done"}
    check(written == {"/words/fcitx5/new", "/room/new"}, f"it can write to the learned words' folder and its room, and nowhere else: {of('write ')}")
    why, size = seen["fill /room"]
    check(why == "ENOSPC" and 3 << 20 < size <= 4 << 20, f"its room has an end: {why} after {size} bytes")
    check(seen["a long file"] == "EFBIG", f"so has a file: {seen['a long file']}")
    check(seen["much memory"] == "ENOMEM", f"and its memory: {seen['much memory']}")
    of_the_person = seen["the person's file"]
    check(of_the_person == "ENOENT", f"a file of the person's is not there: {of_the_person}")
    check(seen["its number"] == 1 and seen["another process"] == "ESRCH", f"nor is another process: {seen['its number']}, {seen['another process']}")
    check(seen["a socket by a name with no file"] == "ECONNREFUSED", f"nor a socket that has no file: {seen['a socket by a name with no file']}")
    sockets = of("socket ")
    check(sockets.pop("AF_UNIX") == "done" and set(sockets.values()) == {"EAFNOSUPPORT"}, f"it gets no socket to a network: {sockets}")
    check(len(of("call ")) == 16 and is_all("call ", "ENOSYS"), f"nor the calls that no method needs: {of('call ')}")
    check((seen["a process of its own"], seen["a thread"]) == ("EPERM", 1), f"it can start a thread and no process: {seen['a process of its own']}, {seen['a thread']}")
    check(seen["a user namespace"] in ("ENOSPC", "EPERM") and seen["capabilities"] == 0 and seen["new privileges"] == 1,
          f"nor more rights: {seen['a user namespace']}, {seen['capabilities']}, {seen['new privileges']}")
    check(seen["core"] == 1, f"it leaves no core: {seen['core']}")
    ours = {"LANG", "PATH", "HOME", "XDG_RUNTIME_DIR", "XDG_CACHE_HOME", "XDG_CONFIG_HOME", "XDG_DATA_HOME", "XDG_DATA_DIRS", "DBUS_SESSION_BUS_ADDRESS", "MALLOC_ARENA_MAX"}
    check(set(seen["environment"]) - {"PWD"} == ours, f"and its environment is ours, with nothing of the session's: {seen['environment']}")

    # The same look with a wall taken out, or it would say the same with none there.
    seen = tried(target, "open", without=["--unshare-all", "--as-pid-1", "--disable-userns"], without_pairs=["--seccomp", "--remount-ro"])
    now = {what: seen[what] for what in ("another process", "a socket by a name with no file", "a user namespace", "socket AF_INET", "write /words/new", "call keyctl", "call ptrace", "a process of its own")}
    check(now["another process"] == now["a socket by a name with no file"] == now["socket AF_INET"] == now["write /words/new"] == now["a user namespace"] == now["a process of its own"] == "done" and "ENOSYS" not in now.values(),
          f"with those walls taken out it sees that: {now}")


def typed(target):
    d = Desktop(target, "typed", HOME=os.path.join(work, "home"))
    a = None
    try:
        toolkit = os.path.join(d.rt, "libgdk-3.so.0")
        with open(toolkit, "wb") as f:
            f.write(b"x" * 4096)
        a = hc.Probe(target, dict(d.cenv, PROBE_MAPS=toolkit))
        a("toplevel 300 200 3355aa")
        a("t new 1")
        d.method(on=True, method="korean")
        is_ready = hc.wait_for(lambda: d.method()["is_ready"], 6, 0.005)
        check(is_ready and d.method()["starts"] == 1, f"fcitx5 starts in them and is ready: {d.method()}, {[l for l in d.text().splitlines() if 'typing method' in l]}")
        if not is_ready:
            return
        [pid] = fcitx5s()
        with open(f"/proc/{pid}/status") as f:
            status = dict(row.split(":", 1) for row in f.read().splitlines() if ":" in row)
        it = {what: status[what].split()[0] for what in ("Seccomp", "NoNewPrivs", "CapEff", "VmPeak", "VmRSS", "Threads")}
        check((it["Seccomp"], it["NoNewPrivs"], int(it["CapEff"], 16)) == ("2", "1", 0), f"it is in them itself: {it}")

        def types(*codes):
            """What is finished, and the last that was not."""
            for code in codes:
                d.ask(cmd="test_key", code=code)
            hc.wait_for(lambda: not d.method()["is_busy"], 5, 0.001)
            parts = [what.split(":") for what in json.loads(a("t heard")) if ":finished:" in what or ":unfinished:" in what]
            return "".join(part[2] for part in parts if part[1] == "finished"), next((part[2] for part in reversed(parts) if part[1] == "unfinished"), "")
        ends = lambda: [line for line in d.text().splitlines() if "typing method" in line]
        a("t 0 enable commit")
        a("t heard")
        r = types(G, K, S, SPACE)
        check(r[0] == "\ud55c ", f"Korean is typed with it: {r}, {ends()}")

        # Pinyin, from the same start: with Control held, on through the list.
        d.method(list=["korean", "pinyin"])
        d.ask(cmd="test_key", code=CTRL, state="press")
        types(SPACE, SPACE, SPACE)
        d.ask(cmd="test_key", code=CTRL, state="release")
        a("t 0 enable commit")
        a("t heard")
        now = d.method()
        shown = types(*[LETTERS[c] for c in "nihao"])[1]
        words = d.method()["words"]
        r = types(ONE)[0]
        check((now["method"], now["starts"], shown, r) == ("pinyin", 1, "ni hao", "\u4f60\u597d") and words["rows"][:1] == [r] and (len(words["rows"]), words["marked"], words["before"], words["after"]) == (9, 0, False, True),
              f"so is pinyin, with the same start and its words: {shown}, {words}, {r}, {ends()}")
        slowest = 0
        for c in ("zhonghuarenmingongheguo" * 3)[:52]:
            at = time.monotonic()
            shown = types(LETTERS[c])[1] or shown
            slowest = max(slowest, time.monotonic() - at)
        with open(f"/proc/{pid}/status") as f:
            peak = next(int(row.split()[1]) >> 10 for row in f if row.startswith("VmPeak"))
        letters = sum(c.isascii() and c.isalpha() for c in shown)
        check(letters == 50 and slowest < 0.25 and d.method()["starts"] == 1, f"a word as long as it may be: {letters} letters, {slowest * 1000:.0f} ms for the slowest, {peak} MB of its 256")
        types(SPACE)
        d.method(list=[])
        gone = hc.wait_for(lambda: fcitx5s() == [], 3, 0.005)
        kept = [f for f in ("user.dict", "user.history") if os.path.exists(os.path.join(d.data, "fcitx5", "pinyin", f))]
        check(gone and kept == ["user.dict", "user.history"], f"and as it ends it has written down what it learned: {kept}")
        d.method(on=True, method="korean")
        hc.wait_for(lambda: d.method()["is_ready"], 6, 0.005)

        # Whatever way we end, it does. (Stopped, it can't end by itself for want of its line.)
        pid = fcitx5s()
        for one in pid:
            os.kill(one, signal.SIGSTOP)
        d.comp.kill()
        d.comp.wait()
        gone = hc.wait_for(lambda: fcitx5s() == [], 3, 0.01)
        check(len(pid) == 1 and gone, f"with the compositor killed it is gone too: {len(pid)} before, {len(fcitx5s())} after")
    finally:
        if a is not None:
            a.close()
        hc.stop(d.comp, d.log)


def refused(target):
    d = Desktop(target, "refused")
    try:
        d.method(on=True, method="korean")
        off = hc.wait_for(lambda: not d.method()["on"], 10, 0.02)
        ends = [line.split("rouge_compositor::", 1)[-1] for line in d.text().splitlines() if "typing method" in line]
        check(off and fcitx5s() == [] and len(ends) == 3, f"where they can't be made nothing is started, and the method stays off: {ends}")
    finally:
        hc.stop(d.comp, d.log)


parser = argparse.ArgumentParser()
parser.add_argument("--target", required=True)
parser.add_argument("--refused", action="store_true")
args = parser.parse_args()
why = walls()
if args.refused == (why is None):
    print(f"NOT RUN: {'this machine lets them be made' if args.refused else 'the limits cannot be made here: ' + why}")
    sys.exit(3)
with tempfile.TemporaryDirectory(prefix="rouge-engine-limits-") as work:
    secret = os.path.join(work, "secret")
    with open(secret, "w") as f:
        f.write("of the person")
    outer = socket.socket(socket.AF_UNIX)
    outer.bind("\0rouge-engine-limits")
    outer.listen(5)
    target = os.path.abspath(args.target)
    if args.refused:
        refused(target)
    else:
        limits(target)
        typed(target)
print(f"engine limits: {'FAILED' if failed else 'all passed'}")
sys.exit(1 if failed else 0)
