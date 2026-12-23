#!/usr/bin/env python3
"""key_delay.py on macOS (T293): the Tasks app in a real window over a copy of the real tasks/
folder, keys posted through the system (CGEvent, macpointer.swift), each drawn frame recorded by
the inspect interface and each key's frame phases sent by the renderer's interaction timing.
macOS only, with a display (the macOS test VM); the native module built (crates/node-host/
build-addon.sh) and `npm ci` run in kit/.

    [KEY_DELAY_WORK=DIR] python3 apps/tasks/test/key_delay_mac.py [--cases quiet,long,busy,busy-long,fast] [--keys N]

The window must be the frontmost and its field under the pointer: before each click and each run
of keys the script checks that the window at that point is its own and that the app is the
frontmost one, and stops otherwise (other sessions share the machine's screen). A held key's
repeat is not measured here: posted keys do not repeat.
"""
import argparse, json, os, subprocess, sys, tempfile, time

HERE = os.path.dirname(os.path.abspath(__file__))
KIT = os.path.abspath(os.path.join(HERE, "..", "..", ".."))
sys.path.insert(0, HERE)
sys.path.insert(0, os.path.join(KIT, "tests", "lib"))
import key_delay as kd  # noqa: E402
from kitapp import inspect_path, line_call  # noqa: E402

CLI = os.path.join(KIT, "packages", "cli", "node", "cli.mjs")


class Guarded(RuntimeError):
    pass


class MacApp:
    """The Tasks app without its title bar, as the owner opens it (dev/open-mac)."""

    def __init__(self, work, folder, bundle, pointer, size="1100x760"):
        self.pointer = pointer
        # Relative: a socket's path is limited to 104 bytes on macOS.
        self.sock = inspect_path(os.path.relpath(os.path.join(work, "i.sock"), KIT))
        self.err_path = os.path.join(work, "app.err")
        env = dict(os.environ, KIT_INSPECT=self.sock, RUNE_CPU_FIRST="off", TASKS_DIR=folder, TZ="UTC",
                   TASK_TOOL=os.path.abspath(kd.TOOL), KIT_WATCH_NODES=kd.FIELD, KIT_TRACE="1", RUNE_PERF="1",
                   RUNE_PERF_SLOW_MS="0")
        self.p = subprocess.Popen(["node", CLI, "start", "--bundle", bundle, "--size", size, "--title-bar", "hidden"],
                                  cwd=KIT, env=env, stdout=subprocess.DEVNULL, stderr=open(self.err_path, "w"))
        end = time.time() + 30
        while time.time() < end and not ('"first-frame"' in open(self.err_path).read() and os.path.exists(os.path.join(KIT, self.sock))):
            if self.p.poll() is not None:
                raise RuntimeError(open(self.err_path).read()[-2000:])
            time.sleep(0.05)
        self.inspect = self
        self.call("idle", timeout=5)
        time.sleep(0.5)

    def call(self, op, wait=30, **kw):
        cwd = os.getcwd()
        os.chdir(KIT)
        try:
            r = line_call(self.sock, dict(op=op, **kw), wait)
        finally:
            os.chdir(cwd)
        if "error" in r:
            raise RuntimeError(f"{op}: {r['error']}")
        return r["ok"]

    def tree(self):
        return self.call("tree")

    def run(self, *args):
        return subprocess.run([self.pointer, *map(str, args)], capture_output=True, text=True, timeout=60).stdout

    def screen(self, id):
        f = [float(v) for v in self.run("win", self.p.pid).split()]
        b = kd.find(self.tree(), id)["bounds"]
        return f[0] + b[0] + b[2] / 2, f[1] + b[1] + b[3] / 2

    def guard(self, x, y):
        top = self.run("top", x, y).strip()
        if top != str(self.p.pid):
            raise Guarded(f"the window at {x:.0f},{y:.0f} is not ours (pid {top or 'none'})")

    def click(self, id):
        x, y = self.screen(id)
        self.guard(x, y)
        self.run("click", x, y)
        time.sleep(0.3)

    def type(self, text, gap_ms):
        x, y = self.screen(kd.FIELD)
        self.guard(x, y)
        front = self.run("front").strip()
        if front != str(self.p.pid):
            raise Guarded(f"the frontmost application is not ours (pid {front})")
        out = self.run("typeat", gap_ms, text)
        return [float(v) for v in out.split()]

    def stop(self):
        self.p.terminate()
        try:
            self.p.wait(5)
        except subprocess.TimeoutExpired:
            self.p.kill()


