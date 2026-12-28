#!/usr/bin/env python3
"""DL6 to DL8 (task T1662), the part that runs inside the machine, as root: the
web engine as an extension of its own, shared by the apps with a web view
(os/docs/web-engine-delivery.md). It stands on os/tests/app-delivery-guest.py,
which is on the same disk, with the source, the keys and the user that it
makes.

    web-delivery-guest.py setup REPO PUBLISH   before the user's sign-in
    web-delivery-guest.py install USER         DL6
    web-delivery-guest.py draws USER           DL7: the app open, its page drawn
    web-delivery-guest.py crash USER           DL7: the page's process crashes
    web-delivery-guest.py replace USER         DL8: another engine, the app open
    web-delivery-guest.py after USER           DL8: the next start, what is left
    web-delivery-guest.py sizes USER...        each account's disk, written down

/run/apprepo/web is the repository of os/elements/delivery/web-test-repo.bst:
the engine's extension, which holds a Chromium that is not our build (so the
publisher refuses it without its flag), and the TEST app with a web view. The
last line of each call is JSON, as the base script's.
"""
import importlib.util
import json
import os
import platform
import re
import shlex
import sys
import threading
import time
import traceback

spec = importlib.util.spec_from_file_location("app_delivery", "/run/apprepo/app-delivery-guest.py")
base = importlib.util.module_from_spec(spec)
spec.loader.exec_module(base)

WEB = "/run/apprepo/web"
APP = "com.rougeos.TestWeb"
ENGINE = "com.rougeos.Platform.Web"
UNIT = "web-delivery-app"
checks, note, sh = base.checks, base.note, base.sh


def refs(repo):
    return sh(f"ostree --repo={repo} refs", check=True)[1].split()


def setup(repo, tool):
    base.setup(repo, tool)
    work = base.WORK
    sh(f"cp -a {WEB} {work}/web", check=True)
    web = f"{work}/web"
    engine = next(r for r in refs(web) if r.startswith(f"runtime/{ENGINE}/"))
    app = next(r for r in refs(web) if r.startswith(f"app/{APP}/"))
    keys = f"--key {base.key('a')} --one-key"

    def refused(built, words):
        """The publisher refuses BUILT with these words, and adds nothing."""
        before = sorted(refs(base.STATE))
        args = keys + "".join(f" --release {r.split('/')[1]}={base.RELEASE}" for r in refs(built) if r.startswith("app/"))
        rc, out = sh(f"{work}/app-publish sign {built} {base.STATE} {args}")
        note(f"publishing {built}: rc {rc}", out)
        return rc != 0 and words in out and sorted(refs(base.STATE)) == before

    checks["the engine as it is, a ready-made Chromium, is refused without the flag for tests"] = refused(web, "ready-made files")
    alone = f"{work}/web-app-alone"
    sh(f"ostree --repo={alone} init --mode=archive && ostree --repo={alone} pull-local {web} {app}", check=True)
    checks["an app with a web view is refused when no repository holds its engine"] = refused(alone, "names runtime/" + ENGINE)
    note("the web engine and its app, published for the test", base.publish(web, "a", extra="--allow-ready-made"))
    checks["and with the flag both are published"] = {engine, app} <= set(refs(base.STATE))


