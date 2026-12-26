#!/usr/bin/env python3
"""The limit on the C library's memory pools, by the two scripts that start an installed app
(`launcher-pools`; T522, docs/environment.md).

The library keeps a pool of memory for each thread that asks, which cost an app 34 to 42 MB on
arm64. It reads its limit as Node starts, so os/files/kit-launcher/kit-react (the image) and
os/files/delivery/kit-run (inside a Flatpak) set it, and the launcher takes it from the app's
environment. Each script is run as it is, over a folder laid out as where it is installed; of the
image's, only its three paths under /usr are written anew. For each:
- `limited`: the app's window is up, the process was started with a limit of 2 and holds at most
  one pool beside the first (15 or 16 without the limit), and no more private memory than PRIVATE_KB;
- `not-handed-on`: neither the app nor a program it starts has the variable;
- `kept`: a limit someone has set stays, as more pools than one show, and is not handed on either.

The same start of the image's script also shows which of the app's threads asks the kernel for short
turns (T1578, docs/threads.md), by the kernel's own values: `turns-drawing` and `turns-javascript`
have a slice of 0.5 ms, `turns-threads` no other thread has it, `turns-program` nor the program the
app left running, and `turns-nice` all of them have the nice value the app was started with. A kernel
before 6.12 has no slice to set: UNJUDGED.

Linux, in the headless session (tests/lib/session.sh), after behaviour.sh has built the test app.
  python3 launcher_pools.py"""
import ctypes, errno, json, os, re, shutil, subprocess, sys, time

HERE = os.path.dirname(os.path.abspath(__file__))
KIT = os.path.abspath(os.path.join(HERE, "..", "..", ".."))
ROOT = os.path.dirname(KIT)
sys.path.insert(0, os.path.join(KIT, "tests", "lib"))
from kitapp import NODE, PAINTER_ENV, RUN  # noqa: E402
from checks import check, failures, not_judged  # noqa: E402

BUILT = os.path.join(KIT, "packages", "components", "test", "app", "dist")
ADDON = os.path.join(KIT, "target", "addon", "kit_node_host.node")
FONTS = os.path.join(KIT, "fonts", "files")
WORK = os.path.join(RUN, "launcher-pools")
# The launcher as one file, as os/elements/kit/launcher.bst makes it.
LONE_BUILD = ["packages/cli/node/cli.mjs", "--bundle", "--platform=node", "--format=esm", "--target=es2023",
              "--external:./build.mjs", "--log-level=warning"]
START_S = 20
# Each pool but the first begins at a multiple of this, with the address of its own books, which lie
# right behind that word. Other memory that only happens to begin there has something else in it: counted
# by the address alone, a limit of 2 read as 3 pools once, and one of 5 as 5 (run 51491335384).
POOL_BYTES = 64 << 20
BOOKS_WITHIN = 256
POOLS = 1
TURN_NS = 500_000
# sched_setattr and sched_getattr, which Python does not have.
SCHED_CALLS = {"x86_64": (314, 315), "aarch64": (274, 275)}
# 33 to 35 MB in the first runs. Without the limit: 60 to 62 on arm64, and on x86_64 no more than this,
# where only the count tells (runs 51433767368 and 51433776686).
PRIVATE_KB = 48 * 1024


