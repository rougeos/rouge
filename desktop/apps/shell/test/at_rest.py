#!/usr/bin/env python3
"""The desktop at rest wakes the processor only for a change (T3046).

Our compositor, headless, with the painter, the desktop's program and the lock's program as the
image's pieces have them, and a system bus with a stand-in power service (fake-power) and no login
service. It is left alone for 20 s, and then each thread's switches over a minute are counted (both
kinds, as hardware/apple/hil/power-bench.py does), by program, and the frames the compositor draws.
No figure is a time: a hosted machine's times are rough.

- A helper (kit-system, rouge-menus), the bus and the compositor wake under 10 times each. Before
  T3046 the session helper woke 250 times and the bus 120, for a list read every second.
- A program of ours in Node wakes under 250 times, which a timer of a quarter of a second passes.
  Most of what it does wake is not ours to stop: the engine's own threads for its first minutes, the
  watchdog of a program that hangs (T2211, about 20 with the ping that answers it), the renderer's,
  and the redraw of the clock's minute.
- The compositor draws 2 frames at most: the clock's minute.

    python3 ../desktop/apps/shell/test/at_rest.py

Linux, in the headless session. The bundles (desktop/apps/shell, shell-painter, lock: dist/app.mjs)
and desktop/system's release build must be there. Each check prints PASS or FAIL with what it saw;
the exit status is the number of failures."""
import collections, contextlib, os, shutil, signal, subprocess, sys, tempfile, time

HERE = os.path.dirname(os.path.abspath(__file__))
KIT = os.path.abspath(os.path.join(HERE, "..", "..", "..", "..", "kit"))
APPS = os.path.join(KIT, "..", "desktop", "apps")
sys.path.insert(0, os.path.join(KIT, "tests", "lib"))
from kitapp import CLI, NODE  # noqa: E402
from checks import check, failures  # noqa: E402
from compositor import COMPOSITOR, ask, wait_for  # noqa: E402
from upower import FAKE_POWER, UPower  # noqa: E402

ADDON = os.environ.get("KIT_ADDON") or os.path.join(KIT, "target", "addon", "kit_node_host.node")
# The pieces of the image (os/elements/kit/{painter,launcher,lock}.bst), with the order their
# elements give.
PIECES = (("painter", "shell-painter", ["--order", "5"]), ("shell", "shell", ["--order", "20", "--reserves"]), ("lock", "lock", ["--order", "30"]))
SETTLE_S, MEASURE_S = 20, 60
MOST, MOST_NODE, MOST_FRAMES = 10, 250, 2


def tree(root):
    """Every process at or below `root`."""
    parents = {}
    for p in filter(str.isdigit, os.listdir("/proc")):
        with contextlib.suppress(OSError):
            parents[int(p)] = int(open(f"/proc/{p}/stat").read().rpartition(")")[2].split()[1])
    out = {root}
    while more := {p for p, up in parents.items() if up in out} - out:
        out |= more
    return out


def program_of(pid):
    args = open(f"/proc/{pid}/cmdline").read().split("\0")
    name = os.path.basename(args[0])
    if "--app" in args:
        return "node " + os.path.basename(os.path.normpath(args[args.index("--app") + 1]))
    if name.startswith("kit-system") and len(args) > 1 and args[1]:
        return f"{name} {args[1]}"
    return name


def count(roots):
    """(pid, tid) -> (program, thread, switches)."""
    out = {}
    for root in roots:
        for pid in tree(root):
            with contextlib.suppress(OSError):
                program = program_of(pid)
                for tid in os.listdir(f"/proc/{pid}/task"):
                    with contextlib.suppress(OSError):
                        said = dict(l.split(":", 1) for l in open(f"/proc/{pid}/task/{tid}/status") if ":" in l)
                        out[(pid, int(tid))] = (program, said["Name"].strip(), int(said["voluntary_ctxt_switches"]) + int(said["nonvoluntary_ctxt_switches"]))
    return out


