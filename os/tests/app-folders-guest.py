#!/usr/bin/env python3
"""Guest side of G8's part on the folders of an app of the image (T756;
os/docs/apps.md, "The folders of an app"): ~/apps/<id>/data, cache and tmp,
which the launcher (os/files/kit-launcher/kit-react) makes and names to the app.

Runs as root inside the image, and prints one line of JSON: {"checks": {name:
true or false}, "seen": {name: what was read}}.

    app-folders-guest.py launcher USER [HOME]   the launcher alone, as USER, in
                                                a home made for this, with a
                                                program in node's place that
                                                says what it was started with
    app-folders-guest.py session USER           the apps of USER's session

HOME (on btrfs, USER's to write) is for a trial outside the image.
"""
import json
import os
import pwd
import signal
import stat
import subprocess
import sys
import tempfile
import time

LAUNCHER = "/usr/bin/kit-react"
APPS = "/usr/lib/rouge/apps"
FILES, DEMO = "com.rougeos.Files", "com.rougeos.Demo"
OPENER = "/usr/libexec/rouge-dev/rouge-dev-app"
UNIT = f"app-{FILES}.service"
SUBVOLUME = 256          # the inode number of a btrfs subvolume's own folder

checks, seen = {}, {}


def sh(cmd, timeout=60, **k):
    p = subprocess.run(cmd, shell=isinstance(cmd, str), capture_output=True, text=True, timeout=timeout, **k)
    return p.returncode, (p.stdout + p.stderr).strip()


def as_user(p, *cmd, env=None):
    """The command line that runs `cmd` as the user, with `env` alone."""
    return ["setpriv", f"--reuid={p.pw_uid}", f"--regid={p.pw_gid}", "--init-groups", "--", "env", "-i",
            *(f"{k}={v}" for k, v in (env or {}).items()), *cmd]


def folder(path):
    """(inode, mode, owner), or None for what is not a folder, a link among it."""
    try:
        st = os.lstat(path)
    except OSError:
        return None
    return (st.st_ino, oct(st.st_mode & 0o7777), st.st_uid) if stat.S_ISDIR(st.st_mode) else None


def own(env, uid):
    """What the framework's appFolders() makes of an environment
    (kit/packages/system/src/appFolders.ts), and TMPDIR."""
    def one(name, path, app):
        parent = os.path.dirname(path or "")
        if not app or not path or os.path.normpath(path) != path or os.path.basename(path) != name or os.path.basename(parent) != app:
            return None
        return path if all((folder(x) or (0, 0, -1))[2] == uid for x in (parent, path)) else None
    app = env.get("KIT_APP_ID")
    return {"data": one("data", env.get("XDG_DATA_HOME"), app), "cache": one("cache", env.get("XDG_CACHE_HOME"), app),
            "tmp": env.get("TMPDIR")}


def put(path, text):
    with open(path, "w") as f:
        f.write(text)


def get(path):
    try:
        with open(path) as f:
            return f.read()
    except OSError:
        return None


# --- the launcher alone -------------------------------------------------------

NAMED = ("XDG_DATA_HOME", "XDG_CACHE_HOME", "XDG_CONFIG_HOME", "XDG_STATE_HOME", "HOST_XDG_DATA_HOME", "HOST_XDG_CACHE_HOME",
         "XDG_DATA_DIRS", "TMPDIR")


def brief(r):
    return {**{k: r[k] for k in ("rc", "err", "own")}, "env": {k: r["env"].get(k) for k in NAMED}}


NODE = """#!/bin/bash
printf 'arg=%s\\0' "$@"; exec /usr/bin/env -0
"""


