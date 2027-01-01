#!/usr/bin/env python3
"""Guest side of G8's part on the folders of an app of the image (T756;
os/docs/apps.md, "The folders of an app"): ~/apps/<id>/data, cache, tmp and
reserved (T2062), which the launcher (os/files/kit-launcher/kit-react) makes and names to the app.

Runs as root inside the image, and prints one line of JSON: {"checks": {name:
true or false}, "seen": {name: what was read}}.

    app-folders-guest.py launcher USER [HOME]   the launcher alone, as USER, in
                                                a home made for this, with a
                                                program in node's place that
                                                says what it was started with
    app-folders-guest.py session USER           the apps of USER's session
    app-folders-guest.py full USER [HOME]       the reserved folder with USER's
                                                account filled to the last byte

In `full` nothing that is read back is written to the account: what the
programs say comes to this one through pipes, it keeps it in memory, and
prints its line. Its own scripts are in a file system in memory under /run.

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
UNMARKED = "without the no-copy-on-write mark"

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


def marked(path):
    """Whether a folder has the no-copy-on-write mark."""
    rc, out = sh(["lsattr", "-d", "--", path])
    return rc == 0 and "C" in out.split()[0]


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
            "tmp": env.get("TMPDIR"), "reserved": one("reserved", env.get("ROUGE_RESERVED_DIR"), app)}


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
         "XDG_DATA_DIRS", "TMPDIR", "ROUGE_RESERVED_DIR")


def brief(r):
    return {**{k: r[k] for k in ("rc", "err", "own")}, "env": {k: r["env"].get(k) for k in NAMED}}


NODE = """#!/bin/bash
printf 'arg=%s\\0' "$@"; exec /usr/bin/env -0
"""


class Trial:
    def __init__(self, user, home):
        self.p = pwd.getpwnam(user)
        self.uid = self.p.pw_uid
        self.home = home or f"{self.p.pw_dir}/files/.app-folders-test"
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

    def all_there(self, r, app, said=""):
        """The whole of what an app is given, all four folders there; `said`
        is what the start has to say, and nothing where it is empty."""
        at, e, s = f"{self.apps}/{app}", r["env"], self.session
        each = ("data", "cache", "tmp", "reserved")
        return (r["rc"] == 0 and (said in r["err"] if said else r["err"] == "") and r["own"] == {x: f"{at}/{x}" for x in each}
                and all((folder(f"{at}/{x}") or ("", "", ""))[1:] == ("0o700", self.uid) for x in ("", *each))
                and all(folder(f"{at}/{x}")[0] == SUBVOLUME for x in each[1:]) and folder(f"{at}/data")[0] != SUBVOLUME
                and marked(f"{at}/reserved") and not marked(f"{at}/cache")
                and sorted(os.listdir(at)) == sorted(each)
                and e.get("HOST_XDG_DATA_HOME") == s["XDG_DATA_HOME"] and e.get("HOST_XDG_CACHE_HOME") == s["XDG_CACHE_HOME"]
                and e.get("XDG_DATA_DIRS") == f"{s['XDG_DATA_HOME']}:{s['XDG_DATA_DIRS']}"
                and all(e.get(k) == s[k] for k in ("XDG_CONFIG_HOME", "XDG_STATE_HOME", "HOME", "LANG"))
                and not any(k in e for k in ("HOST_XDG_CONFIG_HOME", "HOST_XDG_STATE_HOME")))

    def given(self, r, *names):
        """The app starts, is given the folders of `names` alone, and the
        session's values for the rest; and the start says why."""
        at, s = f"{self.apps}/{FILES}", self.session
        want = {"data": f"{at}/data" if "data" in names else None, "cache": f"{at}/cache" if "cache" in names else None,
                "tmp": f"{at}/tmp" if "tmp" in names else s["TMPDIR"],
                "reserved": f"{at}/reserved" if "reserved" in names else None}
        return (r["rc"] == 0 and r["own"] == want and "kit-react: " in r["err"]
                and ("data" in names or r["env"].get("XDG_DATA_HOME") == s["XDG_DATA_HOME"])
                and ("cache" in names or r["env"].get("XDG_CACHE_HOME") == s["XDG_CACHE_HOME"])
                and ("reserved" in names or "ROUGE_RESERVED_DIR" not in r["env"])
                and r["env"].get("HOST_XDG_DATA_HOME") == s["XDG_DATA_HOME"])


