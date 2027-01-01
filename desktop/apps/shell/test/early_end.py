#!/usr/bin/env python3
"""A program told to end while it is still starting (T3004): the desktop's program and a window app
end at once and quietly at any moment of their start.

Each try starts one afresh under our compositor with a session bus of its own, tells it to end a
set time after its start, from 0 to past the first frame in steps of 50 ms, and looks how it ended:

- `signal`: SIGTERM to the program;
- `leave`: SIGTERM to the compositor, which sends it on to the program and waits, answering
  nothing meanwhile (the desktop's program only);
- `signout`: SIGTERM to the program, the processes it started, the compositor and the bus at once,
  as when somebody signs out;
- `gone`: the compositor killed (the desktop's program only).

A try is red when the program ends by a signal other than the SIGTERM sent to it (an abort, a
fault), or more than 1 s after it was told to end (with the compositor gone: 2 s; told before its first frame:
4 s, as its closing waits for that frame). A red one's
native stack is printed where the machine has a C compiler.

    python3 ../desktop/apps/shell/test/early_end.py [--rounds N] [--only signal,leave,signout,gone]
        [--what shell,app] [--to MS] [--step MS] [--side N]

Each check prints PASS or FAIL with what it saw; the exit status is the number of failures. Without
our compositor's binary it prints UNJUDGED, except on arm64 in the workflow (program.py's rule)."""
import argparse, collections, concurrent.futures, json, os, shutil, signal, subprocess, sys, tempfile, time

HERE = os.path.dirname(os.path.abspath(__file__))
KIT = os.path.abspath(os.path.join(HERE, "..", "..", "..", "..", "kit"))
sys.path.insert(0, HERE)
from program import BUNDLE, CLI, COMPOSITOR, NODE, SHELL, check, failures, wait_for  # noqa: E402
from shell import APP_ID, BUNDLE as WINDOW  # noqa: E402

LATE_S = {"signal": 1.0, "leave": 1.0, "signout": 1.0, "gone": 2.0}
# Told before its first frame, a program runs its closing only once that frame is drawn: on a
# loaded machine with software drawing, up to some seconds. Still under the 5 s at which the
# service manager kills.
LATE_BEFORE_FRAME_S = 4.0
# Past this a program has not ended: the try is red and it is killed.
STUCK_S = 12

# Runs the program as its child and records how it ended. The compositor starts a piece again when
# it ends: only the first start is a try.
WRAPPER = r"""
import json, os, signal, subprocess, sys, time
out, trace, cmd = sys.argv[1], sys.argv[2], sys.argv[3:]
signal.signal(signal.SIGTERM, lambda *a: None)
# The compositor ends what it started as it leaves, and kills it if that takes long: what records
# the program's end is one process further, which it does not know. What it does know, this one,
# passes its SIGTERM on to the program (a leaving compositor's, or the one of its death) and stays
# until the program has ended, as the program itself would.
recorder = os.fork()
if recorder:
    def pass_on(*a):
        try:
            os.kill(int(open(out + ".pid").read().split()[0]), signal.SIGTERM)
        except (OSError, ValueError, IndexError):
            pass
    signal.signal(signal.SIGTERM, pass_on)
    os.waitpid(recorder, 0)
    sys.exit(0)
if os.path.exists(out + ".pid"):
    while True:
        signal.pause()
env = dict(os.environ)
if trace:
    env.update(LD_PRELOAD=trace, EARLY_END_STACK=out + ".stack")
with open(out + ".err", "wb") as err:
    child = subprocess.Popen(cmd, close_fds=False, env=env, stderr=err)
with open(out + ".new", "w") as f:
    f.write(f"{child.pid} {time.monotonic()}")
os.rename(out + ".new", out + ".pid")
code = child.wait()
with open(out + ".new", "w") as f:
    json.dump({"code": code, "at": time.monotonic()}, f)
os.rename(out + ".new", out + ".end")
"""

