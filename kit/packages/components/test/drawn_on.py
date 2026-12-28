#!/usr/bin/env python3
"""What draws a window (`drawn-on`; T042): the inspect's `window` request reports it as `drawnOn`
(`on`: "gpu", "gpu-software", "cpu" or "pending"; `gpu`: the GPU adapter's name once one was made;
`why`: the reason the GPU was given up, when it was), and the app's log says it in one line when it
changes ("kit: the window is drawn on: ...").

- `drawn-on.gpu`: the demo with the GPU asked for from the first frame (the shipped painter
  setting turned off: `painter="gpu"` in tests/lib/kitapp.py). The window is drawn on a GPU, a
  software one counting (lavapipe, in the workflow's container and in a VM), with the adapter
  named, and the log line says so. This is the reading the image's graphics run is held to: where
  it reads "cpu", its `why` says what failed.
- `drawn-on.cpu`: the demo on the software painter (`painter="cpu"`): the window reads "cpu", so the
  reading follows the window and is not a constant.
- `drawn-on.no-card`: the app as shipped, on a machine with no graphics card: drawn on the CPU, and no
  graphics driver in the process, Mesa's software GPU included (T420: they are about 30 MB for the
  life of the app). Vulkan's loader, which opens them, is there from the start (T1887); what it takes
  is printed. UNJUDGED where a card is.

Linux, in the headless session (tests/lib/session.sh).
  python3 drawn_on.py"""
import glob, os, re, sys, time

HERE = os.path.dirname(os.path.abspath(__file__))
KIT = os.path.abspath(os.path.join(HERE, "..", "..", ".."))
sys.path.insert(0, os.path.join(KIT, "tests", "lib"))
from kitapp import App  # noqa: E402
from checks import check, failures  # noqa: E402


def cpu_seconds(pid):
    """User and system time of a process and its threads, in seconds (Linux)."""
    with open(f"/proc/{pid}/stat") as f:
        fields = f.read().rsplit(")", 1)[1].split()
    return round((int(fields[11]) + int(fields[12])) / os.sysconf("SC_CLK_TCK"), 1)


def threads(pid):
    """Each thread of the app that is not asleep in a poll: its name, state and what it waits in."""
    seen = {}
    for t in os.listdir(f"/proc/{pid}/task"):
        try:
            name = open(f"/proc/{pid}/task/{t}/comm").read().strip()
            state = open(f"/proc/{pid}/task/{t}/stat").read().rsplit(")", 1)[1].split()[0]
            wchan = open(f"/proc/{pid}/task/{t}/wchan").read().strip()
        except OSError:
            continue
        try:
            call = open(f"/proc/{pid}/task/{t}/syscall").read().split()[0]
        except OSError:
            call = "?"
        key = f"{name} {state} {wchan} syscall {call}"
        seen[key] = seen.get(key, 0) + 1
    return seen


def windows():
    """What the compositor shows: each window's app, pid, whether it is visible, and the focus."""
    import json, subprocess
    try:
        tree = json.loads(subprocess.run(["swaymsg", "-t", "get_tree", "-r"], capture_output=True, text=True, timeout=5).stdout)
    except Exception as e:  # noqa: BLE001
        return repr(e)
    out, stack = [], [tree]
    while stack:
        n = stack.pop()
        if n.get("type") in ("con", "floating_con") and n.get("pid"):
            out.append({k: n.get(k) for k in ("app_id", "pid", "visible", "focused", "fullscreen_mode", "rect")})
        stack += n.get("nodes", []) + n.get("floating_nodes", [])
    return out