def a_piece():
    """A piece of the desktop's shell: an app of ours with no app-id."""
    return next(x for x in sorted(os.listdir(APPS)) if not os.path.exists(f"{APPS}/{x}/app-id"))


def t_first_start(t):
    a, b = t.start("files"), t.start("demo")
    bar = a_piece()
    c = t.start(bar, ROUGE_RESERVED_DIR="/run/anothers")
    seen["first start"] = [brief(x) for x in (a, b, c)]
    checks["two apps, each with its own data, cache, tmp and reserved, named to it"] = t.all_there(a, FILES) and t.all_there(b, DEMO)
    # Node's own option, then the framework's program, then the app's words.
    checks["an app starts without the debugger's signal"] = all(x["args"][:1] == ["--disable-sigusr1"] for x in (a, b, c))
    checks["the app's words reach it as they were given"] = a["args"][2:] == ["start", "--app", f"{APPS}/files", "--windowless"]
    checks["a piece of the desktop starts as before, with the session's values and no folder"] = (
        c["rc"] == 0 and all(c["env"].get(k) == v for k, v in t.session.items()) and "HOST_XDG_DATA_HOME" not in c["env"]
        and "ROUGE_RESERVED_DIR" not in c["env"] and sorted(os.listdir(t.apps)) == sorted([DEMO, FILES]))


def t_second_start(t):
    t.start()
    at = f"{t.apps}/{FILES}"
    t.user("echo kept > $1/cache/c; echo kept > $1/data/d; echo kept > $1/reserved/r; chmod 750 $1/data", at)
    before = [folder(f"{at}/{x}") for x in ("data", "cache", "tmp", "reserved")] + [os.stat(f"{at}/cache").st_dev]
    r = t.start()
    after = [folder(f"{at}/{x}") for x in ("data", "cache", "tmp", "reserved")] + [os.stat(f"{at}/cache").st_dev]
    seen["second start"] = [before, after, r["err"]]
    checks["a second start finds the first one's cache, and changes nothing"] = (
        before == after and r["err"] == "" and r["own"]["cache"] == f"{at}/cache" and get(f"{at}/cache/c") == get(f"{at}/data/d") == get(f"{at}/reserved/r") == "kept\n")


def t_at_once(t):
    ps = [subprocess.Popen(t.command("files", t.session), stdout=subprocess.PIPE, stderr=subprocess.PIPE) for _ in range(20)]
    rs = [t.read(p, *p.communicate(timeout=60), "files") for p in ps]
    seen["at once"] = [r["err"] for r in rs if r["err"]][:3]
    checks["twenty first starts at the same moment"] = all(t.all_there(r, FILES) for r in rs)


def t_snapshot(t):
    t.start()
    at = f"{t.apps}/{FILES}"
    t.user("echo x > $1/cache/c; echo x > $1/tmp/t; echo x > $1/reserved/r; echo kept > $1/data/d", at)
    t.user("btrfs subvolume snapshot $1/apps $1/snap", t.home)
    held = sh(f"cd {t.home}/snap && find . -type f; stat -c '%n %i' {FILES}/cache {FILES}/tmp {FILES}/reserved")[1].splitlines()
    checks["a snapshot of ~/apps keeps data, and leaves cache, tmp and reserved out"] = (
        held == [f"./{FILES}/data/d", f"{FILES}/cache 2", f"{FILES}/tmp 2", f"{FILES}/reserved 2"])
    # The snapshot in the place of ~/apps, as a restore leaves it.
    t.user("mv $1/apps $1/old && mv $1/snap $1/apps", t.home)
    r = t.start()
    seen["snapshot"] = [held, r["err"], r["own"]]
    checks["a start in a restored ~/apps: data kept, an empty cache and reserved that take files, and it is said"] = (
        t.all_there(r, FILES, said=UNMARKED) and get(f"{at}/data/d") == "kept\n"
        and os.listdir(f"{at}/cache") == os.listdir(f"{at}/reserved") == []
        and t.user("echo x > $1/cache/c && echo x > $1/tmp/t && echo x > $1/reserved/r && echo wrote", at) == "wrote")


