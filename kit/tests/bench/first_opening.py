#!/usr/bin/env python3
"""T1046, a measurement (not a check): what each part of the desktop and the lock compile at their first
use and what it costs, with the kept programs removed (cold) and then left (kept). Run from kit/ with the
shell and lock bundles built. ROUNDS rounds, cold and kept in turn."""
import glob, importlib.util, json, os, shutil, signal, statistics, subprocess, sys, tempfile, time

KIT = os.getcwd()
def load(name, path):
    spec = importlib.util.spec_from_file_location(name, path)
    mod = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(mod)
    return mod

sys.path.insert(0, os.path.join(KIT, "tests", "lib"))
import desktop as fixture  # noqa: E402
from compositor import ask, wait_for  # noqa: E402
from kitapp import find  # noqa: E402
from sway import window  # noqa: E402
lock = load("lock_check", os.path.join(KIT, "../desktop/apps/lock/test/lock.py"))
TICK = os.sysconf("SC_CLK_TCK")
ROUNDS = int(os.environ.get("ROUNDS", "3"))


def pid_of(bundle):
    for p in filter(str.isdigit, os.listdir("/proc")):
        try:
            args = open(f"/proc/{p}/cmdline").read().split("\0")
        except OSError:
            continue
        if bundle in args and any(a.endswith("cli.mjs") for a in args):
            return int(p)


def cpu_ms(pid):
    """Of the whole program, threads that have ended among them."""
    fields = open(f"/proc/{pid}/stat").read().rsplit(") ", 1)[1].split()
    return (int(fields[11]) + int(fields[12])) * 1000 // TICK