# Preloaded into the program: on a fault or an abort it writes the thread's stack and the mappings,
# then lets the signal do what it would have.
TRACE = r"""
#define _GNU_SOURCE
#include <execinfo.h>
#include <fcntl.h>
#include <signal.h>
#include <stdlib.h>
#include <string.h>
#include <unistd.h>
static char path[512];
static void on(int sig) {
    int f = open(path, O_WRONLY | O_CREAT | O_APPEND, 0600);
    if (f >= 0) {
        void *at[96];
        char c = '0' + sig / 10, d = '0' + sig % 10;
        write(f, "signal ", 7); write(f, &c, 1); write(f, &d, 1); write(f, "\n", 1);
        backtrace_symbols_fd(at, backtrace(at, 96), f);
        int m = open("/proc/self/maps", O_RDONLY);
        char b[4096]; ssize_t n;
        write(f, "maps\n", 5);
        while ((n = read(m, b, sizeof b)) > 0) write(f, b, n);
        close(m); close(f);
    }
}
__attribute__((constructor)) static void start(void) {
    const char *p = getenv("EARLY_END_STACK");
    if (!p) return;
    strncpy(path, p, sizeof path - 1);
    void *at[1]; backtrace(at, 1);
    struct sigaction a; memset(&a, 0, sizeof a);
    a.sa_handler = on; a.sa_flags = SA_RESETHAND | SA_NODEFER;
    sigaction(SIGABRT, &a, 0); sigaction(SIGSEGV, &a, 0); sigaction(SIGBUS, &a, 0);
    sigaction(SIGILL, &a, 0); sigaction(SIGTRAP, &a, 0); sigaction(SIGFPE, &a, 0);
}
"""


def build_trace(work):
    if not shutil.which("cc"):
        return ""
    source, out = os.path.join(work, "trace.c"), os.path.join(work, "trace.so")
    with open(source, "w") as f:
        f.write(TRACE)
    return out if subprocess.run(["cc", "-shared", "-fPIC", "-O1", "-o", out, source]).returncode == 0 else ""


def descendants(pid):
    children = collections.defaultdict(list)
    for name in os.listdir("/proc"):
        if name.isdigit():
            try:
                stat = open(f"/proc/{name}/stat").read()
                children[int(stat[stat.rindex(")") + 2:].split()[1])].append(int(name))
            except (OSError, ValueError, IndexError):
                pass
    found, todo = [], [pid]
    while todo:
        for c in children[todo.pop()]:
            found.append(c)
            todo.append(c)
    return found


def send(pid, sig):
    try:
        os.kill(pid, sig)
    except ProcessLookupError:
        pass


def read_file(path, limit=None):
    try:
        with open(path, errors="replace") as f:
            text = f.read()
        return text[-limit:] if limit else text
    except OSError:
        return ""


