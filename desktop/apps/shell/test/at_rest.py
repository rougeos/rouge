#!/usr/bin/env python3
"""What the desktop at rest wakes the processor for (T3046).

Our compositor, headless, with the painter, the desktop's program and the lock's program as the
image's pieces have them, a system bus with a stand-in power service (fake-power) and a stand-in
login service (fake-computer). It is left alone, and then each thread's voluntary switches over a
minute are counted (both kinds, as hardware/apple/hil/power-bench.py does), by program; and the frames
the compositor draws and each surface commits. No figure is a time: a hosted machine's times are rough.

    python3 ../desktop/apps/shell/test/at_rest.py [--seconds 60] [--settle 20] [--strace FILE]

The bundles (desktop/apps/shell, shell-painter, lock: dist/app.mjs) and the stand-ins must be built."""
import argparse, collections, contextlib, os, re, shutil, signal, subprocess, sys, tempfile, time

HERE = os.path.dirname(os.path.abspath(__file__))
KIT = os.path.abspath(os.path.join(HERE, "..", "..", "..", "..", "kit"))
APPS = os.path.join(KIT, "..", "desktop", "apps")
sys.path.insert(0, os.path.join(KIT, "tests", "lib"))
from kitapp import CLI, NODE  # noqa: E402
from compositor import COMPOSITOR, ask, wait_for  # noqa: E402
from upower import UPower  # noqa: E402

FAKE_COMPUTER = next((h for h in (os.path.join(KIT, "target", "addon", "kit-system-fake-computer"),
                                  os.path.join(KIT, "..", "desktop", "system", "target", "release", "kit-system-fake-computer")) if os.access(h, os.X_OK)), None)

# The pieces of the image (os/elements/kit/{painter,launcher,lock}.bst), with the keys their
# declarations give.
PIECES = (("painter", "shell-painter", ["--order", "5"]), ("shell", "shell", ["--order", "20", "--reserves"]), ("lock", "lock", ["--order", "30"]))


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
    """(pid, tid) -> (program, thread, voluntary switches)."""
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


def commits(log_path, since, until):
    """From the WAYLAND_DEBUG lines of the log between two of its sizes: commits of each surface, by the
    program (the start of its line) and the surface's name where it is a layer surface."""
    names, out = {}, collections.Counter()
    text = open(log_path, "rb").read()
    offset = 0
    for raw in text.splitlines(True):
        line, at = raw.decode(errors="replace"), offset
        offset += len(raw)
        program = re.split(r"\[\s*\d", line)[0].strip()[-40:]
        if m := re.search(r"get_layer_surface\(.*?wl_surface[@#](\d+),.*\"([^\"]*)\"\)", line):
            names[program, m[1]] = m[2]
        elif since <= at < until and (m := re.search(r"wl_surface[@#](\d+)\.commit\(\)", line)):
            out[f"{program} surface {m[1]} {names.get((program, m[1]), '')}"] += 1
    return out


def desktop(work, strace=None, start="open", wayland_debug=False):
    """The compositor with its pieces and the services they read; returns (processes to count, stop)."""
    upower = UPower()
    upower.start()
    login = subprocess.Popen([FAKE_COMPUTER], stdin=subprocess.PIPE, stdout=subprocess.PIPE, text=True,
                             env=dict(os.environ, DBUS_SESSION_BUS_ADDRESS=upower.address))
    login.stdout.readline()
    folder, home, runtime, credentials = (os.path.join(work, n) for n in ("shell.d", "home", "run", "credentials"))
    for made in (folder, home, runtime, credentials):
        os.makedirs(made, mode=0o700)
    wrapper = os.path.join(work, "piece")
    with open(wrapper, "w") as f:
        # The compositor hands a shell piece a few variables alone.
        f.write(f"#!/bin/sh\nexport DBUS_SYSTEM_BUS_ADDRESS={upower.address} KIT_ADDON={os.environ.get('KIT_ADDON', os.path.join(KIT, 'target', 'addon', 'kit_node_host.node'))}\n"
                + ("export WAYLAND_DEBUG=client\n" if wayland_debug else "")
                + f'exec {NODE} {CLI} start --app "$1" --bundle "$1/dist/app.mjs"\n')
    os.chmod(wrapper, 0o755)
    for name, app, more in PIECES:
        app = os.path.normpath(os.path.join(APPS, app))
        out = os.path.join(folder, f"{name}.shell")
        subprocess.run([NODE, CLI, "shell-piece", "--name", name, "--installed", app, *more, "--out", out], cwd=app, check=True, stdout=subprocess.DEVNULL)
        lines = [f"command = {wrapper} {app}" if l.startswith("command") else l for l in open(out).read().splitlines()]
        with open(out, "w") as f:
            f.write("\n".join(lines) + "\n")
    with open(os.path.join(credentials, "permit"), "w") as f:
        f.write(f"{int((time.clock_gettime(time.CLOCK_BOOTTIME) + 60) * 1e6)}\n")
    env = dict(os.environ, HOME=home, XDG_RUNTIME_DIR=runtime, XDG_CONFIG_HOME=f"{home}/config", XDG_CACHE_HOME=f"{home}/cache",
               XDG_DATA_HOME=f"{home}/data", XDG_STATE_HOME=f"{home}/state", ROUGE_COMPOSITOR_TEST_INPUT="1",
               CREDENTIALS_DIRECTORY=credentials, KIT_LANG="en")
    env.pop("WAYLAND_DISPLAY", None)
    env.pop("NOTIFY_SOCKET", None)
    log_path = os.path.join(work, "compositor.log")
    command = [COMPOSITOR, "--headless", "--size", "1280x800", "--scale", "1", "--renderer", "pixman", "--socket", "desktop", "--control",
               "--shell-folders", folder, "--wallpaper", "none", "--start", start]
    if strace:
        command = [*strace, *command]
    comp = subprocess.Popen(command, cwd=KIT, env=env, stdout=open(log_path, "w"), stderr=subprocess.STDOUT)
    ctl = os.path.join(runtime, "desktop.control")

    def stop():
        comp.send_signal(signal.SIGTERM)
        with contextlib.suppress(subprocess.TimeoutExpired):
            comp.wait(10)
        comp.kill()
        login.stdin.close()
        login.wait(5)
        upower.close()

    if not wait_for(lambda: os.path.exists(ctl), 30):
        stop()
        raise RuntimeError("the compositor did not start:\n" + open(log_path).read()[-3000:])
    env = dict(env, WAYLAND_DISPLAY="desktop", DBUS_SYSTEM_BUS_ADDRESS=upower.address,
               KIT_ADDON=os.environ.get("KIT_ADDON", os.path.join(KIT, "target", "addon", "kit_node_host.node")))
    return {"compositor": comp, "ctl": ctl, "log": log_path, "roots": [comp.pid, upower.bus], "env": env, "stop": stop}