def install(user):
    u = base.User(user)
    note("the unit's result at sign-in", u.settle())

    def listed():
        return u("flatpak list --user --columns=ref,origin")[1]

    def got(cmd):
        rc, out = u(f"flatpak install --user -y --noninteractive {base.NAME} {cmd}", timeout=900)
        note(f"install {cmd} (rc {rc})", out)
        return rc == 0

    ok = got(base.APP)
    without = listed()
    note("installed, the app without a web view", without)
    checks["an app without a web view brings no web engine"] = ok and ENGINE not in without
    ok = got(APP)
    with_web = listed()
    note("installed, the app with one", with_web)
    branch = next(r.split("/")[3] for r in refs(base.STATE) if r.startswith(f"runtime/{ENGINE}/"))
    checks["the app with one brings the engine, in the branch of the interface's number"] = (
        ok and branch.startswith("1-") and bool(re.search(rf"^{re.escape(ENGINE)}/[^/]+/{re.escape(branch)}\s+{base.NAME}$", with_web, re.M)))
    seen = u(f"flatpak run --user --command=/app/lib/kit/bin/node {APP} -e "
             "'const fs=require(\"fs\");console.log(fs.existsSync(\"/app/lib/web-engine/kit-web-engine\"),"
             "fs.existsSync(\"/app/lib/web-engine/lib/web-engine/.ref\"))' 2>&1")[1]
    note("what the app sees where the engine is mounted", seen)
    checks["and it sees the engine's program where the framework looks, with the lock file"] = seen.split()[-2:] == ["true", "true"]


def pids(pattern):
    return [int(p) for p in sh(f"pgrep -f -- '{pattern}'")[1].split()]


def page_processes():
    """The processes the engine's zygote forked: the pages' own among them. A
    forked one keeps its zygote's command line, so only its parent tells."""
    rows = [l.split(None, 2) for l in sh("ps -eo pid=,ppid=,args=")[1].splitlines()]
    zygotes = {r[0] for r in rows if len(r) == 3 and "/app/lib/web-engine/kit-web-engine" in r[2]
               and "--type=zygote" in r[2] and "--no-zygote-sandbox" not in r[2]}
    zygotes -= {r[0] for r in rows if r[1] in zygotes}
    return [int(r[0]) for r in rows if r[1] in zygotes]


def shown(u):
    """Whether the app's window has a size: one that never drew has none."""
    return any(w[0] == APP and w[1] > 0 for w in u.windows("width") or [])


def inside():
    """The open app's root folder as the machine reaches it, or None."""
    _, out = sh("for p in $(pgrep -f -- /app/); do [ -e /proc/$p/root/.flatpak-info ] && "
                f"grep -q '^name={APP}$' /proc/$p/root/.flatpak-info && {{ echo /proc/$p/root; break; }}; done")
    return out or None


# /app/bin/start is `kit-run /app/lib/app`. The line it writes first shows where
# the app's standard error goes, which the engine inherits.
KEPT = """p=/app/lib/kit/bin/kit-run; s=$(<$p); t=${s/ KIT_WEB_ENGINE_ERRORS KIT_WEB_FLAGS / }
if [ "$t" = "$s" ]; then echo "DL7: kit-run does not name the variable" >&2; else echo "DL7: the engine's errors are kept" >&2; fi
BASH_ARGV0=$p; eval "$t" """


def kept():
    """Whether what the engine writes arrives: its standard error beside the
    app's own, and the line that the start wrote there."""
    mains = pids("^/app/lib/web-engine/kit-web-engine$")
    where = [f"{what} {p}: {sh(f'readlink /proc/{p}/fd/2')[1]}" for what, ps in
             (("the app", pids("kit-react.mjs start --app /app/lib/app")), ("the engine", mains)) for p in ps[:2]]
    for p in pids("kit-react.mjs start --app /app/lib/app")[:1]:
        set_ = sh(f"tr '\\0' '\\n' < /proc/{p}/environ | grep ^KIT_WEB_")[1]
        where.append(f"the app was started with: {set_}")
    line = sh("journalctl -b -o short-monotonic --no-pager _TRANSPORT=stdout | grep 'DL7: ' | tail -2")[1]
    note("where standard error goes", "\n".join(where + [line]))