class Trial:
    def __init__(self, user, home):
        self.p = pwd.getpwnam(user)
        self.uid = self.p.pw_uid
        self.home = home or f"{self.p.pw_dir}/user/.app-folders-test"
        self.apps = f"{self.home}/apps"
        self.session = {
            "PATH": "/usr/bin:/bin", "HOME": self.home, "LANG": "C.UTF-8",
            "XDG_DATA_HOME": f"{self.home}/config/xdg/data", "XDG_CONFIG_HOME": f"{self.home}/config/xdg/config",
            "XDG_STATE_HOME": f"{self.home}/config/xdg/state", "XDG_CACHE_HOME": f"{self.home}/config/cache",
            "XDG_DATA_DIRS": f"{self.home}/config/flatpak/exports/share:/usr/local/share:/usr/share",
            "TMPDIR": "/run/the-units-own"}

    def user(self, script, *args):
        env = {"PATH": "/usr/bin:/usr/sbin:/bin", "HOME": self.home}
        rc, out = sh(as_user(self.p, "bash", "-c", f"umask 077; {script}", "sh", *args, env=env))
        if rc:
            raise RuntimeError(f"{script[:120]}: rc {rc}: {out[-300:]}")
        return out

    def fresh(self):
        self.user(f"rm -rf '{self.home}' && mkdir -p '{self.home}' && btrfs subvolume create '{self.apps}' && chmod 700 '{self.apps}'")

    def command(self, app, env):
        return as_user(self.p, LAUNCHER, "start", "--app", f"{APPS}/{app}", "--windowless", env=env)

    def read(self, p, out, err, app):
        words = [w for w in out.decode(errors="replace").split("\0") if w]
        env = dict(w.partition("=")[::2] for w in words if not w.startswith("arg="))
        # As launch.mjs does, from the app's declaration.
        with open(f"{APPS}/{app}/package.json") as f:
            env["KIT_APP_ID"] = json.load(f)["kit"]["id"]
        return {"rc": p.returncode, "args": [w[4:] for w in words if w.startswith("arg=")], "env": env,
                "err": err.decode(errors="replace").strip(), "own": own(env, self.uid)}

    def start(self, app="files", drop=(), **env):
        e = {k: v for k, v in {**self.session, **env}.items() if k not in drop}
        p = subprocess.run(self.command(app, e), capture_output=True, timeout=60)
        return self.read(p, p.stdout, p.stderr, app)

    def all_there(self, r, app):
        """The whole of what an app is given, all three folders there."""
        at, e, s = f"{self.apps}/{app}", r["env"], self.session
        return (r["rc"] == 0 and r["err"] == "" and r["own"] == {"data": f"{at}/data", "cache": f"{at}/cache", "tmp": f"{at}/tmp"}
                and all((folder(f"{at}/{x}") or ("", "", ""))[1:] == ("0o700", self.uid) for x in ("", "data", "cache", "tmp"))
                and folder(f"{at}/cache")[0] == folder(f"{at}/tmp")[0] == SUBVOLUME != folder(f"{at}/data")[0]
                and sorted(os.listdir(at)) == ["cache", "data", "tmp"]
                and e.get("HOST_XDG_DATA_HOME") == s["XDG_DATA_HOME"] and e.get("HOST_XDG_CACHE_HOME") == s["XDG_CACHE_HOME"]
                and e.get("XDG_DATA_DIRS") == f"{s['XDG_DATA_HOME']}:{s['XDG_DATA_DIRS']}"
                and all(e.get(k) == s[k] for k in ("XDG_CONFIG_HOME", "XDG_STATE_HOME", "HOME", "LANG"))
                and not any(k in e for k in ("HOST_XDG_CONFIG_HOME", "HOST_XDG_STATE_HOME")))

    def given(self, r, *names):
        """The app starts, is given the folders of `names` alone, and the
        session's values for the rest; and the start says why."""
        at, s = f"{self.apps}/{FILES}", self.session
        want = {"data": f"{at}/data" if "data" in names else None, "cache": f"{at}/cache" if "cache" in names else None,
                "tmp": f"{at}/tmp" if "tmp" in names else s["TMPDIR"]}
        return (r["rc"] == 0 and r["own"] == want and "kit-react: " in r["err"]
                and ("data" in names or r["env"].get("XDG_DATA_HOME") == s["XDG_DATA_HOME"])
                and ("cache" in names or r["env"].get("XDG_CACHE_HOME") == s["XDG_CACHE_HOME"])
                and r["env"].get("HOST_XDG_DATA_HOME") == s["XDG_DATA_HOME"])