def environment():
    """What could differ between two machines running the same container (T042): processors,
    memory, the kernel and what the container may do, the GPU's device nodes and Vulkan drivers,
    Mesa's cache folder, the runtime folder, and the compositor's renderer and output."""
    import json, platform, subprocess
    env = {"processors": len(os.sched_getaffinity(0)), "kernel": platform.release()}
    try:
        env["memory MB"] = int(open("/proc/meminfo").read().split()[1]) // 1024
    except OSError:
        pass
    status = dict(line.split(":", 1) for line in open("/proc/self/status") if ":" in line)
    env["seccomp"] = status.get("Seccomp", "?").strip()
    env["no new privileges"] = status.get("NoNewPrivs", "?").strip()
    try:
        os.close(os.memfd_create("probe"))
        env["memfd"] = True
    except OSError as e:
        env["memfd"] = repr(e)
    try:
        env["userfaultfd sysctl"] = open("/proc/sys/vm/unprivileged_userfaultfd").read().strip()
    except OSError:
        env["userfaultfd sysctl"] = None
    env["/dev/dri"] = sorted(os.listdir("/dev/dri")) if os.path.isdir("/dev/dri") else None
    env["vulkan drivers"] = sorted(os.path.basename(f) for f in glob.glob("/usr/share/vulkan/icd.d/*.json"))
    cache = os.environ.get("MESA_SHADER_CACHE_DIR") or os.path.join(
        os.environ.get("XDG_CACHE_HOME") or os.path.join(os.path.expanduser("~"), ".cache"), "mesa_shader_cache_db")
    parent = cache
    while parent and not os.path.exists(parent):
        parent = os.path.dirname(parent)
    env["mesa cache"] = {"path": cache, "exists": os.path.exists(cache), "writable": os.access(parent, os.W_OK)}
    rt = os.environ.get("XDG_RUNTIME_DIR", "")
    fs = [line.split()[2] for line in open("/proc/mounts") if rt.startswith(line.split()[1])]
    env["runtime folder"] = {"path": rt, "filesystem": fs[-1] if fs else None}
    state = os.environ.get("SESS_STATE", "")
    try:
        pid = open(os.path.join(state, "sway.pid")).read().strip()
        senv = dict(x.split("=", 1) for x in open(f"/proc/{pid}/environ").read().split("\0") if "=" in x)
        env["sway renderer"] = senv.get("WLR_RENDERER")
    except (OSError, ValueError):
        env["sway renderer"] = None
    try:
        outs = json.loads(subprocess.run(["swaymsg", "-t", "get_outputs", "-r"], capture_output=True, text=True, timeout=5).stdout)
        env["outputs"] = [{k: o.get(k) for k in ("name", "current_mode", "scale", "adaptive_sync_status", "dpms", "power")} for o in outs]
    except Exception as e:  # noqa: BLE001
        env["outputs"] = repr(e)
    try:
        log = open(os.path.join(state, "sway.log"), errors="replace").read().splitlines()
        env["sway log, renderer lines"] = [l[-160:] for l in log if re.search(r"render|vulkan|gles|pixman|EGL", l, re.I)][:8]
    except OSError:
        pass
    return env


def drivers(pid):
    """The graphics drivers a process has loaded, by file name."""
    files = {line.split(None, 5)[5].strip() for line in open(f"/proc/{pid}/maps") if line.count("/")}
    return sorted(n for n in map(os.path.basename, files) if re.match(r"libvulkan|libLLVM|libgallium|lib(E|)GL", n))


def loader_kb(pid):
    """What Vulkan's loader takes of a process's memory, in KB: all of it, and what no other shares."""
    all_of_it, own, is_loader = 0, 0, False
    for line in open(f"/proc/{pid}/smaps"):
        words = line.split()
        if re.match(r"[0-9a-f]+-[0-9a-f]+$", words[0]):
            is_loader = "/libvulkan.so" in line
        elif is_loader and words[0] == "Rss:":
            all_of_it += int(words[1])
        elif is_loader and words[0] in ("Private_Clean:", "Private_Dirty:"):
            own += int(words[1])
    return {"all": all_of_it, "own": own}