def start(u):
    """The app, opened as a launcher does, and what it has said of its page."""
    u("find ~/apps ~/.var -name web.json -delete 2>/dev/null; true")
    # What the engine writes before it ends is wanted (T2435). The app's own start
    # script unsets the variable that keeps it, so it is run here with that one
    # name taken out of its list, and the rest as it stands.
    u.direct("systemd-run", "--user", "--quiet", "--collect", "--expand-environment=no", f"--unit={UNIT}", "--",
             "flatpak", "run", "--user", "--env=KIT_WEB_ENGINE_ERRORS=1", "--env=KIT_WEB_FLAGS=--enable-logging=stderr",
             "--command=bash", APP, "-c", KEPT,
             "kit-run", "/app/lib/app")
    said = {}
    for _ in range(90):
        _, out = u(f"find ~/apps/{APP} ~/.var/app/{APP} -name web.json -exec cat {{}} + 2>/dev/null")
        try:
            said = json.loads(out)
        except ValueError:
            pass
        if said.get("title") == "web page drawn" and "firstFrameMs" in said:
            break
        time.sleep(1)
    note("what the app says of its page", said)
    note("its journal", u.direct("journalctl", "--user", "-u", UNIT, "-o", "cat", "--no-pager", "-n", "30")[1])
    kept()
    if "firstFrameMs" not in said:
        diagnose(u)
    return said


def diagnose(u):
    """What nobody sees from outside when no page came."""
    note("open sandboxes", u("flatpak ps --columns=application,pid,child-pid 2>&1")[1])
    note("processes of the app's and the engine's", sh("ps -eo pid,stat,etimes,args | grep -E '/app/|flatpak|bwrap|type=' | grep -v grep | cut -c1-200")[1])
    note("its unit", u.direct("systemctl", "--user", "status", UNIT, "--no-pager", "-n", "0")[1])
    note("the system's log", sh("journalctl -b -o cat --no-pager | grep -iE 'segfault|trap |dumped core|kit-web|libcef|TestWeb|oom|denied' | tail -20")[1])
    listed = ("for f in /app/lib/web-engine/kit-web-engine /app/lib/web-engine/libcef.so; do echo \"== $f\"; "
              "ld=/lib64/ld-linux-x86-64.so.2; [ -e $ld ] || ld=/lib/ld-linux-aarch64.so.1; $ld --list $f 2>&1 | while read -r l; do case $l in *'not found'*|*rror*) echo $l ;; esac; done; done")
    note("libraries the engine lacks in the sandbox", u(f"flatpak run --user --command=bash {APP} -c {shlex.quote(listed)} 2>&1")[1])
    note("the engine started by hand", u(f"timeout 20 flatpak run --user --command=/app/lib/web-engine/kit-web-engine {APP} 2>&1; echo rc=$?")[1])
    u(f"flatpak kill {APP}; true")
    note("the app run in the foreground", u(f"timeout 40 flatpak run --user --env=KIT_WEB_DEBUG=1 {APP} 2>&1 | tail -30; echo rc=$?")[1])
    u(f"flatpak kill {APP}; true")


def stop(u):
    u(f"flatpak kill {APP}")
    u.direct("systemctl", "--user", "stop", UNIT)
    for _ in range(30):
        if not inside():
            break
        time.sleep(1)


TRACE = "/sys/kernel/tracing/instances/dl7"


def put(path, text):
    """A setting of the kernel's tracing; what it refuses is said, not fatal."""
    try:
        with open(path, "w") as f:
            f.write(text)
    except OSError as e:
        note(f"the kernel refuses {path}", str(e))


def trace_start():
    """Who sends a signal that ends a process, and with what code a process
    ends itself: what no log says of a page that only went away."""
    try:
        os.makedirs(TRACE, exist_ok=True)
    except OSError as e:
        return note("no tracing", str(e))
    put(f"{TRACE}/trace_clock", "mono")
    put(f"{TRACE}/buffer_size_kb", "2048")
    put(f"{TRACE}/options/record-tgid", "1")
    put(f"{TRACE}/events/signal/signal_generate/filter",
        "||".join(f"sig=={n}" for n in (1, 2, 3, 4, 5, 6, 7, 8, 9, 11, 15, 31)))
    put(f"{TRACE}/events/signal/signal_generate/enable", "1")
    exit_group = {"x86_64": 231, "aarch64": 94}[platform.machine()]
    dups = {"x86_64": (33, 292), "aarch64": (24,)}[platform.machine()]
    put(f"{TRACE}/events/raw_syscalls/sys_enter/filter", "||".join(f"id=={n}" for n in (exit_group, *dups)))
    put(f"{TRACE}/events/raw_syscalls/sys_enter/enable", "1")
    # A line in the kernel's log for each fault that ends a process.
    put("/proc/sys/kernel/print-fatal-signals", "1")