def a_piece():
    """A piece of the desktop's shell: an app of ours with no app-id."""
    return next(x for x in sorted(os.listdir(APPS)) if not os.path.exists(f"{APPS}/{x}/app-id"))


def t_first_start(t):
    a, b = t.start("files"), t.start("demo")
    bar = a_piece()
    c = t.start(bar)
    seen["first start"] = [brief(x) for x in (a, b, c)]
    checks["two apps, each with its own data, cache and tmp, named to it"] = t.all_there(a, FILES) and t.all_there(b, DEMO)
    # Node's own option, then the framework's program, then the app's words.
    checks["an app starts without the debugger's signal"] = all(x["args"][:1] == ["--disable-sigusr1"] for x in (a, b, c))
    checks["the app's words reach it as they were given"] = a["args"][2:] == ["start", "--app", f"{APPS}/files", "--windowless"]
    checks["a piece of the desktop starts as before, with the session's values and no folder"] = (
        c["rc"] == 0 and all(c["env"].get(k) == v for k, v in t.session.items()) and "HOST_XDG_DATA_HOME" not in c["env"]
        and sorted(os.listdir(t.apps)) == sorted([DEMO, FILES]))


def t_second_start(t):
    t.start()
    at = f"{t.apps}/{FILES}"
    t.user("echo kept > $1/cache/c; echo kept > $1/data/d; chmod 750 $1/data", at)
    before = [folder(f"{at}/{x}") for x in ("data", "cache", "tmp")] + [os.stat(f"{at}/cache").st_dev]
    r = t.start()
    after = [folder(f"{at}/{x}") for x in ("data", "cache", "tmp")] + [os.stat(f"{at}/cache").st_dev]
    seen["second start"] = [before, after, r["err"]]
    checks["a second start finds the first one's cache, and changes nothing"] = (
        before == after and r["err"] == "" and r["own"]["cache"] == f"{at}/cache" and get(f"{at}/cache/c") == get(f"{at}/data/d") == "kept\n")


def t_at_once(t):
    ps = [subprocess.Popen(t.command("files", t.session), stdout=subprocess.PIPE, stderr=subprocess.PIPE) for _ in range(20)]
    rs = [t.read(p, *p.communicate(timeout=60), "files") for p in ps]
    seen["at once"] = [r["err"] for r in rs if r["err"]][:3]
    checks["twenty first starts at the same moment"] = all(t.all_there(r, FILES) for r in rs)


def t_snapshot(t):
    t.start()
    at = f"{t.apps}/{FILES}"
    t.user("echo x > $1/cache/c; echo x > $1/tmp/t; echo kept > $1/data/d", at)
    t.user("btrfs subvolume snapshot $1/apps $1/snap", t.home)
    held = sh(f"cd {t.home}/snap && find . -type f; stat -c '%n %i' {FILES}/cache {FILES}/tmp")[1].splitlines()
    checks["a snapshot of ~/apps keeps data, and leaves cache and tmp out"] = (
        held == [f"./{FILES}/data/d", f"{FILES}/cache 2", f"{FILES}/tmp 2"])
    # The snapshot in the place of ~/apps, as a restore leaves it.
    t.user("mv $1/apps $1/old && mv $1/snap $1/apps", t.home)
    r = t.start()
    seen["snapshot"] = [held, r["err"], r["own"]]
    checks["a start in a restored ~/apps: data kept, an empty cache that takes files"] = (
        t.all_there(r, FILES) and get(f"{at}/data/d") == "kept\n" and os.listdir(f"{at}/cache") == []
        and t.user("echo x > $1/cache/c && echo x > $1/tmp/t && echo wrote", at) == "wrote")