def run(work, upower):
    folder, home, runtime, credentials = (os.path.join(work, n) for n in ("shell.d", "home", "run", "credentials"))
    for made in (folder, home, runtime, credentials):
        os.makedirs(made, mode=0o700)
    wrapper = os.path.join(work, "piece")
    with open(wrapper, "w") as f:
        # The compositor hands a shell piece a few variables alone.
        f.write(f"#!/bin/sh\nexport DBUS_SYSTEM_BUS_ADDRESS={upower.address} KIT_ADDON={ADDON}\n"
                f'exec {NODE} {CLI} start --app "$1" --bundle "$1/dist/app.mjs"\n')
    os.chmod(wrapper, 0o755)
    for name, app, more in PIECES:
        app = os.path.normpath(os.path.join(APPS, app))
        out = os.path.join(folder, f"{name}.shell")
        subprocess.run([NODE, CLI, "shell-piece", "--name", name, "--installed", app, *more, "--out", out], cwd=app, check=True, stdout=subprocess.DEVNULL)
        lines = [f"command = {wrapper} {app}" if l.startswith("command") else l for l in open(out).read().splitlines()]
        with open(out, "w") as f:
            f.write("\n".join(lines) + "\n")
    # A session starts locked, but for the permission to open once: good for a minute here.
    with open(os.path.join(credentials, "permit"), "w") as f:
        f.write(f"{int((time.clock_gettime(time.CLOCK_BOOTTIME) + 60) * 1e6)}\n")
    env = dict(os.environ, HOME=home, XDG_RUNTIME_DIR=runtime, XDG_CONFIG_HOME=f"{home}/config", XDG_CACHE_HOME=f"{home}/cache",
               XDG_DATA_HOME=f"{home}/data", XDG_STATE_HOME=f"{home}/state", ROUGE_COMPOSITOR_TEST_INPUT="1",
               CREDENTIALS_DIRECTORY=credentials, KIT_LANG="en")
    env.pop("WAYLAND_DISPLAY", None)
    env.pop("NOTIFY_SOCKET", None)
    log_path, ctl = os.path.join(work, "compositor.log"), os.path.join(runtime, "desktop.control")
    comp = subprocess.Popen([COMPOSITOR, "--headless", "--size", "1280x800", "--scale", "1", "--renderer", "pixman", "--socket", "desktop", "--control",
                             "--shell-folders", folder, "--wallpaper", "none", "--start", "open"], cwd=KIT, env=env, stdout=open(log_path, "w"), stderr=subprocess.STDOUT)
    frames = lambda: ask(ctl, {"cmd": "frames"})["frames"]["drawn"]
    try:
        if not wait_for(lambda: os.path.exists(ctl), 30):
            check("at-rest.start", False, {"log": open(log_path).read()[-2000:]})
            return
        time.sleep(SETTLE_S)
        before, drawn = count([comp.pid, upower.bus]), frames()
        time.sleep(MEASURE_S)
        after, drawn = count([comp.pid, upower.bus]), frames() - drawn
    finally:
        comp.send_signal(signal.SIGTERM)
        with contextlib.suppress(subprocess.TimeoutExpired):
            comp.wait(10)
        comp.kill()
        saved = os.path.join(KIT, "tests", "results", "at-rest")
        os.makedirs(saved, exist_ok=True)
        shutil.copy(log_path, saved)

    woke = collections.defaultdict(collections.Counter)
    for key, (program, thread, n) in after.items():
        # (A thread that started meanwhile counts from nothing: a program started anew is a wake too.)
        woke[program][thread] += n - (before[key][2] if key in before else 0)
    for program, threads in sorted(woke.items(), key=lambda r: -sum(r[1].values())):
        print(f"FIGURE at-rest.wakes {sum(threads.values()):5d} a minute, {program}: {', '.join(f'{t} {n}' for t, n in threads.most_common() if n)}", flush=True)
    total = {program: sum(threads.values()) for program, threads in woke.items()}
    # Without a graphics card the processor draws, in threads of the driver's that wake 20 to 130 times for
    # one frame, by how busy the machine is. They are no timer, and what is drawn is counted below.
    nodes = {program: sum(n for t, n in threads.items() if not t.startswith("llvmpipe")) for program, threads in woke.items() if program.startswith("node ")}
    others = {program: n for program, n in total.items() if program not in nodes}
    check("at-rest.the-pieces-run", set(nodes) == {"node shell", "node shell-painter", "node lock"}, sorted(total))
    check("at-rest.helpers-bus-and-compositor-sleep", all(n < MOST for n in others.values()), others)
    check("at-rest.programs-have-no-fast-timer", all(n < MOST_NODE for n in nodes.values()), nodes)
    check("at-rest.nothing-is-drawn-unasked", drawn <= MOST_FRAMES, {"frames in a minute": drawn})


def main():
    if not os.access(COMPOSITOR, os.X_OK):
        print(f"UNJUDGED at-rest: SKIPPED, no compositor at {os.path.relpath(COMPOSITOR, KIT)}", flush=True)
        return
    if FAKE_POWER is None:
        check("at-rest.power", False, "no stand-in power service: desktop/system's release build has it")
        return
    work = tempfile.mkdtemp(prefix="kit-at-rest-", dir="/tmp")
    upower = UPower()
    upower.start()
    try:
        run(work, upower)
    finally:
        upower.close()
        shutil.rmtree(work, ignore_errors=True)


if __name__ == "__main__":
    main()
    sys.exit(len(failures))