def one(what, how, delay_ms, wrapper, trace):
    """One start, told to end `delay_ms` after it: what came of it."""
    work = tempfile.mkdtemp(prefix="kit-early-", dir="/tmp")
    out = os.path.join(work, "program")
    env = dict(os.environ, XDG_RUNTIME_DIR=work, KIT_ADDON=os.environ.get("KIT_ADDON") or os.path.join(KIT, "target", "addon", "kit_node_host.node"),
               DBUS_SESSION_BUS_ADDRESS=f"unix:path={work}/bus", KIT_TRACE_WINDOW="1")
    for name in ("WAYLAND_DISPLAY", "NOTIFY_SOCKET", "KIT_NEW_INSTANCE", "DISPLAY"):
        env.pop(name, None)
    bus = subprocess.Popen(["dbus-daemon", "--session", "--nofork", f"--address=unix:path={work}/bus"], env=env,
                           stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
    comp = app = None
    log_path = os.path.join(work, "compositor.log")
    try:
        wait_for(lambda: os.path.exists(f"{work}/bus"), 5)
        wrapped = [sys.executable, "-I", wrapper, out, trace]
        shell = [*wrapped, NODE, CLI, "start", "--app", SHELL, "--bundle", BUNDLE]
        args = [COMPOSITOR, "--headless", "--size", "1200x800", "--scale", "1", "--renderer", "pixman", "--socket", "desktop", "--control",
                "--no-shell-folders", "--wallpaper", "none"]
        if what == "shell":
            args += ["--shell-reserving", " ".join(shell)]
        with open(log_path, "w") as log:
            comp = subprocess.Popen(args, cwd=KIT, env=env, stdout=log, stderr=subprocess.STDOUT)
        if what == "app":
            if not wait_for(lambda: os.path.exists(f"{work}/desktop.control"), 15):
                return {"red": "no compositor", "log": read_file(log_path, 1000)}
            app = subprocess.Popen([*wrapped, NODE, CLI, "start", "--bundle", WINDOW], cwd=os.path.dirname(WINDOW),
                                   env=dict(env, WAYLAND_DISPLAY="desktop", SHELL_TEST_MODE="window", KIT_APP_ID=APP_ID))
        if not wait_for(lambda: os.path.exists(out + ".pid"), 20, 0.002):
            return {"red": "did not start", "log": read_file(log_path, 1000)}
        pid, started = read_file(out + ".pid").split()
        pid, started = int(pid), float(started)
        time.sleep(max(0, started + delay_ms / 1000 - time.monotonic()))
        if os.path.exists(out + ".end"):
            return {"red": "ended by itself", "end": read_file(out + ".end"), "err": read_file(out + ".err", 1500)}
        # What had come of the start when it was told, from what it said itself.
        said = read_file(out + ".err")
        stage = "first frame" if "first frame came" in said or '"first-frame"' in said else "window" if "the window is drawn on" in said else "starting"
        told, told_ms = time.monotonic(), round(time.time() * 1000, 1)
        if how == "signal":
            send(pid, signal.SIGTERM)
        elif how == "leave":
            comp.send_signal(signal.SIGTERM)
        elif how == "signout":
            for p in [pid, *descendants(pid), comp.pid, bus.pid]:
                send(p, signal.SIGTERM)
        else:
            comp.kill()
        if wait_for(lambda: os.path.exists(out + ".end"), STUCK_S, 0.005):
            end = json.loads(read_file(out + ".end"))
            code, took = end["code"], end["at"] - told
        else:
            code, took = None, time.monotonic() - told
            send(pid, signal.SIGKILL)
        quiet_signal = code == -signal.SIGTERM
        limit = LATE_S[how] if stage == "first frame" else max(LATE_S[how], LATE_BEFORE_FRAME_S)
        bad = code is None or (code < 0 and not quiet_signal) or took > limit
        result = {"code": code, "took": round(took, 3), "stage": stage}
        # (What the compositor killed is not the program but what records its end: counted apart.)
        result["killed"] = how == "leave" and "did not leave on SIGTERM" in read_file(log_path)
        if bad:
            result["red"] = "did not end" if code is None else f"signal {-code}" if code < 0 and not quiet_signal else "late"
            # Without the helper's lines, which say nothing of the start or the end.
            lines = [l for l in read_file(out + ".err").splitlines() if not l.startswith("kit-system")]
            result["err"] = f"told at {told_ms} ms\n" + "\n".join(lines)[-5000:]
            result["stack"] = read_file(out + ".stack")
        return result
    finally:
        # Only what this try started.
        if app or comp:
            ids = read_file(out + ".pid").split()
            if ids and not os.path.exists(out + ".end"):
                send(int(ids[0]), signal.SIGKILL)
        for p in (app, comp, bus):
            if p:
                for d in descendants(p.pid):
                    send(d, signal.SIGKILL)
                p.kill()
                p.wait()
        shutil.rmtree(work, ignore_errors=True)


def stack_of(text):
    """The stack's lines, and of the mappings only those the lines name."""
    head, _, maps = text.partition("\nmaps\n")
    bases = {}
    for line in maps.splitlines():
        parts = line.split()
        if len(parts) > 5 and parts[5] not in bases:
            bases[parts[5]] = parts[0].split("-")[0]
    named = {p: b for p, b in bases.items() if p in head}
    return head[:6000] + "\n" + "\n".join(f"{p} loaded at {b}" for p, b in named.items())


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--rounds", type=int, default=1)
    parser.add_argument("--only", default="signal,leave,signout,gone")
    parser.add_argument("--what", default="shell,app")
    parser.add_argument("--to", type=int, default=2500)
    parser.add_argument("--step", type=int, default=50)
    parser.add_argument("--side", type=int, default=2)
    parser.add_argument("--late", type=float, help="seconds, over the defaults above: for a look at what a try did")
    args = parser.parse_args()
    if args.late is not None:
        LATE_S.update(dict.fromkeys(LATE_S, args.late))
        global LATE_BEFORE_FRAME_S
        LATE_BEFORE_FRAME_S = args.late
    if not os.access(COMPOSITOR, os.X_OK):
        if os.path.exists(os.path.join(KIT, "target", "compositor", "required")):
            check("early-end.compositor", False, f"no compositor at {os.path.relpath(COMPOSITOR, KIT)}, and this run must have one")
        else:
            print(f"UNJUDGED early-end: SKIPPED, no compositor at {os.path.relpath(COMPOSITOR, KIT)} (KIT_COMPOSITOR)", flush=True)
        return
    work = tempfile.mkdtemp(prefix="kit-early-trace-", dir="/tmp")
    trace = build_trace(work)
    wrapper = os.path.join(work, "wrapper.py")
    with open(wrapper, "w") as f:
        f.write(WRAPPER)
    print(f"stacks: {'by a preloaded handler' if trace else 'none, no C compiler'}", flush=True)
    try:
        for what in args.what.split(","):
            for how in args.only.split(","):
                if what == "app" and how in ("leave", "gone"):
                    continue
                tries = [d for _ in range(args.rounds) for d in range(0, args.to + 1, args.step)]
                with concurrent.futures.ThreadPoolExecutor(args.side) as pool:
                    results = list(pool.map(lambda d: (d, one(what, how, d, wrapper, trace)), tries))
                reds = [(d, r) for d, r in results if "red" in r]
                stages = collections.Counter(r.get("stage") for _, r in results)
                codes = collections.Counter(str(r.get("code")) for _, r in results)
                took = sorted(r["took"] for _, r in results if "took" in r)
                check(f"early-end.{what}.{how}", not reds and stages["starting"] and stages["first frame"],
                      {"tries": len(results), "red": len(reds), "by": dict(collections.Counter(r["red"] for _, r in reds)),
                       "told_while": dict(stages), "over_1s_before_first_frame": sum(r.get("took", 0) > 1 for _, r in results if r.get("stage") != "first frame"), "codes": dict(codes), "killed_by_compositor": sum(bool(r.get("killed")) for _, r in results), "took_s": took and [took[len(took) // 2], took[-1]],
                       "red_at_ms": sorted(d for d, _ in reds)[:40]})
                shown = set()
                for d, r in reds:
                    key = (r["red"], r.get("code"), r.get("stage") == "first frame", (r.get("stack") or "")[:300].split("\n")[0])
                    if len(shown) >= 6 or key in shown:
                        continue
                    shown.add(key)
                    print(f"--- {what} {how} at {d} ms: {r['red']}, code {r.get('code')}, after {r.get('took')} s, told while {r.get('stage')}")
                    print(r.get("err") or r.get("log") or r.get("end") or "")
                    if r.get("stack"):
                        print(stack_of(r["stack"]))
                    sys.stdout.flush()
    finally:
        shutil.rmtree(work, ignore_errors=True)
    print(f"{len(failures)} failures", flush=True)


if __name__ == "__main__":
    main()
    sys.exit(len(failures))