def meminfo():
    with open("/proc/meminfo") as f:
        kb = {l.split(":")[0]: int(l.split()[1]) for l in f}
    return f"{kb['MemAvailable'] // 1024} MB available, {kb['SwapFree'] // 1024} of {kb['SwapTotal'] // 1024} MB swap free"


def threads(pid):
    """The names of a process's threads: they tell a page's from a spare one."""
    names = set()
    try:
        for t in os.listdir(f"/proc/{pid}/task"):
            with open(f"/proc/{pid}/task/{t}/comm") as f:
                names.add(f.read().strip())
    except OSError:
        pass
    return ",".join(sorted(names))[:300]


class Watch:
    """A look each second at the page processes and the memory."""

    def __init__(self):
        self.began, self.rows, self.seen, self.gone = time.monotonic(), [], {}, set()
        self.over = threading.Event()
        self.thread = threading.Thread(target=self.run, daemon=True)
        self.thread.start()

    def look(self):
        at = f"{time.monotonic() - self.began:6.1f}s"
        now = page_processes()
        for p in now:
            first = self.seen.get(p, {}).get("first", at)
            self.seen[p] = {"first": first, "last": at, "threads": threads(p)}
        self.gone |= set(self.seen) - set(now)
        engine = len(pids("^/app/lib/web-engine/kit-web-engine"))
        self.rows.append((at, now, engine, meminfo()))

    def run(self):
        while not self.over.wait(1):
            try:
                self.look()
            except Exception as e:  # noqa: BLE001
                self.rows.append(("", [], 0, f"the look failed: {e}"))

    def end(self):
        self.over.set()
        self.thread.join(30)
        self.look()

    def tell(self):
        """The looks at which something changed, the first and the last."""
        rows = [r for i, r in enumerate(self.rows)
                if i in (0, len(self.rows) - 1) or r[1:3] != self.rows[i - 1][1:3]]
        note(f"the page processes, a look each second from {self.began:.1f}s after the start of the machine",
             "\n".join(f"{at} pages {now} engine's processes {engine}; {mem}" for at, now, engine, mem in rows[-40:]))
        note("each of them, first and last seen",
             "\n".join(f"{p}: {v['first']} to {v['last']}: {v['threads']}" for p, v in self.seen.items()))


def long(title, text):
    """A note that is not cut to its last lines: it goes in pieces."""
    pieces, piece = [], ""
    for line in str(text).splitlines():
        if piece and len(piece) + len(line) > 1700:
            pieces.append(piece)
            piece = ""
        piece += line[:400] + "\n"
    pieces.append(piece)
    for i, piece in enumerate(pieces[:6]):
        note(f"{title} ({i + 1} of {len(pieces)})", piece)