def read(painter, n, bundle=None, name=None):
    name = name or painter
    # The protocol's last requests and events, for the window that is to be drawn on the GPU.
    # The components' own test app, which behaviour.sh builds; the demo's bundle (kitapp's default)
    # is built by other jobs only, and without it no first frame ever came (T042).
    a = App(painter=painter, n=n, size="640x480", env={"WAYLAND_DEBUG": "client"} if painter != "cpu" else None,
            bundle=bundle or os.path.join(HERE, "app", "dist", "app.mjs"))
    try:
        # The first frame can take long on a software GPU (T042: over 20 s on the workflow's
        # runners). The time is printed with the app's processor time beside it, second by second,
        # so that a run tells work (processor time growing with the wait) from a wait (it does not).
        # This part judges what drew, not how fast: it fails only at the limit.
        start, cpus, steps = time.time(), len(os.sched_getaffinity(0)), []
        while True:
            try:
                a.wait_first_frame(1)
                break
            except RuntimeError as e:
                if "no first frame" not in str(e):
                    raise
                if time.time() - start > 90:
                    print(f"MEASURE drawn-on.{name}.no-first-frame: {time.time() - start:.1f} s, {cpus} processors; "
                          f"[s, processor s] {steps[::5]}; threads {threads(a.p.pid)}; windows {windows()}", flush=True)
                    tail = open(a.err_path, errors="replace").read().splitlines()
                    print(f"REPORT drawn-on.{name}.log-tail: {len(tail)} lines in all; the last 80:", flush=True)
                    for line in tail[-80:]:
                        print("  " + line[:300], flush=True)
                    raise RuntimeError(f"no first frame on {name} in 90 s") from None
                steps.append([round(time.time() - start), cpu_seconds(a.p.pid)])
        print(f"MEASURE drawn-on.{name}.first-frame: {time.time() - start:.1f} s, the app's processor time "
              f"{cpu_seconds(a.p.pid)} s, {cpus} processors; [s, processor s] {steps[::5]}", flush=True)
        a.wait_sockets()
        a.inspect.idle(5)
        # The reading is taken at each build: more builds, after the window has settled. Each
        # appearance change is a whole new frame; the readings in between say what drew each.
        seen = []
        for dark in (True, False, True):
            a.inspect.call("appearance", dark=dark)
            a.inspect.idle(5)
            seen.append((a.inspect.call("window").get("drawnOn") or {}).get("on"))
        print(f"REPORT drawn-on.{name}.after-each-change: {seen}", flush=True)
        drawn = dict(a.inspect.call("window").get("drawnOn") or {}, drivers=drivers(a.p.pid), loader=loader_kb(a.p.pid))
        lines = [line.strip() for line in open(a.err_path) if "kit: the window is drawn on:" in line]
        return drawn, lines
    finally:
        a.stop()


def main():
    import json
    print("REPORT drawn-on.environment: " + json.dumps(environment()), flush=True)
    try:
        drawn, lines = read("gpu", 60)
    except RuntimeError as e:
        drawn, lines = {"error": str(e)}, []
    check("drawn-on.gpu", drawn.get("on") in ("gpu", "gpu-software") and bool(drawn.get("gpu"))
          and any(f"drawn on: {drawn.get('on')}" in line for line in lines), {"drawnOn": drawn, "log": lines[-3:]})
    drawn, lines = read("cpu", 61)
    check("drawn-on.cpu", drawn.get("on") == "cpu" and any("drawn on: cpu" in line for line in lines),
          {"drawnOn": drawn, "log": lines[-3:]})
    # The shipped setting, which no app of ours overrides: what an app meets by itself. A report
    # for now (T042): which windows go to the GPU on a software adapter, and whether they keep
    # presenting there.
    for bundle, n in (("edgeFade.mjs", 62), ("app.mjs", 63)):
        try:
            drawn, lines = read("shipped", n, os.path.join(HERE, "app", "dist", bundle), f"shipped.{bundle}")
            print(f"REPORT drawn-on.shipped.{bundle}: " + str({"drawnOn": drawn, "log": lines[-3:]}), flush=True)
            if bundle == "app.mjs" and glob.glob("/dev/dri/renderD*"):
                print("UNJUDGED drawn-on.no-card: this machine has a graphics card", flush=True)
            elif bundle == "app.mjs":
                loaded = [name for name in drawn["drivers"] if not name.startswith("libvulkan.so")]
                check("drawn-on.no-card", drawn.get("on") == "cpu" and not loaded, drawn)
        except Exception as e:  # noqa: BLE001
            print(f"REPORT drawn-on.shipped.{bundle}: {e!r}", flush=True)
    sys.exit(len(failures))


if __name__ == "__main__":
    main()