def t_plain(t):
    at = f"{t.apps}/{FILES}"
    t.user("mkdir -p $1/data $1/cache/deep $1/tmp; chmod 750 $1/data; echo kept > $1/data/d; echo old > $1/cache/deep/c", at)
    before = folder(f"{at}/data")
    r = t.start()
    seen["plain"] = [r["err"], r["own"], sorted(os.listdir(at))]
    checks["plain folders of cache and tmp become subvolumes, and data is not touched"] = (
        r["rc"] == 0 and r["err"] == "" and folder(f"{at}/cache")[0] == folder(f"{at}/tmp")[0] == SUBVOLUME
        and r["own"] == {x: f"{at}/{x}" for x in ("data", "cache", "tmp")} and os.listdir(f"{at}/cache") == []
        and folder(f"{at}/data") == before and get(f"{at}/data/d") == "kept\n" and sorted(os.listdir(at)) == ["cache", "data", "tmp"])


def t_cut_off(t):
    """What a start leaves that was killed between its steps."""
    at = f"{t.apps}/{FILES}"
    t.user("mkdir -p $1/cache; btrfs subvolume create $1/.cache.new; echo old > $1/.cache.new/c; btrfs subvolume create $1/.tmp.new", at)
    a = t.start()
    # Cut off at the end, with the old folder not deleted yet.
    t.user("echo kept > $1/cache/c; mkdir $1/.cache.new; echo old > $1/.cache.new/c", at)
    b = t.start()
    seen["cut off"] = [a["err"], b["err"], sorted(os.listdir(at))]
    checks["a start that was cut off is made good by the next"] = (
        t.all_there(a, FILES) and t.all_there(b, FILES) and get(f"{at}/cache/c") == "kept\n")


def t_no_subvolume(t):
    """btrfs refuses: nothing is deleted, and the app goes without a cache."""
    at = f"{t.apps}/{FILES}"
    btrfs = os.path.realpath(sh("command -v btrfs", env={"PATH": "/usr/bin:/usr/sbin"})[1])
    t.user("mkdir -p $1/data", at)
    sh(["mount", "--bind", "/usr/bin/false", btrfs])
    try:
        a = t.start()
        absent = not os.path.lexists(f"{at}/cache")
        t.user("mkdir $1/cache && echo old > $1/cache/c", at)
        b = t.start()
    finally:
        sh(["umount", btrfs])
    seen["no subvolume"] = [a["err"], a["own"], b["err"], b["own"], sorted(os.listdir(at))]
    checks["no subvolume to be had: no cache folder, data as ever, and it is said"] = t.given(a, "data") and absent
    checks["no subvolume to be had: a plain cache is left as it is, and not named"] = t.given(b, "data") and get(f"{at}/cache/c") == "old\n"


def t_links(t):
    at, away = f"{t.apps}/{FILES}", f"{t.home}/away"
    ok, notes = [], []
    for name, rest in (("data", ("cache", "tmp")), ("cache", ("data", "tmp")), ("tmp", ("data", "cache"))):
        t.user("rm -rf $1 $2; mkdir -p $1 $2; echo theirs > $2/f; ln -s $2 $1/$3", at, away, name)
        r = t.start()
        ok.append(t.given(r, *rest) and os.readlink(f"{at}/{name}") == away and os.listdir(away) == ["f"])
        notes.append([name, r["err"], r["own"]])
    t.user("rm -rf $1 $2; mkdir $2; echo theirs > $2/f; ln -s $2 $1", at, away)
    r = t.start()
    ok.append(t.given(r) and os.readlink(at) == away and os.listdir(away) == ["f"])
    notes.append(["the app's folder", r["err"], r["own"]])
    t.user("rm -rf $1 $2; mkdir -p $2; mv $3 $3.real; ln -s $2 $3", at, away, t.apps)
    r = t.start()
    ok.append(t.given(r) and os.listdir(away) == [])
    notes.append(["~/apps", r["err"], r["own"]])
    seen["links"] = [ok, notes]
    checks["no link is followed, nor taken away: the app starts without that folder"] = all(ok)