def installed():
    """The framework and the app laid out as they are installed, and the command of each script."""
    for d in ("framework/bin", "framework/kit/fonts", "framework/share/autocorrect", "apps/pools/dist"):
        os.makedirs(os.path.join(WORK, d))
    framework, app = os.path.join(WORK, "framework"), os.path.join(WORK, "apps", "pools")
    kit = os.path.join(framework, "kit")
    esbuild = os.path.join(ROOT, "node_modules", ".bin", "esbuild")
    subprocess.run([esbuild, *LONE_BUILD, f"--outfile={kit}/kit-react.mjs"], cwd=KIT, check=True, timeout=60)
    os.symlink(ADDON, os.path.join(kit, "kit_node_host.node"))
    os.symlink(shutil.which(NODE), os.path.join(framework, "bin", "node"))
    for font in os.listdir(FONTS):
        os.symlink(os.path.join(FONTS, font), os.path.join(kit, "fonts", font))
    shutil.copy(os.path.join(BUILT, "pools.mjs"), os.path.join(app, "dist", "app.mjs"))
    with open(os.path.join(app, "package.json"), "w") as f:
        json.dump({"name": "pools", "private": True, "kit": {"name": "Pools"}}, f)

    run = os.path.join(framework, "bin", "kit-run")
    shutil.copy(os.path.join(ROOT, "os", "files", "delivery", "kit-run"), run)
    react = os.path.join(framework, "bin", "kit-react")
    text = open(os.path.join(ROOT, "os", "files", "kit-launcher", "kit-react")).read()
    for was, now in (("\nKIT=/usr/lib/rouge/kit\n", f"\nKIT={kit}\n"), ("\nAPPS=/usr/lib/rouge/apps\n", f"\nAPPS={WORK}/apps\n"),
                     ("\nexec /usr/bin/node ", f"\nexec {framework}/bin/node ")):
        if text.count(was) != 1:
            raise RuntimeError(f"the image's kit-react has not one line {was.strip()!r}")
        text = text.replace(was, now)
    with open(react, "w") as f:
        f.write(text)
    return {"image": ["bash", react, "start", "--app", app], "flatpak": ["bash", run, app]}


class SchedAttr(ctypes.Structure):
    _fields_ = [("size", ctypes.c_uint32), ("policy", ctypes.c_uint32), ("flags", ctypes.c_uint64),
                ("nice", ctypes.c_int32), ("priority", ctypes.c_uint32), ("runtime", ctypes.c_uint64),
                ("deadline", ctypes.c_uint64), ("period", ctypes.c_uint64)]


def scheduled(tid):
    """A thread's time slice in nanoseconds and its nice value, as the kernel has them."""
    libc, a = ctypes.CDLL(None, use_errno=True), SchedAttr()
    if libc.syscall(SCHED_CALLS[os.uname().machine][1], tid, ctypes.byref(a), ctypes.sizeof(a), 0) != 0:
        raise OSError(ctypes.get_errno(), f"sched_getattr {tid}")
    return [a.runtime, a.nice]


def has_turns():
    """Whether this kernel has a slice to set: asked for this thread, read back, and given up again (0)."""
    libc, set_nr = ctypes.CDLL(None, use_errno=True), SCHED_CALLS[os.uname().machine][0]
    a = SchedAttr(size=ctypes.sizeof(SchedAttr), nice=scheduled(0)[1], runtime=TURN_NS)
    took = libc.syscall(set_nr, 0, ctypes.byref(a), 0) == 0 and scheduled(0)[0] == TURN_NS
    a.runtime = 0
    libc.syscall(set_nr, 0, ctypes.byref(a), 0)
    return took


def turns(name, pid, said):
    """Which threads of the running app have short turns. In the default model its drawing thread is
    the process's first, and its code runs in another."""
    if not has_turns():
        not_judged(f"launcher-pools.{name}.turns", "this kernel has no time slice to set", os.uname().release)
        return
    threads = {}
    for tid in map(int, os.listdir(f"/proc/{pid}/task")):
        with open(f"/proc/{pid}/task/{tid}/comm") as f:
            threads[tid] = [f.read().strip(), *scheduled(tid)]
    drawing, code = threads.pop(pid), threads.pop(said["thread"], None)
    program, nice = scheduled(said["sleeper"]), scheduled(0)[1]
    check(f"launcher-pools.{name}.turns-drawing", drawing[1] == TURN_NS, drawing)
    check(f"launcher-pools.{name}.turns-javascript", code is not None and code[1] == TURN_NS, code)
    check(f"launcher-pools.{name}.turns-threads", bool(threads) and all(t[1] != TURN_NS for t in threads.values()),
          list(threads.values()))
    check(f"launcher-pools.{name}.turns-program", program[0] != TURN_NS, program)
    every = [t[1:] for t in (drawing, code, *threads.values()) if t] + [program]
    check(f"launcher-pools.{name}.turns-nice", all(n == nice for _, n in every), {"started_with": nice, "slice_and_nice": every})