# Every dump of the engine's programs, its helpers' own among them: who, the
# switches that say which program, the crashing thread's frames, and the lines
# in its memory that say why. Text alone leaves the machine, never a dump.
DUMPS = """
import json, mmap, os, re, subprocess

def out(*cmd):
    return subprocess.run(cmd, capture_output=True, text=True, timeout=200).stdout

try:
    dumps = json.loads(out("coredumpctl", "list", "--json=short", "--no-pager", "kit-web-engine"))
except ValueError:
    dumps = []
words = (rb"FATAL:|:ERROR:[a-z]|Check failed|NOTREACHED|panicked at|double free|corrupted double|"
         rb"Assertion |malloc\\(\\)|free\\(\\)|realloc\\(\\)")
told = [f"{len(dumps)} dumps: " + ", ".join(f"{d['pid']} signal {d['sig']}" for d in dumps)]
for d in dumps[:6]:
    info = out("coredumpctl", "info", "--no-pager", str(d["pid"])).splitlines()
    said = [l.strip() for l in info if re.match(r" *(PID|Signal|Timestamp):", l)]
    said += [" ".join(re.findall(r"--(?:type|use-gl|use-angle|disable-gpu)[^ ]*", l)) for l in info if "Command Line:" in l]
    at = next((i for i, l in enumerate(info) if "Stack trace of thread" in l), len(info))
    for l in info[at + 1:at + 31]:
        if not l.strip().startswith("#"):
            break
        said.append(l.strip()[:200])
    core = "/var/tmp/dl7.core"
    subprocess.run(["coredumpctl", "dump", str(d["pid"]), "-o", core], capture_output=True, timeout=200)
    if not os.path.exists(core) or not os.path.getsize(core):
        said.append("no dump to read")
    else:
        with open(core, "rb") as f, mmap.mmap(f.fileno(), 0, prot=mmap.PROT_READ) as m:
            found = []
            for hit in re.finditer(words, m):
                a = hit.start()
                line = re.search(rb"[ -~]*$", m[max(0, a - 200):a]).group() + re.match(rb"[ -~]*", m[a:a + 300]).group()
                if line not in found:
                    found.append(line)
                if len(found) == 30:
                    break
        said += [l.decode() for l in found] or ["no line that says why"]
    if os.path.exists(core):
        os.unlink(core)
    told.append("\\n".join(said))
print(json.dumps(told))
"""


def around():
    """What the app's sandbox and its limits are, to set beside a machine on
    which the engine runs well."""
    app = next(iter(pids("kit-react.mjs start --app /app/lib/app")), None)
    if not app:
        return note("the app's surroundings", "the app is gone")
    root = f"/proc/{app}/root"
    cg = sh(f"cut -d: -f3 /proc/{app}/cgroup")[1]
    long("the app's surroundings", sh(
        f"echo 'devices:' $(ls {root}/dev {root}/dev/dri); df -h {root}/dev/shm | tail -1; "
        f"echo 'Mesa:' $(ls {root}/usr/lib*/libgallium* {root}/usr/lib/*/libgallium* /usr/lib*/libgallium* 2>/dev/null); "
        f"grep -E 'processes|open files|address space|locked' /proc/{app}/limits; grep -E 'Seccomp|NoNewPrivs' /proc/{app}/status; "
        f"d=/sys/fs/cgroup{cg}; while [ \"$d\" != /sys/fs/cgroup ]; do echo \"$d pids.max=$(cat $d/pids.max) memory.max=$(cat $d/memory.max) memory.high=$(cat $d/memory.high)\"; d=$(dirname $d); done; "
        "nproc; grep -E 'MemTotal|SwapTotal' /proc/meminfo; cat /proc/sys/vm/max_map_count")[1])


