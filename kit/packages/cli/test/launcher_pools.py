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

`turns-refused` starts it with a kernel that refuses the call, by a seccomp filter that answers
sched_setattr with EPERM and then ENOSYS (this script as `refuse ERRNO PROOF COMMAND...`): the two
threads have the slice they had without the call, the app draws and answers a press, and its output
is that of the same app without the filter.

Linux, in the headless session (tests/lib/session.sh), after behaviour.sh has built the test app.
  python3 launcher_pools.py"""
import ctypes, errno, json, os, re, shutil, subprocess, sys, time

HERE = os.path.dirname(os.path.abspath(__file__))
KIT = os.path.abspath(os.path.join(HERE, "..", "..", ".."))
ROOT = os.path.dirname(KIT)
sys.path.insert(0, os.path.join(KIT, "tests", "lib"))
from kitapp import Inspect, NODE, PAINTER_ENV, RUN, inspect_path  # noqa: E402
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


class Filter(ctypes.Structure):
    _fields_ = [("code", ctypes.c_uint16), ("jt", ctypes.c_uint8), ("jf", ctypes.c_uint8), ("k", ctypes.c_uint32)]


class Program(ctypes.Structure):
    _fields_ = [("len", ctypes.c_uint16), ("filter", ctypes.POINTER(Filter))]


def refuse(number, proof, command):
    """Becomes `command` under a filter that answers sched_setattr with the errno `number`, as a
    kernel that refuses the call does. Every program started from here has the filter too. What a
    call of this process's own then gets is written to `proof`, and nothing to its output."""
    libc, set_nr = ctypes.CDLL(None, use_errno=True), SCHED_CALLS[os.uname().machine][0]
    # Classic BPF: load the call's number; if it is sched_setattr's, answer the errno, else allow.
    filters = (Filter * 4)((0x20, 0, 0, 0), (0x15, 0, 1, set_nr), (0x06, 0, 0, 0x00050000 | number), (0x06, 0, 0, 0x7FFF0000))
    # no_new_privs first, without which only root may set a filter.
    if libc.prctl(38, 1, 0, 0, 0) != 0 or libc.prctl(22, 2, ctypes.byref(Program(4, filters)), 0, 0) != 0:
        raise OSError(ctypes.get_errno(), "the filter was not set")
    # A call that the kernel would take: this thread as it is.
    a = SchedAttr(size=ctypes.sizeof(SchedAttr), nice=scheduled(0)[1])
    answer = libc.syscall(set_nr, 0, ctypes.byref(a), 0)
    with open(proof, "w") as f:
        f.write(str(ctypes.get_errno() if answer else 0))
    os.execvp(command[0], command)


def refused(name, command):
    """The app started with the call refused, beside the same start without the filter."""
    default = scheduled(0)[0]

    def one(tag, number):
        run, proof = f"{name}-{tag}", os.path.join(WORK, f"{name}-{tag}.proof")
        sock, mark = inspect_path(os.path.join(WORK, "inspect.sock")), os.path.join(WORK, f"{run}.json.pressed")

        def press(_, pid, said):
            Inspect(sock).act("press")
            end = time.monotonic() + 5
            while not os.path.exists(mark) and time.monotonic() < end:
                time.sleep(0.02)
            return {"drawing": scheduled(pid)[0], "javascript": scheduled(said["thread"])[0], "pressed": os.path.exists(mark)}

        wrap = [sys.executable, os.path.abspath(__file__), "refuse", str(number), proof] if number else []
        if os.path.exists(sock):
            os.remove(sock)
        seen = started(run, [*wrap, *command], then=press, extra={"KIT_INSPECT": sock})
        # Times, process ids and the like differ from one start to the next.
        with open(os.path.join(WORK, f"{run}.err"), errors="replace") as f:
            seen["output"] = sorted(re.sub(r"\d+", "N", line) for line in f.read().splitlines())
        if number:
            with open(proof) as f:
                seen["refused"] = int(f.read())
        return seen

    plain = one("plain", 0)
    good, all_seen = True, {"default_slice": default, "plain_output": plain["output"]}
    for number in (errno.EPERM, errno.ENOSYS):
        tag = errno.errorcode[number]
        seen = one(tag, number)
        then = seen.get("then")
        good = good and seen["refused"] == number and then == {"drawing": default, "javascript": default, "pressed": True} \
            and seen["output"] == plain["output"]
        all_seen[tag] = {"refused": seen["refused"], "app": then, "stderr": seen.get("stderr"),
                         "output": "the same" if seen["output"] == plain["output"] else seen["output"]}
    check(f"launcher-pools.{name}.turns-refused", good, all_seen)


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


def started(name, command, limit=None, then=None, extra=None):
    out, err_path = os.path.join(WORK, f"{name}.json"), os.path.join(WORK, f"{name}.err")
    env = dict(os.environ, POOLS_OUT=out, **PAINTER_ENV["cpu"])
    for k in ("MALLOC_ARENA_MAX", "KIT_INSPECT"):
        env.pop(k, None)
    env.update(extra or {})
    if limit:
        env["MALLOC_ARENA_MAX"] = limit
    with open(err_path, "w") as err:
        p = subprocess.Popen([*command, "--size", "400x300"], env=env, stdout=err, stderr=err, start_new_session=True)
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
            got = then(name, p.pid, said) if then else None
            return {"said": {k: said[k] for k in ("program", "app")}, **({"then": got} if got else {}), **read(p.pid)}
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
        if name == "image":
            refused(name, command)
        seen = started(f"{name}-kept", command, limit="5")
        check(f"launcher-pools.{name}.kept", seen["said"] == none and seen["limit"] == ["5"] and seen["pools"] > POOLS, seen)


if sys.argv[1:2] == ["refuse"]:
    refuse(int(sys.argv[2]), sys.argv[3], sys.argv[4:])
main()
shutil.rmtree(WORK, ignore_errors=True)
sys.exit(len(failures))