def measure(d, seconds, label):
    before, drawn = count(d["roots"]), ask(d["ctl"], {"cmd": "frames"})["frames"]["drawn"]
    time.sleep(seconds)
    after = count(d["roots"])
    rows = collections.defaultdict(lambda: collections.Counter())
    for key, (program, thread, n) in after.items():
        was = before.get(key)
        # (A thread that started meanwhile counts from nothing: a program started anew is a wake too.)
        rows[program][thread] += n - (was[2] if was else 0)
    drawn = ask(d["ctl"], {"cmd": "frames"})["frames"]["drawn"] - drawn
    print(f"\n== {label}: wakes in {seconds} s, by program and thread; the compositor drew {drawn} frames")
    for program, threads in sorted(rows.items(), key=lambda r: -sum(r[1].values())):
        said = ", ".join(f"{t} {n}" for t, n in threads.most_common() if n)
        print(f"{sum(threads.values()):6d}  {program}: {said}")
    return {p: sum(t.values()) for p, t in rows.items()}


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--seconds", type=int, default=60)
    ap.add_argument("--settle", type=int, default=20)
    ap.add_argument("--strace", help="a file: strace every program into it (ARGS of strace in STRACE)")
    ap.add_argument("--only", help="desktop or behind")
    ap.add_argument("--frames", action="store_true", help="log what every surface commits (WAYLAND_DEBUG; not for a count of wakes)")
    ap.add_argument("--apps", default="", help="folders under apps/, each opened in turn over the desktop and left")
    a = ap.parse_args()
    for label, start in (("the desktop at rest", "open"), ("the sign-in screen behind another session", "locked")):
        if a.only and a.only not in label:
            continue
        work = tempfile.mkdtemp(prefix="at-rest-", dir="/tmp")
        trace = None
        if a.strace:
            trace = [*os.environ.get("STRACE", "strace").split(), "-f", "-tt", "-yy", "-s", "0", "-o", f"{a.strace}.{start}",
                     "-e", "trace=epoll_wait,epoll_pwait,epoll_pwait2,poll,ppoll,futex,nanosleep,clock_nanosleep,timerfd_settime,read,recvmsg,recvfrom,write,sendmsg,execve"]
        d = desktop(work, trace, start, a.frames)
        try:
            if start == "locked":
                time.sleep(8)
                print("away:", ask(d["ctl"], {"cmd": "test_lock", "event": "away"}))
            time.sleep(a.settle)
            if a.strace:
                with open(f"{a.strace}.{start}.window", "w") as f:
                    f.write(f"{time.strftime('%H:%M:%S')}\n")
                    f.write("".join(f"{pid} {tid} {p} {t}\n" for (pid, tid), (p, t, _) in count(d["roots"]).items()))
            since = os.path.getsize(d["log"])
            measure(d, a.seconds, label)
            if a.frames:
                print("commits:", dict(commits(d["log"], since, os.path.getsize(d["log"]))))
                shutil.copy(d["log"], os.path.join(os.environ.get("KIT_JOB_FILES", "/tmp"), f"frames-{start}.log"))
            for name in filter(None, a.apps.split(",")) if start == "open" else ():
                app = os.path.join(KIT, "..", "apps", name)
                log = os.path.join(work, f"{name}.log")
                proc = subprocess.Popen([NODE, CLI, "start", "--app", app, "--bundle", os.path.join(app, "dist", "app.mjs")], cwd=app,
                                        env=dict(d["env"], **({"WAYLAND_DEBUG": "client"} if a.frames else {})), stdout=open(log, "w"), stderr=subprocess.STDOUT)
                try:
                    time.sleep(a.settle)
                    d["roots"].append(proc.pid)
                    since = os.path.getsize(log)
                    measure(d, a.seconds, f"{name} open and untouched")
                    if a.frames:
                        print("commits:", dict(commits(log, since, os.path.getsize(log))))
                    print("windows:", [(w.get("app_id"), w.get("focused")) for w in ask(d["ctl"], {"cmd": "windows"})["windows"]])
                    if proc.poll() is not None:
                        print(open(log).read()[-2000:])
                finally:
                    d["roots"].remove(proc.pid) if proc.pid in d["roots"] else None
                    proc.terminate()
                    proc.wait(10)
            if a.strace:
                with open(f"{a.strace}.{start}.window", "a") as f:
                    f.write(f"end {time.strftime('%H:%M:%S')}\n")
        finally:
            d["stop"]()
            shutil.copy(d["log"], os.path.join(os.environ.get("KIT_JOB_FILES", "/tmp"), f"compositor-{start}.log"))
            shutil.rmtree(work, ignore_errors=True)


if __name__ == "__main__":
    main()