def what_ended(u, seen):
    """What the machine says of an engine's process that went away by itself.
    Nothing here touches the app: its window is still to be looked at."""
    note("memory now", f"{meminfo()}\n{sh('cat /proc/pressure/memory')[1]}")
    _, out = sh(f"cat {TRACE}/trace")
    # "comm-tid (tgid) [cpu] flags time: event"
    want = {str(p) for p in seen}
    lines = [l for l in out.splitlines() if not l.startswith("#")
             and ("sig=" in l or "kit-web" in l or any(f"({p})" in l.replace(" ", "") for p in want))
             # A dup is kept only when it is onto standard error.
             and not re.search(r"NR (33|292|24) \([0-9a-f]+, (?!2,)", l)]
    long("signals sent and processes that ended themselves (kernel's trace, seconds since the start)",
         "\n".join(l.strip()[:220] for l in lines[-40:]))
    rc, out = sh(f"python3 -I -c {shlex.quote(DUMPS)}", timeout=900)
    try:
        told = json.loads(out.splitlines()[-1])
    except (ValueError, IndexError):
        told = [f"the dumps could not be read (rc {rc}): {out[-1500:]}"]
    for i, text in enumerate(told):
        long(f"the engine's dumps, {i} of {len(told) - 1}", text)
    around()
    long("the journal and the kernel's log just before the first dump",
         sh("journalctl -b -o short-monotonic --no-pager | grep -v '^ ' | grep -m1 -B30 -A3 -E 'dumped core|systemd-coredump|fatal signal' | cut -c1-240")[1])
    long("what the app and the engine wrote",
         sh("journalctl -b -o short-monotonic --no-pager _TRANSPORT=stdout 2>&1 | grep -v -e '^ ' -e ' systemd' | tail -30 | cut -c1-300; "
            "journalctl -b -o short-monotonic --no-pager | grep -E ' kit: |FATAL|panicked|double free|corrupted|Check failed' | tail -15 | cut -c1-240")[1])
    note("the app's unit", u.direct("journalctl", "--user", "-u", UNIT, "-o", "short-monotonic", "--no-pager", "-n", "60")[1])
    note("processes of the app's and the engine's now", sh("ps -eo pid,ppid,stat,etimes,args | grep -E '/app/|flatpak|bwrap|type=' | grep -v grep | cut -c1-200")[1])


# More than one, on a branch only and by hand: the page opened and closed so
# many times, a fresh engine each time, until one ends by itself (T2435).
TRIES = 40


def draws(user):
    u = base.User(user)
    # The development session's own apps lie over a window that opens under them.
    u("systemctl --user stop 'app-com.rougeos.Demo@*.service' 'app-com.rougeos.Tasks@*.service'")
    trace_start()
    began = time.monotonic()
    for n in range(1, TRIES + 1):
        mark = len(base.evidence)
        watch = Watch()
        said = start(u)
        # The last one, or the one that ends by itself, stays open for what follows.
        if n == TRIES or time.monotonic() - began > 360:
            break
        time.sleep(4)
        ended = sh("coredumpctl list --no-pager 2>/dev/null | grep -c kit-web-engine")[1] != "0"
        if ended or "firstFrameMs" not in said or not page_processes() or not pids("^/app/lib/web-engine/kit-web-engine$"):
            break
        watch.over.set()
        stop(u)
        del base.evidence[mark:]
    note("starts of the page", f"{n}, in {time.monotonic() - began:.0f} s; all but the last stayed up for 4 s after the first frame")
    note("the windows", u.windows("title", "focused", "in_sight", "width", "height"))
    note("the processes", sh("ps -eo pid,ppid,stat,args | grep -E 'web-engine|kit|type=' | grep -v grep | cut -c1-220")[1])
    checks["the app's page is drawn and reports its title"] = said.get("title") == "web page drawn" and "firstFrameMs" in said
    # With a graphics driver that runs on the processor the first picture of a
    # window takes a while (under half a minute in the run that measured it).
    for _ in range(90):
        if shown(u):
            break
        time.sleep(1)
    time.sleep(3)
    checks["its window is shown"] = shown(u)
    running = bool(page_processes())
    checks["the engine runs, with a process for the page, from the extension"] = running
    watch.end()
    watch.tell()
    if not running or watch.gone:
        note("page processes that went away by themselves", sorted(watch.gone))
        what_ended(u, watch.seen)


def crash(user):
    """The page's process killed; the app is left open, for the screen to be read."""
    u = base.User(user)
    before = inside()
    renderers = page_processes()
    if not renderers:
        what_ended(u, [])
    for p in renderers:
        sh(f"kill -SEGV {p}")
    time.sleep(8)
    note("the page's processes, before and after", f"{renderers} -> {page_processes()}")
    checks["the page's process crashed"] = bool(renderers) and not set(renderers) & set(page_processes())
    checks["and the app stays, with its window"] = before is not None and inside() is not None and shown(u)


def program(root):
    return sh(f"sha256sum {root}/app/lib/web-engine/kit-web-engine | cut -c1-64")[1]