def t_plain(t):
    at = f"{t.apps}/{FILES}"
    t.user("mkdir -p $1/data $1/cache/deep $1/tmp $1/reserved; chmod 750 $1/data; echo kept > $1/data/d; "
           "echo old > $1/cache/deep/c; echo old > $1/reserved/r", at)
    before = folder(f"{at}/data")
    r = t.start()
    seen["plain"] = [r["err"], r["own"], sorted(os.listdir(at))]
    each = ("data", "cache", "tmp", "reserved")
    checks["plain folders of cache, tmp and reserved become subvolumes, and data is not touched"] = (
        r["rc"] == 0 and UNMARKED in r["err"] and all(folder(f"{at}/{x}")[0] == SUBVOLUME for x in each[1:])
        and r["own"] == {x: f"{at}/{x}" for x in each} and os.listdir(f"{at}/cache") == os.listdir(f"{at}/reserved") == []
        and marked(f"{at}/reserved")
        and folder(f"{at}/data") == before and get(f"{at}/data/d") == "kept\n" and sorted(os.listdir(at)) == sorted(each))


def t_cut_off(t):
    """What a start leaves that was killed between its steps."""
    at = f"{t.apps}/{FILES}"
    t.user("mkdir -p $1/cache; btrfs subvolume create $1/.cache.new; echo old > $1/.cache.new/c; btrfs subvolume create $1/.tmp.new; "
           "btrfs subvolume create $1/.reserved.new", at)
    a = t.start()
    # Cut off at the end, with the old folder not deleted yet.
    t.user("echo kept > $1/cache/c; mkdir $1/.cache.new; echo old > $1/.cache.new/c", at)
    b = t.start()
    seen["cut off"] = [a["err"], b["err"], sorted(os.listdir(at))]
    checks["a start that was cut off is made good by the next"] = (
        t.all_there(a, FILES) and t.all_there(b, FILES) and get(f"{at}/cache/c") == "kept\n")


def t_unmarked(t):
    """A subvolume with no mark, as a copy made by another tool can leave."""
    at = f"{t.apps}/{FILES}"
    t.user("mkdir -p $1/data; btrfs subvolume create $1/reserved; echo old > $1/reserved/r", at)
    a, b = t.start(), t.start()
    seen["unmarked"] = [a["err"], b["err"]]
    checks["a reserved folder without the mark is made anew, and that is said once"] = (
        t.all_there(a, FILES, said=UNMARKED) and t.all_there(b, FILES) and os.listdir(f"{at}/reserved") == [])


def t_no_mark(t):
    """The mark is refused: no folder stands without it."""
    at = f"{t.apps}/{FILES}"
    chattr = os.path.realpath(sh("command -v chattr", env={"PATH": "/usr/bin:/usr/sbin"})[1])
    sh(["mount", "--bind", "/usr/bin/false", chattr])
    try:
        r = t.start(ROUGE_RESERVED_DIR="/run/anothers")
    finally:
        sh(["umount", chattr])
    seen["no mark"] = [r["err"], r["own"], sorted(os.listdir(at))]
    checks["the mark refused: no reserved folder, none named, and it is said"] = (
        t.given(r, "data", "cache", "tmp") and sorted(os.listdir(at)) == ["cache", "data", "tmp"])