def value(a):
    n = kd.find(a.tree(), kd.FIELD) or {}
    return n.get("value") or ""


def select(a, file):
    a.click(f"tasks-list-{file}")
    for _ in range(100):
        if kd.find(a.tree(), kd.FIELD):
            break
        time.sleep(0.05)
    time.sleep(0.4)
    fb = kd.find(a.tree(), kd.FIELD)["bounds"]
    sb = kd.find(a.tree(), "tasks-details-scroll")["bounds"]
    if fb[1] + fb[3] > sb[1] + sb[3]:
        a.call("scroll", id="tasks-details-scroll", y=fb[1] - sb[1] - 120)
        time.sleep(0.5)
    a.click(kd.FIELD)
    time.sleep(0.3)


def type_case(a, keys, gap_ms, coll):
    base = value(a)
    a.call("lists", record=True)
    since = kd.now()
    text = "".join(kd.TEXT[i % len(kd.TEXT)] for i in range(keys))
    times = a.type(text, gap_ms)
    time.sleep(1.5)
    rec = a.call("lists", record=False)
    sent = [((t, t), ch) for t, ch in zip(times, text)]
    r = kd.analyse(rec, sent, base, kd.app_inputs(a, since))
    r["renderer"] = kd.phases(coll.take(since))
    return r


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--cases", default="quiet,long,busy,busy-long,fast")
    ap.add_argument("--keys", type=int, default=40)
    args = ap.parse_args()
    work = os.environ.get("KEY_DELAY_WORK") or tempfile.mkdtemp(prefix="kd-")
    os.makedirs(work, exist_ok=True)
    pointer = os.path.join(work, "macpointer")
    subprocess.run(["swiftc", "-O", os.path.join(HERE, "macpointer.swift"), "-o", pointer], check=True)
    bundle = os.path.join(work, "app.mjs")
    subprocess.run(["node", CLI, "build", "--entry", "src/main.tsx", "--css", "src/app.css", "--out", bundle],
                   cwd=os.path.join(HERE, ".."), check=True, stdout=subprocess.DEVNULL)
    folder = os.path.join(work, "tasks")
    short, long_ = kd.prepare(folder)
    coll = kd.Collector()
    a = MacApp(work, folder, bundle, pointer)
    out = {"board_files": len(os.listdir(folder))}
    try:
        # A first press on the list makes the window the active one.
        a.click("tasks-sidebar-inbox")
        a.click("tasks-sidebar-inbox")
        time.sleep(0.5)
        for case in args.cases.split(","):
            select(a, long_ if "long" in case else short)
            before = kd.log_counts(a)
            t0 = time.time()
            if case.startswith("busy"):
                with kd.Churn(folder, avoid=(short, long_)) as c:
                    time.sleep(1.5)
                    r = type_case(a, args.keys, 80, coll)
                    r["files_rewritten"] = c.written
            else:
                r = type_case(a, args.keys, 40 if case == "fast" else 80, coll)
            after = kd.log_counts(a)
            r["app_read"] = {k: after[k] - before[k] for k in after}
            r["seconds"] = round(time.time() - t0, 1)
            r["shown"] = (kd.find(a.tree(), "tasks-details-title") or {}).get("label")
            out[case] = r
            print(json.dumps({case: r}), flush=True)
            time.sleep(1.0)
    except Guarded as e:
        print(json.dumps({"stopped": str(e)}), flush=True)
    finally:
        a.stop()
        coll.close()
    print(json.dumps(out))


if __name__ == "__main__":
    main()