def memory(pid):
    said = dict(l.split(":", 1) for l in open(f"/proc/{pid}/status"))
    return {k: int(said[k].split()[0]) // 1024 for k in ("VmRSS", "RssAnon")}


def kept(cache):
    out = {}
    for folder, _, files in os.walk(cache):
        for f in files:
            path = os.path.join(folder, f)
            try:
                if f != "index" and f != "marker":
                    out[path] = os.path.getsize(path)
            except OSError:
                pass
    return out


def grew(before, after):
    new = [p for p in after if before.get(p) != after[p]]
    return {"driver": sum("mesa" in p for p in new), "renderer": sum("rune" in p for p in new), "kb": sum(after[p] for p in new) // 1024}


def act(picture, pid, cache, do, quiet=0.7, limit=20):
    """`do`, then until neither the picture nor what is kept has changed for `quiet` seconds. The times of the
    first and the last change of the picture from `do`, the processor time, and what was compiled."""
    before, files, used = picture(), kept(cache), cpu_ms(pid)
    began = time.monotonic()
    do()
    first = last = None
    shot, have, still_since = before, files, began
    while (now := time.monotonic()) - began < limit:
        new, files_now = picture(), kept(cache)
        if new != shot or files_now != have:
            if new != shot:
                first = first or round((now - began) * 1000)
                last = round((now - began) * 1000)
            shot, have, still_since = new, files_now, now
        elif now - still_since > quiet and (first or now - began > 3):
            break
        time.sleep(0.01)
    return {"first_ms": first, "last_ms": last, "cpu_ms": cpu_ms(pid) - used, **grew(files, have)}


def desktop(cache):
    env = {"XDG_CACHE_HOME": cache}
    began = time.monotonic()
    d = fixture.Desktop(fixture.BUNDLE, env, compositor_env=env)
    said, opened = {}, []
    try:
        at = {}
        while len(at) < 2 and time.monotonic() - began < 60:
            there = {"bar": any(s.get("label") == "menu-bar" and "shown" in (s.get("states") or []) for s in d.tree().get("children") or []), "panel": d.now()["ready"]}
            for what in there:
                if there[what]:
                    at.setdefault(what, round((time.monotonic() - began) * 1000))
            time.sleep(0.005)
        time.sleep(8)
        pid = pid_of(fixture.BUNDLE)
        said["start"] = {"bar_ms": at.get("bar"), "panel_ms": at.get("panel"), "cpu_ms": cpu_ms(pid), **grew({}, kept(cache)), **memory(pid)}

        def click(id):
            node = d.node(id)
            if not node:
                raise RuntimeError(f"no {id}")
            x, y, w, h = node["bounds"]
            ask(d.ctl, {"cmd": "test_click", "x": round(x + w / 2), "y": round(y + h / 2)})

        def step(name, do, **more):
            try:
                said[name] = act(d.picture, pid, cache, do, **more)
            except Exception as e:
                said[name] = {"error": f"{type(e).__name__}: {e}"[:300]}

        step("launcher-open", d.chord)
        step("launcher-first-letter", lambda: d.type("s"))
        step("launcher-close", d.chord)
        step("column-open", lambda: click("menu-bar-clock"))
        step("column-close", lambda: click("menu-bar-clock"))
        step("system-menu-open", lambda: click("menu-bar-system"))
        step("system-menu-close", lambda: d.key(fixture.ESC))
        try:
            opened += [window(d.ours), window(d.ours)]
        except Exception as e:
            said["windows"] = {"error": f"{type(e).__name__}: {e}"[:300]}
        time.sleep(3)

        def switch():
            d.key(fixture.LOGO, "press")
            d.key(fixture.TAB)

        step("switcher-open", switch)
        step("switcher-close", lambda: d.key(fixture.LOGO, "release"))
        step("volume-pill", lambda: d.key(115), quiet=2.5)

        def dock():
            node = find(d.tree(), "dock")
            said["dock-nodes"] = sorted({n for n in ids(d.tree()) if n.startswith("dock")})[:6]

        def ids(node):
            yield str(node.get("id", ""))
            for child in node.get("children") or []:
                yield from ids(child)

        dock()
        said["end"] = {**memory(pid), **grew({}, kept(cache)), "cpu_ms": cpu_ms(pid)}
    finally:
        for w in opened:
            w.stop()
        d.stop("first-opening")
    return said


def locked(cache):
    work = tempfile.mkdtemp(prefix="kit-lock-", dir="/tmp")
    folder, credentials, keyboard = (os.path.join(work, n) for n in ("shell.d", "credentials", "keyboard"))
    for made in (folder, credentials, keyboard):
        os.makedirs(made)
    bundle = os.path.join(lock.APP, "dist", "app.mjs")
    upower = lock.UPower()
    upower.start()
    with open(os.path.join(folder, "lock.shell"), "w") as f:
        f.write(f"command = /usr/bin/env XDG_CACHE_HOME={cache} DBUS_SYSTEM_BUS_ADDRESS={upower.address} KIT_INSPECT={work}/inspect {shutil.which('node')} {lock.CLI} start --app {lock.APP} --bundle {bundle}\nlock = yes\n")
    with open(os.path.join(work, "desktop.py"), "w") as f:
        f.write(lock.DESKTOP)
    with open(os.path.join(folder, "desktop.shell"), "w") as f:
        f.write(f"command = {sys.executable} {work}/desktop.py\nfeed = yes\nends = yes\nkeys = system\n")
    accounts = lock.Accounts(os.path.join(work, "accounts"))
    uses = lock.FakeUses(work)
    networks = lock.Networks(os.path.join(work, "networks"))
    env = dict(os.environ, XDG_RUNTIME_DIR=work, XDG_CACHE_HOME=cache, ROUGE_COMPOSITOR_TEST_INPUT="1", CREDENTIALS_DIRECTORY=credentials,
               ROUGE_COMPOSITOR_TEST_CHECK=os.path.join(work, "accounts"), ROUGE_SHORTCUT_KEY_FOLDER=keyboard, KIT_LANG="en")
    env.pop("WAYLAND_DISPLAY", None)
    env.pop("NOTIFY_SOCKET", None)
    ctl = os.path.join(work, "lock.control")
    log = open(os.path.join(work, "compositor.log"), "w")
    began = time.monotonic()
    comp = subprocess.Popen([lock.COMPOSITOR, "--headless", "--size", "1200x800", "--scale", "1", "--renderer", "pixman", "--socket", "lock", "--control",
                             "--shell-folders", folder, "--wallpaper", "none", "--start", "locked"], cwd=KIT, env=env, stdout=log, stderr=subprocess.STDOUT)
    said = {}
    try:
        program = lambda: ask(ctl, {"cmd": "lock_state"})["program"]
        answered = lambda: (lambda p: p["runs"] and p["told"] and p["drawn"] == p["told"])(program())
        if not wait_for(lambda: os.path.exists(ctl), 15) or not wait_for(answered, 40):
            return {"error": open(os.path.join(work, "compositor.log"), errors="replace").read()[-1500:]}
        drawn_ms = round((time.monotonic() - began) * 1000)
        time.sleep(5)
        pid = pid_of(bundle)
        said["lock-start"] = {"drawn_ms": drawn_ms, "cpu_ms": cpu_ms(pid), **grew({}, kept(cache)), **memory(pid)}
        picture = lambda: ask(ctl, {"cmd": "picture"})["png"]
        key = lambda code: ask(ctl, {"cmd": "test_key", "code": code})
        said["lock-first-letter"] = act(picture, pid, cache, lambda: key(lock.KEYS["s"]))
        said["lock-volume-pill"] = act(picture, pid, cache, lambda: key(lock.VOLUME_UP), quiet=2.5)
        said["lock-end"] = {**memory(pid), **grew({}, kept(cache))}
    finally:
        comp.send_signal(signal.SIGTERM)
        try:
            comp.wait(10)
        except subprocess.TimeoutExpired:
            comp.kill()
        log.close()
        uses.stop()
        upower.close()
    return said


rows = {"cold": [], "kept": []}
for i in range(ROUNDS):
    for part, run in (("desktop", desktop), ("lock", locked)):
        cache = tempfile.mkdtemp(prefix=f"first-{part}-", dir="/tmp")
        for mode in ("cold", "kept"):
            try:
                got = run(cache)
            except Exception as e:
                got = {"error": f"{type(e).__name__}: {e}"[:600]}
            rows[mode].append((part, got))
            print("ROUND", i, part, mode, json.dumps(got), flush=True)
        if i == 0:
            print("FOLDERS", part, sorted({os.path.relpath(os.path.dirname(p), cache).rsplit("/", 1)[0] for p in kept(cache)})[:12], flush=True)
        shutil.rmtree(cache)

names = []
for part, got in rows["cold"]:
    names += [n for n in got if n not in names and isinstance(got[n], dict)]
print("\nMEDIANS step | figure | cold | kept")
good = 0
for name in names:
    for figure in ("bar_ms", "panel_ms", "drawn_ms", "first_ms", "last_ms", "cpu_ms", "driver", "renderer", "kb", "VmRSS", "RssAnon"):
        values = []
        for mode in ("cold", "kept"):
            v = [got[name][figure] for _, got in rows[mode] if name in got and got[name].get(figure) is not None]
            values.append(statistics.median(v) if v else None)
        if values != [None, None]:
            good += 1
            print(f"MEDIAN {name} | {figure} | {values[0]} | {values[1]}")
sys.exit(0 if good > 20 else 1)