def t_no_place(t):
    t.user("rm -rf $1", t.apps)
    a = t.start()
    t.user("mkdir $1 && chmod 500 $1", t.apps)
    b = t.start()
    t.user("chmod 700 $1 && echo x > $1/$2", t.apps, FILES)
    c = t.start()
    seen["no place"] = [[r["err"], r["own"]] for r in (a, b, c)]
    checks["no ~/apps, one that takes nothing, a file in the app's place: the app starts all the same"] = t.given(a) and t.given(b) and t.given(c)


def t_from_an_app(t):
    """The demo started by Files, with nothing given back on the way."""
    a = t.start("files")
    env = {k: v for k, v in a["env"].items() if k not in ("KIT_APP_ID", "_", "SHLVL", "PWD")}
    p = subprocess.run(t.command("demo", env), capture_output=True, timeout=60)
    b = t.read(p, p.stdout, p.stderr, "demo")
    seen["from an app"] = brief(b)
    checks["an app started by another one of ours gets its own folders, and the session's values are the session's"] = t.all_there(b, DEMO)


def t_bare_session(t):
    r = t.start(drop=("XDG_DATA_HOME", "XDG_CACHE_HOME", "XDG_DATA_DIRS", "TMPDIR"), KIT_APP_ID="com.rougeos.Other")
    e, at = r["env"], f"{t.apps}/{FILES}"
    seen["bare session"] = brief(r)
    checks["a session that names none of its folders: said empty, and the usual ones searched"] = (
        r["own"] == {x: f"{at}/{x}" for x in ("data", "cache", "tmp")} and e.get("HOST_XDG_DATA_HOME") == e.get("HOST_XDG_CACHE_HOME") == ""
        and e.get("XDG_DATA_DIRS") == f"{t.home}/.local/share:/usr/local/share:/usr/share")
    checks["the id is the image's, whatever the environment says"] = os.listdir(t.apps) == [FILES]


def t_fonts(t):
    """A font the person added is found with the app's variables."""
    font = next((os.path.join(d, f) for d, _, fs in os.walk("/usr/share/fonts") for f in fs if f.endswith((".ttf", ".otf"))), None)
    t.user("mkdir -p $1/fonts && cp $2 $1/fonts/the-persons-own.${2##*.}", t.session["XDG_DATA_HOME"], font)
    env = {k: v for k, v in t.start()["env"].items() if k != "_"}
    with_it = sh(as_user(t.p, "fc-list", ":", "file", env=env))[1]
    without = sh(as_user(t.p, "fc-list", ":", "file", env={**env, "XDG_DATA_DIRS": "/usr/share"}))[1]
    seen["fonts"] = [len(with_it.splitlines()), len(without.splitlines())]
    checks["a font the person added is found, by the session's data folder in XDG_DATA_DIRS"] = (
        "the-persons-own" in with_it and "the-persons-own" not in without)