def t_no_subvolume(t):
    """btrfs refuses: nothing is deleted, and the app goes without a cache."""
    at = f"{t.apps}/{FILES}"
    btrfs = os.path.realpath(sh("command -v btrfs", env={"PATH": "/usr/bin:/usr/sbin"})[1])
    t.user("mkdir -p $1/data", at)
    sh(["mount", "--bind", "/usr/bin/false", btrfs])
    try:
        a = t.start(ROUGE_RESERVED_DIR="/run/anothers")
        absent = not os.path.lexists(f"{at}/cache") and not os.path.lexists(f"{at}/reserved")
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
    for name in ("data", "cache", "tmp", "reserved"):
        rest = [x for x in ("data", "cache", "tmp", "reserved") if x != name]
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
    r = t.start(drop=("XDG_DATA_HOME", "XDG_CACHE_HOME", "XDG_DATA_DIRS", "TMPDIR"), KIT_APP_ID="com.rougeos.Other",
                ROUGE_RESERVED_DIR="/run/anothers")
    e, at = r["env"], f"{t.apps}/{FILES}"
    seen["bare session"] = brief(r)
    checks["a session that names none of its folders: said empty, and the usual ones searched"] = (
        r["own"] == {x: f"{at}/{x}" for x in ("data", "cache", "tmp", "reserved")} and e.get("HOST_XDG_DATA_HOME") == e.get("HOST_XDG_CACHE_HOME") == ""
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
        for f in (t_first_start, t_second_start, t_at_once, t_snapshot, t_plain, t_cut_off, t_unmarked, t_no_mark,
                  t_no_subvolume, t_links, t_no_place, t_from_an_app, t_bare_session, t_fonts, t_time):
            try:
                t.fresh()
                f(t)
            except Exception as e:  # noqa: BLE001
                checks[f.__name__] = False
                seen[f.__name__] = f"{type(e).__name__}: {e}"
    finally:
        t.user(f"chmod -R u+rwX '{t.home}'; rm -rf '{t.home}'")


# --- the full account ---------------------------------------------------------

# A small state database in the reserved folder, as an app's framework is to
# make it: one process (unix-excl keeps the WAL's index in memory), a short WAL
# set aside ahead, free pages in the file. `make` sets it up, says "ready" and
# waits; `again` is a new start. Both write 200 small changes, say how many
# were taken, and end by SIGKILL, so that the WAL stays.
STATE = """import { DatabaseSync } from "node:sqlite";
import { execFileSync } from "node:child_process";
import { pathToFileURL } from "node:url";
const [phase, path] = process.argv.slice(2);
const db = new DatabaseSync(`${pathToFileURL(path).href}?vfs=unix-excl`);
db.exec("PRAGMA journal_mode=WAL; PRAGMA synchronous=NORMAL; PRAGMA wal_autocheckpoint=100");
const text = n => "x".repeat(60 + (n * 37) % 300);
if (phase === "make") {
  db.exec("CREATE TABLE win(id INTEGER PRIMARY KEY, n INT, state TEXT); CREATE TABLE room(b BLOB)");
  for (let i = 0; i < 20; i++) db.prepare("INSERT INTO win VALUES(?, 0, ?)").run(i, text(i));
  for (let i = 0; i < 128; i++) db.prepare("INSERT INTO room VALUES(randomblob(4000))").run();
  db.exec("DELETE FROM room WHERE rowid > 8; PRAGMA wal_checkpoint(FULL)");
  for (let i = 0; i < 50; i++) db.prepare("UPDATE win SET state=? WHERE id=?").run(text(i), i % 20);
  execFileSync("/usr/bin/fallocate", ["-l", "544768", `${path}-wal`]);
  console.log("ready");
  await new Promise(done => process.stdin.once("data", done));
}
const out = { taken: 0, errors: {} };
let put;
for (let i = 1; i <= 200; i++) {
  try {
    put ??= db.prepare("UPDATE win SET n=?, state=? WHERE id=?");
    put.run(i, text(i), i % 20);
    out.taken++;
  } catch (e) {
    out.errors[e.message] = (out.errors[e.message] ?? 0) + 1;
  }
}
out.last = db.prepare("SELECT max(n) AS n FROM win").get().n;
out.check = db.prepare("PRAGMA integrity_check").get().integrity_check;
process.stdout.write(`${JSON.stringify(out)}\\n`, () => process.kill(process.pid, "SIGKILL"));
"""

# Fills the file system of $1: large pieces set aside, halved as they are
# refused, then small files of random bytes until none is taken. With `on` as
# $2 it goes on, taking whatever becomes free.
FILL = """import os, sys, time
top = sys.argv[1]
os.makedirs(top, exist_ok=True)
def one(name, size, set_aside):
    fd = os.open(f"{top}/{name}", os.O_WRONLY | os.O_CREAT, 0o600)
    try:
        os.posix_fallocate(fd, 0, size) if set_aside else os.write(fd, os.urandom(size))
        os.fsync(fd)
        return True
    except OSError:
        os.unlink(f"{top}/{name}")
        return False
    finally:
        os.close(fd)
size, n, end = 1 << 30, 0, time.monotonic() + 120
while size >= 4096 and time.monotonic() < end:
    n += 1
    if not one(f"big-{os.getpid()}-{n}", size, True):
        size //= 2
refused = 0
while refused < 20 and time.monotonic() < end:
    n += 1
    refused += not one(f"small-{os.getpid()}-{n}", 4096, False)
print("full" if refused >= 20 and size < 4096 else "not full in time", flush=True)
while sys.argv[2:] == ["on"]:
    n += 1
    if not one(f"more-{os.getpid()}-{n}", 4096, False):
        time.sleep(0.01)
"""


def full(user, home=None):
    sh(["mount", "--make-rprivate", "/"])
    work = "/run/app-folders"
    os.makedirs(work, exist_ok=True)
    sh(["mount", "-t", "tmpfs", "-o", "mode=755", "app-folders", work])
    for name, text, mode in (("node", NODE, 0o755), ("state.mjs", STATE, 0o644), ("fill.py", FILL, 0o644)):
        put(f"{work}/{name}", text)
        os.chmod(f"{work}/{name}", mode)
    t = Trial(user, home or f"{pwd.getpwnam(user).pw_dir}/files/.app-folders-full")
    at, env = f"{t.apps}/{FILES}", {"PATH": "/usr/bin", "HOME": t.home}
    database = f"{at}/reserved/state.db"
    filler = None

    def start(app):
        """A start by the launcher, with the trial's program in node's place."""
        rc, out = sh(["mount", "--bind", f"{work}/node", "/usr/bin/node"])
        if rc:
            raise RuntimeError(out)
        try:
            return t.start(app)
        finally:
            sh(["umount", "/usr/bin/node"])

    def state(phase):
        return subprocess.Popen(as_user(t.p, "/usr/bin/node", f"{work}/state.mjs", phase, database, env=env),
                                stdin=subprocess.PIPE, stdout=subprocess.PIPE, stderr=subprocess.PIPE, text=True)

    def result(p, say=""):
        out, err = p.communicate(say, timeout=120)
        try:
            return json.loads(out.strip().splitlines()[-1])
        except (IndexError, ValueError):
            return {"taken": None, "rc": p.returncode, "said": (out + err)[-600:]}

    def others():
        """What is in the app's other folders, and which folders there are."""
        return [sorted(os.listdir(at)), sh(f"cd '{at}' && find data cache tmp -type f -exec sha256sum {{}} + | sort -k2")[1]]

    def refused():
        rc, out = sh(as_user(t.p, "bash", "-c", 'head -c 4096 /dev/urandom > "$1"', "sh", f"{at}/data/one-more", env=env))
        t.user("rm -f $1/data/one-more", at)
        return rc != 0 and "No space left" in out

    try:
        t.fresh()
        first = start("files")
        t.user("echo kept > $1/data/d; echo kept > $1/cache/c; echo kept > $1/tmp/t", at)
        p = state("make")
        said = p.stdout.readline().strip()
        checks["full account: the database is set up while there is room"] = said == "ready" and t.all_there(first, FILES)
        before = others()
        filled = sh(as_user(t.p, "python3", "-I", f"{work}/fill.py", f"{t.home}/theirs", env=env), timeout=180)[1]
        filler = subprocess.Popen(as_user(t.p, "python3", "-I", f"{work}/fill.py", f"{t.home}/theirs", "on", env=env),
                                  stdout=subprocess.PIPE, stderr=subprocess.DEVNULL, start_new_session=True)
        filler.stdout.readline()
        checks["full account: the account takes no byte more in data"] = filled.endswith("full") and refused()
        # A snapshot, as history takes one: the folder is not in it.
        rc_snap, o_snap = sh(as_user(t.p, "btrfs", "subvolume", "snapshot", t.apps, f"{t.home}/snap", env=env))
        held = sh(f"cd '{t.home}/snap/{FILES}' && find reserved | sort; stat -c %i reserved")[1].splitlines()
        checks["full account: a snapshot of ~/apps holds nothing of reserved"] = rc_snap == 0 and held == ["reserved", "2"]
        running = result(p, "go\n")
        checks["full account: 200 of 200 small changes in the running app, with another program still filling"] = (
            running["taken"] == 200 and running.get("last") == 200 and running.get("check") == "ok" and filler.poll() is None)
        again_start = start("files")
        again = result(state("again"))
        checks["full account: a new start is given the folder, and 200 of 200 are taken again"] = (
            t.all_there(again_start, FILES) and again["taken"] == 200 and again.get("check") == "ok" and filler.poll() is None)
        # An app that never started: it may be left without a folder, but it starts.
        new = start("demo")
        checks["full account: an app that never ran starts all the same, and is given no folder that is not there"] = (
            new["rc"] == 0 and (new["own"]["reserved"] is None) == ("ROUGE_RESERVED_DIR" not in new["env"])
            and (new["own"]["reserved"] is None or marked(new["own"]["reserved"])))
        checks["full account: the other folders are as they were"] = others() == before and refused()
        seen["full account"] = {"filled": filled[-200:], "snapshot": [rc_snap, o_snap[-200:], held], "running": running,
                                "again": again, "an app that never ran": [new["err"][-600:], new["own"]],
                                "room": sh(["df", "-B1", "--output=size,avail", t.apps])[1]}
    finally:
        if filler:
            with_it = filler.pid
            try:
                os.killpg(with_it, signal.SIGKILL)
            except OSError:
                pass
            filler.wait()
        # What fills goes first: removing takes room too.
        sh(f"rm -rf '{t.home}/theirs'; sync")
        t.user(f"rm -rf '{t.home}'")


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
flatpak run --command=bash org.rouge.Test.Wayland -c 'echo "$HOST_XDG_DATA_HOME $HOST_XDG_CACHE_HOME"' > "$0.sandboxed" 2>&1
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
        """Whether the process `pid` of the app `name` has its four folders,
        and the session's own values beside them."""
        with open(f"{APPS}/{name}/package.json") as f:
            app = json.load(f)["kit"]["id"]
        # Until the launcher has given its place to node.
        until(lambda: "KIT_ADDON" in environ(pid), 20)
        env, at, s = {**environ(pid), "KIT_APP_ID": app}, f"{self.home}/apps/{app}", self.env
        got = own(env, self.uid)
        seen.setdefault("apps", {})[f"{name} {pid}"] = {k: env.get(k) for k in NAMED}
        each = ("data", "cache", "tmp", "reserved")
        return (got == {x: f"{at}/{x}" for x in each}
                and all((folder(f"{at}/{x}") or ("", "", ""))[1:] == ("0o700", self.uid) for x in ("", *each))
                and all(folder(f"{at}/{x}")[0] == SUBVOLUME for x in each[1:]) and marked(f"{at}/reserved")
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
    s.run("echo kept > $1/cache/kept; echo kept > $1/data/kept; echo gone > $1/tmp/gone; echo kept > $1/reserved/kept", at)
    seen["restart"] = s.run(f"systemctl --user restart {UNIT}")
    pid = until(lambda: s.main_pid(UNIT) not in (0, before) and s.main_pid(UNIT))
    checks["Files started again: the same cache and reserved folder"] = (
        bool(pid) and s.app("files", pid) and get(f"{at}/cache/kept") == get(f"{at}/reserved/kept") == "kept\n")
    s.run(f"systemctl --user reset-failed {UNIT}")


def s_snapshot(s):
    snap = f"{s.home}/files/.app-folders-snapshot"
    made = s.run("btrfs subvolume snapshot $1/apps $2", s.home, snap)
    at = f"{snap}/{FILES}"
    held = sorted(f for _, _, fs in os.walk(at) for f in fs)
    reserved = folder(f"{at}/reserved")
    seen["snapshot"] = [made, held, folder(f"{at}/cache"), folder(f"{at}/tmp"), reserved]
    s.run("rm -rf $1", snap)
    checks["a snapshot of the person's ~/apps holds Files' database, and nothing of its cache, tmp and reserved"] = (
        made[0] == 0 and "windows.sqlite" in held and "kept" in held and held.count("kept") == 1 and "gone" not in held
        and (reserved or (0,))[0] == 2 and not os.path.exists(snap))


def s_sign_in(s):
    """What the person's service manager runs as it starts, before any app:
    in the same boot, and then with the mark of another one."""
    at, unit = f"{s.home}/apps/{FILES}", "rouge-app-tmp-empty.service"
    again = s.run(f"systemctl --user restart {unit}")
    checks["tmp is kept at another sign-in of the same boot"] = again[0] == 0 and get(f"{at}/tmp/gone") == "gone\n"
    seen["sign-in"] = s.run('cd "$1/config/xdg/state/rouge-app-tmp" && mv * 00000000000000000000000000000000 && '
                            f"systemctl --user restart {unit}", s.home)
    checks["tmp is emptied at the first sign-in after a restart, and the cache is not"] = (
        os.listdir(f"{at}/tmp") == [] and folder(f"{at}/tmp")[0] == SUBVOLUME and get(f"{at}/cache/kept") == "kept\n")
    s.run("rm -f $1/cache/kept $1/data/kept $1/reserved/kept", at)


def s_opens(s, env=None, kind="inode/directory"):
    """Files opens a folder in the program the person chose for folders."""
    d, c = f"{s.env['XDG_DATA_HOME']}/applications", f"{s.env['XDG_CONFIG_HOME']}/mimeapps.list"
    work, had = f"{s.home}/files/.app-folders-open", get(c)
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
                         **{k: got.get(k) for k in ("given", "TMPDIR", "ROUGE_RESERVED_DIR", "HOST_XDG_DATA_HOME", *names)}}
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
    if sys.argv[1] in ("launcher", "full") and "APP_FOLDERS_NS" not in os.environ:
        os.environ["APP_FOLDERS_NS"] = "1"
        os.execvp("unshare", ["unshare", "-m", "python3", "-I", os.path.abspath(__file__), *sys.argv[1:]])
    try:
        {"launcher": launcher, "session": session, "full": full}[sys.argv[1]](*sys.argv[2:])
    except Exception as e:  # noqa: BLE001
        checks[sys.argv[1]] = False
        seen["failed"] = f"{type(e).__name__}: {e}"
    print(json.dumps({"checks": checks, "seen": seen}))