def sizes(*users):
    for name in users:
        u = base.User(name)
        note(f"disk of {name} in MB: the installation, the engine's checkouts, what waits to be removed",
             u(f'cd "$FLATPAK_USER_DIR" && du -sm . && du -sm runtime/{ENGINE}; du -sm .removed 2>/dev/null')[1])


def removed(u):
    return u('ls -A "$FLATPAK_USER_DIR/.removed" 2>/dev/null')[1].split()


def replace(user):
    """Another engine in the same branch: its program and its files are others."""
    u = base.User(user)
    work = base.WORK
    stop(u)  # DL7's, still open
    said = start(u)
    root = inside()
    old = program(root) if root else ""
    app = u.installed(APP)
    ref = next(r for r in refs(f"{work}/web") if r.startswith(f"runtime/{ENGINE}/"))
    d, built = f"{work}/engine-2", f"{work}/built-engine-2"
    # Bytes after the end of the program: another file, which still runs.
    sh(f"ostree --repo={work}/web checkout -U {ref} {d} && cp --remove-destination $(readlink -f {d}/files/kit-web-engine) {d}/program && "
       f"echo another build >> {d}/program && chmod 755 {d}/program && mv {d}/program {d}/files/kit-web-engine && echo 2 > {d}/files/build-2 && "
       f"flatpak build-export --disable-sandbox --no-update-summary --runtime --files=files --timestamp=2012-12-12T12:12:12Z {built} {d} {ref.split('/')[-1]}",
       timeout=1800, check=True)
    note("the other engine, published", base.publish(built, "a", extra="--allow-ready-made"))
    rc, out = u(f"flatpak update --user -y --noninteractive {ENGINE}", timeout=900)
    note(f"the engine updated, the app open (rc {rc})", out)
    new = sh(f"ostree --repo={base.STATE} cat {ref} /files/kit-web-engine | sha256sum | cut -c1-64")[1]
    checks["the other engine is installed with the app open"] = rc == 0 and new != old and u.installed(ENGINE) == base.published(ref)
    checks["no app was rebuilt or replaced"] = u.installed(APP) == app
    now = inside()
    checks["the open app still has its old files"] = bool(now) and bool(old) and program(now) == old and sh(f"test -s {now}/app/lib/web-engine/libcef.so")[0] == 0
    checks["and it can see that a newer engine is there (.updated)"] = bool(now) and sh(f"test -e {now}/app/lib/web-engine/.updated")[0] == 0
    note("what waits to be removed, the app open", removed(u))
    sizes(user)
    open(f"{work}/engines.json", "w").write(json.dumps({"old": old, "new": new}))
    stop(u)


def after(user):
    u = base.User(user)
    engines = json.load(open(f"{base.WORK}/engines.json"))
    said = start(u)
    root = inside()
    checks["the next start has the new engine"] = bool(root) and program(root) == engines["new"]
    checks["which draws the page"] = said.get("title") == "web page drawn" and "firstFrameMs" in said
    stop(u)
    # The old checkout goes with the next operation after the app closed.
    rc, out = u(f"flatpak install --user -y --noninteractive --reinstall {base.NAME} {base.APP}", timeout=900)
    note(f"the next operation (rc {rc}); what waits to be removed after it", f"{out}\n{removed(u)}")
    checks["after the next operation the old checkout is gone"] = rc == 0 and not removed(u)
    sizes(user)


if __name__ == "__main__":
    # Standard input is the machine's console, on which the test talks to it:
    # nothing run from here may read it.
    os.dup2(os.open(os.devnull, os.O_RDONLY), 0)
    try:
        {"setup": setup, "install": install, "draws": draws, "crash": crash, "replace": replace, "after": after,
         "sizes": sizes}[sys.argv[1]](*sys.argv[2:])
    except Exception:  # noqa: BLE001
        checks[f"{sys.argv[1]} ran to its end"] = False
        note("stopped", traceback.format_exc())
    print(json.dumps({"checks": base.checks, "evidence": "\n".join(base.evidence)}))