def t_time(t):
    """Milliseconds of a start up to node's place, with all folders there, and
    of one with none to look at; taking turns. Recorded, not judged. No limit
    on a start here: with one, Python looks for its end only now and then, and
    each start that takes 8 to 15 ms reads as 15.5 (base run 51465745011)."""
    bar = a_piece()
    t.start()
    ms = {"files": [], bar: []}
    for _ in range(40):
        for app, got in ms.items():
            t0 = time.monotonic()
            subprocess.run(t.command(app, t.session), stdout=subprocess.DEVNULL)
            got.append((time.monotonic() - t0) * 1000)
    seen["ms"] = {a: {"least": round(min(x), 2), "median": round(sorted(x)[len(x) // 2], 2)} for a, x in ms.items()}


def launcher(user, home=None):
    # Everything mounted from here on is this process's alone.
    sh(["mount", "--make-rprivate", "/"])
    work = "/run/app-folders"
    os.makedirs(work, exist_ok=True)
    sh(["mount", "-t", "tmpfs", "-o", "mode=755", "app-folders", work])
    put(f"{work}/node", NODE)
    os.chmod(f"{work}/node", 0o755)
    rc, out = sh(["mount", "--bind", f"{work}/node", "/usr/bin/node"])
    if rc:
        raise RuntimeError(out)
    t = Trial(user, home)
    try:
        for f in (t_first_start, t_second_start, t_at_once, t_snapshot, t_plain, t_cut_off, t_no_subvolume, t_links, t_no_place,
                  t_from_an_app, t_bare_session, t_fonts, t_time):
            try:
                t.fresh()
                f(t)
            except Exception as e:  # noqa: BLE001
                checks[f.__name__] = False
                seen[f.__name__] = f"{type(e).__name__}: {e}"
    finally:
        t.user(f"chmod -R u+rwX '{t.home}'; rm -rf '{t.home}'")


# --- the apps of the session ---------------------------------------------------

# The framework's opener, called as an app's code calls it (kit/packages/apps).
OPEN = """import { createRequire } from "node:module";
const host = createRequire(import.meta.url)(process.env.KIT_ADDON);
if (!host.openFiles) { console.log(JSON.stringify({ kind: "this module cannot open files" })); process.exit(0); }
console.log(JSON.stringify(await host.openFiles([Buffer.from(process.argv[2])], undefined, new host.OpenRequest(1))));
process.exit(0);
"""
# A program the person chose for folders, whose default on the system is Files:
# what it was started with, and what a sandboxed app that it starts is told.
HANDLER = """#!/bin/bash
flatpak run --command=bash com.rougeos.test.Wayland -c 'echo "$HOST_XDG_DATA_HOME $HOST_XDG_CACHE_HOME"' > "$0.sandboxed" 2>&1
printf 'given=%s\\0' "$1" > "$0.part"; /usr/bin/env -0 >> "$0.part"; mv "$0.part" "$0.said"
"""


def environ(pid):
    with open(f"/proc/{pid}/environ", "rb") as f:
        return dict(w.partition("=")[::2] for w in f.read().decode(errors="replace").split("\0") if w)


def until(f, seconds=30):
    end = time.time() + seconds
    while time.time() < end:
        got = f()
        if got:
            return got
        time.sleep(0.3)
    return None


class Session:
    def __init__(self, user):
        self.p = pwd.getpwnam(user)
        self.home, self.uid = self.p.pw_dir, self.p.pw_uid
        rt = f"/run/user/{self.uid}"
        self.bare = {"PATH": "/usr/bin:/bin", "HOME": self.home, "XDG_RUNTIME_DIR": rt, "DBUS_SESSION_BUS_ADDRESS": f"unix:path={rt}/bus"}
        # The session's variables, as a terminal has them.
        self.env = {**dict(x.partition("=")[::2] for x in self.run("systemctl --user show-environment")[1].splitlines()), **self.bare}

    def run(self, script, *args, env=None):
        return sh(as_user(self.p, "bash", "-c", f"umask 077; {script}", "sh", *args, env=env or self.bare))

    def main_pid(self, unit):
        return int(self.run(f"systemctl --user show -P MainPID '{unit}'")[1] or 0)

    def app(self, name, pid):
        """Whether the process `pid` of the app `name` has its three folders,
        and the session's own values beside them."""
        with open(f"{APPS}/{name}/package.json") as f:
            app = json.load(f)["kit"]["id"]
        # Until the launcher has given its place to node.
        until(lambda: "KIT_ADDON" in environ(pid), 20)
        env, at, s = {**environ(pid), "KIT_APP_ID": app}, f"{self.home}/apps/{app}", self.env
        got = own(env, self.uid)
        seen.setdefault("apps", {})[f"{name} {pid}"] = {k: env.get(k) for k in NAMED}
        return (got == {x: f"{at}/{x}" for x in ("data", "cache", "tmp")}
                and all((folder(f"{at}/{x}") or ("", "", ""))[1:] == ("0o700", self.uid) for x in ("", "data", "cache", "tmp"))
                and folder(f"{at}/cache")[0] == folder(f"{at}/tmp")[0] == SUBVOLUME
                and env.get("HOST_XDG_DATA_HOME") == s["XDG_DATA_HOME"] == f"{self.home}/config/xdg/data"
                and env.get("HOST_XDG_CACHE_HOME") == s["XDG_CACHE_HOME"] == f"{self.home}/config/cache"
                and env.get("XDG_DATA_DIRS") == f"{s['XDG_DATA_HOME']}:{s['XDG_DATA_DIRS']}"
                and all(env.get(k) == s[k] for k in ("XDG_CONFIG_HOME", "XDG_STATE_HOME")))


def s_apps(s):
    if os.path.exists(OPENER):
        seen["opener"] = s.run(f"{OPENER} demo")
    demo = s.run("systemctl --user list-units --plain --no-legend 'app-com.rougeos.Demo@*.service' | cut -d' ' -f1")[1].split()
    checks["Files, started by its unit, and the demo, by the opener's: each has its own folders"] = (
        s.app("files", s.main_pid(UNIT)) and bool(demo) and s.app("demo", s.main_pid(demo[0])))
    s.run("systemctl --user stop 'app-com.rougeos.Demo@*.service'")
    # As typed in a terminal: no unit, and no folder in memory in TMPDIR.
    # Its words go to a file: a helper it started may outlive it, and would
    # hold a pipe open.
    log = tempfile.TemporaryFile()
    t = subprocess.Popen(as_user(s.p, LAUNCHER, "start", "--app", f"{APPS}/messages", env=s.env), stdout=log, stderr=log,
                         start_new_session=True)
    try:
        has = s.app("messages", t.pid)
        time.sleep(3)
        checks["an app started from a terminal has its own folders, and runs"] = has and t.poll() is None
    finally:
        os.killpg(t.pid, signal.SIGKILL)
        t.wait()
        log.seek(0)
        seen["terminal"] = log.read().decode(errors="replace")[-600:]


def s_second_start(s):
    at, before = f"{s.home}/apps/{FILES}", s.main_pid(UNIT)
    s.run("echo kept > $1/cache/kept; echo kept > $1/data/kept; echo gone > $1/tmp/gone", at)
    seen["restart"] = s.run(f"systemctl --user restart {UNIT}")
    pid = until(lambda: s.main_pid(UNIT) not in (0, before) and s.main_pid(UNIT))
    checks["Files started again: the same cache"] = bool(pid) and s.app("files", pid) and get(f"{at}/cache/kept") == "kept\n"
    s.run(f"systemctl --user reset-failed {UNIT}")


def s_snapshot(s):
    snap = f"{s.home}/user/.app-folders-snapshot"
    made = s.run("btrfs subvolume snapshot $1/apps $2", s.home, snap)
    at = f"{snap}/{FILES}"
    held = sorted(f for _, _, fs in os.walk(at) for f in fs)
    seen["snapshot"] = [made, held, folder(f"{at}/cache"), folder(f"{at}/tmp")]
    s.run("rm -rf $1", snap)
    checks["a snapshot of the person's ~/apps holds Files' database, and nothing of its cache and tmp"] = (
        made[0] == 0 and "windows.sqlite" in held and "kept" in held and held.count("kept") == 1 and "gone" not in held
        and not os.path.exists(snap))


def s_sign_in(s):
    """What the person's service manager runs as it starts, before any app."""
    at = f"{s.home}/apps/{FILES}"
    seen["sign-in"] = s.run("systemd-tmpfiles --user --remove --boot")
    checks["tmp is emptied at sign-in, and the cache is not"] = (
        os.listdir(f"{at}/tmp") == [] and folder(f"{at}/tmp")[0] == SUBVOLUME and get(f"{at}/cache/kept") == "kept\n")
    s.run("rm -f $1/cache/kept $1/data/kept", at)


def s_opens(s, env=None, kind="inode/directory"):
    """Files opens a folder in the program the person chose for folders."""
    d, c = f"{s.env['XDG_DATA_HOME']}/applications", f"{s.env['XDG_CONFIG_HOME']}/mimeapps.list"
    work, had = f"{s.home}/user/.app-folders-open", get(c)
    env = env or environ(s.main_pid(UNIT))
    try:
        s.run('mkdir -p "$1/a folder" "$2" && printf %s "$3" > $1/chosen && chmod 700 $1/chosen && printf %s "$4" > $1/open.mjs && '
              'printf "[Desktop Entry]\\nType=Application\\nName=Chosen\\nMimeType=$5;\\nExec=$1/chosen %%f\\n" > $2/org.example.Chosen.desktop && '
              'printf "[Default Applications]\\n$5=org.example.Chosen.desktop;\\n" > $6', work, d, HANDLER, OPEN, kind, c)
        chose = get(c)
        rc, out = sh(as_user(s.p, "node", f"{work}/open.mjs", f"{work}/a folder", env=env))
        said = until(lambda: get(f"{work}/chosen.said"), 60)
        got = dict(w.partition("=")[::2] for w in (said or "").split("\0") if w)
        inside = (get(f"{work}/chosen.sandboxed") or "").strip()
        names = ("XDG_DATA_HOME", "XDG_CACHE_HOME", "XDG_CONFIG_HOME", "XDG_STATE_HOME", "XDG_DATA_DIRS")
        seen["opens"] = {"answer": [rc, out[-400:]], "sandboxed": inside[-300:],
                         **{k: got.get(k) for k in ("given", "TMPDIR", "HOST_XDG_DATA_HOME", *names)}}
        checks["a program of the person's, opened by Files, has the session's folders and none of Files'"] = (
            got.get("given") == f"{work}/a folder" and all(got.get(k) == s.env.get(k) for k in names)
            and not any(k.startswith("HOST_XDG_") for k in got) and FILES not in (said or FILES))
        checks["a sandboxed app that it starts is given the session's folders"] = (
            inside == f"{s.env.get('XDG_DATA_HOME')} {s.env.get('XDG_CACHE_HOME')}")
        checks["the person's choice and the folder are as they were"] = get(c) == chose and os.listdir(f"{work}/a folder") == []
    finally:
        s.run("rm -rf $1 $2/org.example.Chosen.desktop $3", work, d, c)
        if had is not None:
            s.run('printf %s "$1" > $2', had, c)


def session(user):
    s = Session(user)
    for f in (s_apps, s_second_start, s_snapshot, s_sign_in, s_opens):
        try:
            f(s)
        except Exception as e:  # noqa: BLE001
            checks[f.__name__] = False
            seen[f.__name__] = f"{type(e).__name__}: {e}"


if __name__ == "__main__":
    if sys.argv[1] == "launcher" and "APP_FOLDERS_NS" not in os.environ:
        os.environ["APP_FOLDERS_NS"] = "1"
        os.execvp("unshare", ["unshare", "-m", "python3", "-I", os.path.abspath(__file__), *sys.argv[1:]])
    try:
        {"launcher": launcher, "session": session}[sys.argv[1]](*sys.argv[2:])
    except Exception as e:  # noqa: BLE001
        checks[sys.argv[1]] = False
        seen["failed"] = f"{type(e).__name__}: {e}"
    print(json.dumps({"checks": checks, "seen": seen}))