def read(pid):
    """What the process was started with, and what it holds."""
    given = [v.split(b"=", 1)[1].decode() for v in open(f"/proc/{pid}/environ", "rb").read().split(b"\0") if v.startswith(b"MALLOC_ARENA_MAX=")]
    private = pools = 0
    with open(f"/proc/{pid}/mem", "rb", buffering=0) as memory:
        for line in open(f"/proc/{pid}/smaps"):
            m = re.match(r"([0-9a-f]+)-[0-9a-f]+ (\S+) \S+ \S+ (\d+)\s*(.*)", line)
            if m and int(m[1], 16) % POOL_BYTES == 0 and m[2] == "rw-p" and m[3] == "0" and not m[4]:
                begin = int(m[1], 16)
                memory.seek(begin)
                try:
                    pools += 0 < int.from_bytes(memory.read(8), "little") - begin < BOOKS_WITHIN
                except OSError as e:
                    # Given back since its line was read: no pool any more.
                    if e.errno != errno.EIO:
                        raise
            elif line.startswith("Private_Dirty:"):
                private += int(line.split()[1])
    return {"limit": given, "pools": pools, "private_kb": private}


def started(name, command, limit=None, then=None):
    out, err_path = os.path.join(WORK, f"{name}.json"), os.path.join(WORK, f"{name}.err")
    env = dict(os.environ, POOLS_OUT=out, **PAINTER_ENV["cpu"])
    for k in ("MALLOC_ARENA_MAX", "KIT_INSPECT"):
        env.pop(k, None)
    if limit:
        env["MALLOC_ARENA_MAX"] = limit
    with open(err_path, "w") as err:
        p = subprocess.Popen([*command, "--size", "400x300"], env=env, stdout=subprocess.DEVNULL, stderr=err, start_new_session=True)
        try:
            end = time.monotonic() + START_S
            text = ""
            while time.monotonic() < end and p.poll() is None and not (os.path.exists(out) and '"event":"first-frame"' in text):
                time.sleep(0.02)
                text = open(err_path, errors="replace").read()
            # Its threads have all asked for memory by then.
            time.sleep(1)
            if p.poll() is not None or not os.path.exists(out):
                return {"said": None, "stderr": text[-600:]}
            said = json.load(open(out))
            if then:
                then(name, p.pid, said)
            return {"said": {k: said[k] for k in ("program", "app")}, **read(p.pid)}
        finally:
            if p.poll() is None:
                os.killpg(p.pid, 9)
            p.wait()


def main():
    shutil.rmtree(WORK, ignore_errors=True)
    os.makedirs(WORK)
    # The kernel counts a module that is not on the disk yet as the process's own memory (T486).
    subprocess.run(["sync", os.path.realpath(ADDON)], check=True)
    none = {"program": "none", "app": "none"}
    for name, command in installed().items():
        # One script shows the slices: they are the native module's, whichever script starts it.
        seen = started(name, command, then=turns if name == "image" else None)
        check(f"launcher-pools.{name}.limited", seen["said"] is not None and seen["limit"] == ["2"] and seen["pools"] <= POOLS
              and seen["private_kb"] <= PRIVATE_KB, {**seen, "pools_bound": POOLS, "private_kb_bound": PRIVATE_KB})
        check(f"launcher-pools.{name}.not-handed-on", seen["said"] == none, seen)
        seen = started(f"{name}-kept", command, limit="5")
        check(f"launcher-pools.{name}.kept", seen["said"] == none and seen["limit"] == ["5"] and seen["pools"] > POOLS, seen)


main()
shutil.rmtree(WORK, ignore_errors=True)
sys.exit(len(failures))
