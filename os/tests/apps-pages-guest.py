"""F40: the settings of our own apps (D578, T3108; os/docs/apps-service.md,
"Settings of our own apps"): SettingsPages() and settings-page. Called by
apps-service-guest.py (as pages.py), in the booted TEST image, as root.

An app of the test's is put where the image's apps are, and a newer build of it
in a source that stands in for ours. The app is a program that does what it is
told on its standard input, one line of JSON each way: as the app's ordinary
start it runs under the name `app`, as its settings page under the name
`settings-page`.
"""
import glob
import json
import os
import select
import shutil
import subprocess
import sys
import time

import fg

WORK = "/run/pg"
APP, RUNTIME = "org.rouge.Test.Page", "org.rouge.Test.Python"
# Installed from a source that the image does not name.
OTHER = "org.rouge.Test.PageOther"
# Of the image, each with a description that cannot be used.
BROKEN, LARGE = "org.rouge.Test.PageBroken", "org.rouge.Test.PageLarge"
SOURCE, ELSE, IMAGE_NAME = "rouge-test-ours", "rouge-test-else", "pages-image"
SOURCES, KEYS = f"{fg.CEIL_SHARE}/sources", "/usr/share/ostree/trusted.gpg.d"
CONF = f"/etc/flatpak/installations.d/{IMAGE_NAME}.conf"
STARTER, CHECK = "/usr/libexec/rouge-apps/settings-page", "/usr/libexec/rouge-apps/rouge-apps"
PREFIX = "F40: "

PROGRAM = r'''#!/usr/bin/python3
import json, os, socket, sqlite3, subprocess, sys

def names(path):
    try:
        return sorted(os.listdir(path))
    except OSError:
        return None

def report(q):
    data, home, run = os.environ.get("XDG_DATA_HOME"), os.environ.get("HOME"), os.environ.get("XDG_RUNTIME_DIR", "")
    sockets = []
    for top in (run, "/run/flatpak", "/run/dbus", "/tmp/.X11-unix"):
        for folder, _, files in os.walk(top):
            sockets += [p for p in (os.path.join(folder, f) for f in files) if os.path.exists(p) and (os.stat(p).st_mode & 0o170000) == 0o140000]
    fds = []
    for fd in os.listdir("/proc/self/fd"):
        try:
            os.fstat(int(fd))
        except OSError:
            continue  # the listing's own
        fds.append(int(fd))
    try:
        socket.create_connection(("127.0.0.1", q["port"]), 2).close()
        connected = True
    except OSError:
        connected = False
    with open("/proc/net/dev") as f:
        links = [line.split(":")[0].strip() for line in f.read().splitlines()[2:]]
    # Every file and link of the person's that is there, the app's data folder apart.
    others = []
    for top, folders, files in os.walk(home):
        if top == data:
            folders.clear()
            continue
        others += [os.path.relpath(os.path.join(top, f), home) for f in files + [d for d in folders if os.path.islink(os.path.join(top, d))]]
    return {"others": others, "build": open("/app/share/build").read(), "as": os.path.basename(sys.argv[0]), "data": data, "sockets": sockets, "fds": sorted(fds),
            "connected": connected, "links": links, "dev": names("/dev"), "home": names(home), "apps": names(home + "/apps"),
            "app": names(home + "/apps/" + os.environ["FLATPAK_ID"]), "env": dict(os.environ)}

db = None
for line in sys.stdin:
    q = json.loads(line)
    do, said = q["do"], None
    try:
        if do == "report":
            said = report(q)
        elif do == "child":
            # Of a session of its own: nothing but the sandbox's end reaches it.
            subprocess.Popen([sys.executable, "-c", "import time; time.sleep(600)", "pages-child"], start_new_session=True,
                             stdin=subprocess.DEVNULL, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
            said = "started"
        elif do == "complain":
            print(q["word"], file=sys.stderr, flush=True)
            said = "said"
        elif do == "open":
            path = os.environ["XDG_DATA_HOME"] + "/settings.sqlite"
            db = sqlite3.connect(path, isolation_level=None, timeout=0)
            mode = db.execute("PRAGMA journal_mode=DELETE").fetchone()[0]
            db.execute("CREATE TABLE IF NOT EXISTS t (x)")
            about = os.stat(path)
            said = [mode, about.st_dev, about.st_ino, path]
        elif do == "hold":
            db.execute("BEGIN IMMEDIATE")
            db.execute("INSERT INTO t VALUES (?)", [q["word"]])
            said = "held"
        elif do == "commit":
            db.execute("COMMIT")
            said = "committed"
        elif do == "write":
            db.execute("PRAGMA busy_timeout=%d" % (q["wait"] * 1000))
            if q.get("announce"):
                print(json.dumps("trying"), flush=True)
            db.execute("BEGIN IMMEDIATE")
            db.execute("INSERT INTO t VALUES (?)", [q["word"]])
            db.execute("COMMIT")
            said = "written"
        elif do == "rows":
            said = [r[0] for r in db.execute("SELECT x FROM t ORDER BY rowid")]
    except sqlite3.OperationalError as e:
        said = str(e)
    print(json.dumps(said), flush=True)
'''

# Makes the runtime: the machine's Python with its library, and what they load.
def runtime(at):
    usr = f"{at}/files"
    stdlib = os.path.dirname(os.__file__)
    shutil.copytree(stdlib, f"{usr}/{os.path.relpath(stdlib, '/usr')}", symlinks=True,
                    ignore=shutil.ignore_patterns("site-packages", "test", "__pycache__", "idlelib", "tkinter", "config-*"))
    python = os.path.realpath("/usr/bin/python3")
    # The loader says what a program loads, as flatpak-repo.sh asks it.
    loader = next(p for p in ("/lib64/ld-linux-x86-64.so.2", "/lib/ld-linux-aarch64.so.1") if os.path.exists(p))
    need = {loader}
    for binary in [python, "/usr/bin/true", *glob.glob(f"{stdlib}/lib-dynload/*.so")]:
        listed = subprocess.run([loader, "--list", binary], capture_output=True, text=True).stdout
        need |= {w for w in listed.split() if w.startswith("/")}
    os.makedirs(f"{usr}/bin", exist_ok=True)
    shutil.copy(python, f"{usr}/bin/python3")
    shutil.copy("/usr/bin/true", f"{usr}/bin/true")
    for path in need:
        for to in {path, os.path.realpath(path)}:
            rel = to[len("/usr/"):] if to.startswith("/usr/") else to.lstrip("/")
            os.makedirs(os.path.dirname(f"{usr}/{rel}"), exist_ok=True)
            shutil.copy(path, f"{usr}/{rel}")


def description(title, extra=""):
    return ('{"version":1,%s"groups":[{"id":"text","title":{"en":"%s"},"rows":'
            '[{"id":"text-size","kind":"choice","label":{"en":"Text size"}}]}]}' % (extra, title))


def app(at, name, build, described):
    shutil.rmtree(at, ignore_errors=True)
    os.makedirs(f"{at}/files/bin")
    os.makedirs(f"{at}/files/share/rouge")
    os.makedirs(f"{at}/export")
    arch = fg.sh("flatpak --default-arch")[1]
    with open(f"{at}/metadata", "w") as f:
        # It asks for files, so that its first start has a question.
        f.write(f"[Application]\nname={name}\nruntime={RUNTIME}/{arch}/1\nsdk={RUNTIME}/{arch}/1\ncommand=app\n\n[Context]\nfilesystems=home;\nshared=network;\nsockets=wayland;session-bus;\ndevices=all;\n")
    for program in ("app", "settings-page"):
        with open(f"{at}/files/bin/{program}", "w") as f:
            f.write(PROGRAM)
        os.chmod(f"{at}/files/bin/{program}", 0o755)
    with open(f"{at}/files/share/build", "w") as f:
        f.write(build)
    with open(f"{at}/files/share/rouge/settings.json", "w") as f:
        f.write(described)


class Live:
    """A program of the person's that runs in a unit of theirs, spoken to on its
    two pipes."""

    def __init__(self, user, command, setenv=()):
        uid = fg.uid_of(user)
        env = {"PATH": "/usr/bin:/bin", "XDG_RUNTIME_DIR": f"/run/user/{uid}",
               "DBUS_SESSION_BUS_ADDRESS": f"unix:path=/run/user/{uid}/bus", "HOME": f"/home/{user}"}
        unit = ["systemd-run", "--user", "--wait", "--pipe", "--quiet", "--collect", *[f"--setenv={e}" for e in setenv], "--"]
        self.p = subprocess.Popen(fg.drop(user) + unit + command, stdin=subprocess.PIPE, stdout=subprocess.PIPE,
                                  stderr=subprocess.PIPE, env=env, bufsize=0)
        self.rest = b""

    def hear(self, seconds=60):
        """The next line, or None: at the end, or after this long."""
        end = time.time() + seconds
        while b"\n" not in self.rest:
            if not select.select([self.p.stdout], [], [], max(0, end - time.time()))[0]:
                return None
            piece = self.p.stdout.read(65536)
            if not piece:
                return None
            self.rest += piece
        line, self.rest = self.rest.split(b"\n", 1)
        return json.loads(line)

    def tell(self, **q):
        try:
            self.p.stdin.write(json.dumps(q).encode() + b"\n")
        except OSError:
            pass

    def ask(self, **q):
        self.tell(**q)
        return self.hear()

    def end(self):
        """Closes its input: the exit status, and what it put on standard error."""
        self.p.stdin.close()
        try:
            return self.p.wait(30), self.p.stderr.read().decode(errors="replace")
        except subprocess.TimeoutExpired:
            self.p.kill()
            return None, "it did not end"


def run(user, note, call, restart):
    def check(name, ok, seen):
        note(PREFIX + name, bool(ok), seen)

    home = f"/home/{user}"
    folder, data = f"{home}/apps/{APP}", f"{home}/apps/{APP}/data"
    os.makedirs(WORK, exist_ok=True)
    os.chmod(WORK, 0o755)
    arch = fg.sh("flatpak --default-arch")[1]

    # The source that stands in for ours, and its key; one that the image does
    # not name; the apps of the image.
    gnupg = f"{WORK}/gnupg"
    os.makedirs(gnupg, mode=0o700, exist_ok=True)
    fg.sh(f"gpg --homedir {gnupg} --batch --quiet --passphrase '' --quick-gen-key 'TEST pages <pages@invalid>' ed25519 sign never")
    fpr = fg.sh(f"gpg --homedir {gnupg} --batch --with-colons --list-secret-keys pages@invalid 2>/dev/null | awk -F: '/^fpr:/ {{ print $10; exit }}'")[1].split()[-1]
    sign = f"--gpg-sign={fpr} --gpg-homedir={gnupg}"
    runtime(f"{WORK}/runtime")
    with open(f"{WORK}/runtime/metadata", "w") as f:
        f.write(f"[Runtime]\nname={RUNTIME}\nruntime={RUNTIME}/{arch}/1\nsdk={RUNTIME}/{arch}/1\n")
    built = []

    def export(repo, what, kind="", branch="stable"):
        built.append(fg.sh(f"flatpak build-export --disable-sandbox {kind} {sign} {repo} {what} {branch} && flatpak build-update-repo {sign} {repo}", timeout=600))

    def publish(repo, name, build, described, ident=None):
        app(f"{WORK}/build/{ident or name}", name, build, described)
        export(repo, f"{WORK}/build/{ident or name}")

    ours, theirs, image = f"{WORK}/ours", f"{WORK}/theirs", f"{WORK}/image-repo"
    for repo in (ours, theirs, image):
        export(repo, f"{WORK}/runtime", "--runtime --files=files", "1")
    publish(image, APP, "image", description("image", '"command":"/usr/bin/true",'))
    publish(image, BROKEN, "image", '{"version":1,')
    publish(image, LARGE, "image", description("image") + " " * (256 * 1024))
    publish(theirs, OTHER, "else", description("else"))
    fg.sh(f"chmod -R a+rX {WORK}/ours {WORK}/theirs {WORK}/image-repo")

    for d in ("trusted", "sources", "core"):
        os.makedirs(f"{WORK}/{d}", exist_ok=True)
        os.chmod(f"{WORK}/{d}", 0o755)
    fg.sh(f"gpg --homedir {gnupg} --batch --export {fpr} > {WORK}/trusted/pages.gpg && cp -a {KEYS}/. {WORK}/trusted/; cp -a {SOURCES}/. {WORK}/sources/; chmod -R a+rX {WORK}/trusted {WORK}/sources")
    with open(f"{WORK}/sources/{SOURCE}.source", "w") as f:
        f.write(f"url=file://{ours}\ntitle=Test of ours\n")
    mounted = fg.sh(f"mount --bind {WORK}/trusted {KEYS} && mount --bind {WORK}/sources {SOURCES} && mount --bind {WORK}/core {fg.CEIL_SHARE}/core")
    with open(CONF, "w") as f:
        f.write(f'[Installation "{IMAGE_NAME}"]\nPath={fg.CEIL_SHARE}/core\n')
    os.chmod(CONF, 0o644)
    put = fg.sh(f"flatpak --installation={IMAGE_NAME} remote-add --no-gpg-verify made file://{image} && "
                f"flatpak --installation={IMAGE_NAME} install -y --noninteractive --no-related made {APP} {BROKEN} {LARGE}", timeout=900)
    added = fg.as_user(user, f"flatpak remote-add --user {SOURCE} file://{ours} && flatpak remote-modify --user --url=file://{ours} {SOURCE} && "
                             f"flatpak remote-add --user --no-gpg-verify {ELSE} file://{theirs} && "
                             f"flatpak install --user -y --noninteractive {ELSE} {OTHER}", timeout=600)
    restart()

    def pages():
        answer, error = call("SettingsPages")
        return {p["id"]: p for p in answer.get("pages", []) if p["id"] in (APP, OTHER, BROKEN, LARGE)}, error

    def listed():
        return next((a for a in call("List")[0].get("apps", []) if a["id"] == APP), {})

    def running():
        """The apps that the service says run, as Software shows them."""
        return [a["id"] for a in call("List")[0].get("apps", []) if a.get("running") or a.get("open")]

    first, error = pages()
    mine = first.get(APP, {})
    image_commit = mine.get("commit", "")
    check("one call gives the descriptions of the image's apps and of ours, with no app started",
          error is None and set(first) == {APP, BROKEN, LARGE} and mine.get("place") == "image" and len(image_commit) == 64
          and mine.get("description", {}).get("groups", [{}])[0].get("title") == {"en": "image"} and "command" not in mine["description"]
          and "unusable" not in mine and running() == [],
          (built[-3:], mounted, put, added, first, error, running()))
    check("a description that is broken or too large is said to be that, and no more",
          [(first.get(a, {}).get("unusable"), "description" in first.get(a, {})) for a in (BROKEN, LARGE)] == [("broken", False), ("too_large", False)], first)
    stops = {a: fg.sh(f"{CHECK} --check-settings {fg.CEIL_SHARE}/core/app/{a}/current/active") for a in (APP, BROKEN, LARGE)}
    check("the build's check stops at each of them, the one that names a command among them",
          [s[0] for s in stops.values()] == [1, 1, 1] and "command" in stops[APP][1] and "too_large" in stops[LARGE][1], stops)

    def page(commit, app_id=APP, env=()):
        return Live(user, [STARTER, app_id, commit], env)

    def refused(*words):
        p = Live(user, [STARTER, *words])
        status, said = p.end()
        return status, said

    odd = Live(user, ["bash", "-c", f"exec {STARTER} {APP} \"`printf '\\377'`\""])
    statuses = {
        "not text": odd.end(), "words": refused(APP), "commit": refused(APP, "0" * 64), "nothing": refused("org.rouge.Nothing", image_commit),
        "not ours": refused(OTHER, fg.as_user(user, f"flatpak info -c {OTHER}")[1].strip()),
        "broken": refused(BROKEN, first.get(BROKEN, {}).get("commit", "")), "large": refused(LARGE, first.get(LARGE, {}).get("commit", "")),
    }
    check("wrong words are 64, another build 65, no app of ours or no usable description 66",
          [s[0] for s in statuses.values()] == [64, 64, 65, 66, 66, 66, 66], statuses)

    # Never started: the page opens all the same, and nothing else takes the
    # app for one that was opened.
    before = (os.path.exists(folder), call("Access", {"id": APP})[0].get("first_start"))
    p = page(image_commit)
    opened = p.ask(do="report", port=1)
    status = p.end()
    access = call("Access", {"id": APP})[0]
    after = listed()
    check("the page of an app that never ran opens, and is the description's build", not before[0] and before[1] is True and opened and opened["build"] == "image"
          and opened["as"] == "settings-page" and status[0] == 0 and os.path.isdir(data), (before, opened, status))
    check("and leaves nothing that counts the app as opened", after.get("running") is False and after.get("open") == [] and after.get("has_data") == "no"
          and access.get("first_start") is True and running() == []
          and not os.path.exists(f"{home}/.local/share/recently-used.xbel") and not glob.glob(f"{home}/config/rouge/**/*{APP}*", recursive=True), (after, access, running()))

    # What the page's process has.
    server = subprocess.Popen([sys.executable, "-c", "import socket; s=socket.socket(); s.bind(('127.0.0.1',8013)); s.listen(); import time; time.sleep(3600)"])
    time.sleep(1)
    # With files that the caller leaves open, at the starter's own two numbers too.
    left_open = "exec 5</etc/os-release 100</etc/os-release 101</etc/os-release"
    p = Live(user, ["bash", "-c", f"{left_open}; exec {STARTER} {APP} {image_commit}"],
             ("CANARY=of-the-caller", "DISPLAY=:0", "WAYLAND_DISPLAY=wayland-0"))
    seen = p.ask(do="report", port=8013) or {}
    server.kill()
    env = seen.get("env", {})
    check("it has no network", seen.get("connected") is False and seen.get("links") == ["lo"], (seen.get("connected"), seen.get("links")))
    # The one socket is Flatpak's own: the list of trusted certificates, to read,
    # which it gives every sandbox.
    check("no bus, no display and no dev environments: no socket but that of the trusted certificates",
          seen.get("sockets") is not None and set(seen["sockets"]) <= {"/run/flatpak/p11-kit/pkcs11"}
          and not [k for k in env if k in ("DBUS_SESSION_BUS_ADDRESS", "DBUS_SYSTEM_BUS_ADDRESS", "AT_SPI_BUS_ADDRESS", "DISPLAY", "WAYLAND_DISPLAY")],
          (seen.get("sockets"), env))
    check("no device beyond a sandbox's own /dev", seen.get("dev") is not None and set(seen["dev"]) <= {
        "core", "fd", "full", "null", "ptmx", "pts", "random", "shm", "stderr", "stdin", "stdout", "tty", "urandom", "zero", "console", "ntsync"}, seen.get("dev"))
    check("nothing of the person's but the app's data folder, at the app's own path", seen.get("data") == data and seen.get("others") == []
          and seen.get("apps") == [APP] and seen.get("app") == ["data"], (seen.get("data"), seen.get("others"), seen.get("home"), seen.get("apps"), seen.get("app")))
    check("no open file but the three standard ones", seen.get("fds") == [0, 1, 2], seen.get("fds"))
    check("a small environment with nothing of the caller's", seen and "CANARY" not in env and not [k for k in env if k.startswith("FLATPAK_USER") or k == "FLATPAK_APP_DATA_DIR"]
          and env.get("HOME") == home and env.get("LANG", "").startswith("en_US") and env.get("XDG_RUNTIME_DIR"), env)

    word = f"pages-stderr-{time.time_ns()}"
    p.ask(do="complain", word=word)
    second = refused(APP, image_commit)
    check("a second page of the app gets 67 while one is open", second[0] == 67, second)
    p.ask(do="child")
    def sandbox():
        return fg.sh("pgrep -af 'pages-child|/app/bin/settings-page' | grep -v pgrep")[1].splitlines()
    running = sandbox()
    starter = fg.sh(f"pgrep -u {user} -f '^{STARTER} {APP}'")[1].split()
    killed = fg.sh(f"kill -9 {' '.join(starter)}")
    end = time.time() + 15
    while sandbox() and time.time() < end:
        time.sleep(0.2)
    left = sandbox()
    status = p.end()
    check("when the starter is killed, every process of the sandbox ends", len(running) >= 2 and len(starter) == 1 and left == [], (running, starter, killed, left))
    logged = fg.sh(f"journalctl -q --sync; journalctl -q -o cat -t {APP} | grep -c {word}")
    check("what it says on standard error is in the journal under the app's id, not the caller's", logged[1] == "1" and word not in status[1], (logged, status))
    p = page(image_commit)
    again = p.ask(do="report", port=1)
    status = p.end()
    check("and the next page opens: no lock is left", again and status[0] == 0, (again is not None, status))

    # The copy that an ordinary start takes.
    def started():
        a = Live(user, ["flatpak", "run", "--command=/app/bin/app", APP])
        got = a.ask(do="report", port=1)
        a.end()
        return got and got["build"]

    def allow(installation=""):
        """The person's yes to what an ordinary start asks about, for the copy
        in the account, or in `installation`."""
        with open(f"{WORK}/allow.py", "w") as f:
            f.write(fg.ALLOW)
        os.chmod(f"{WORK}/allow.py", 0o644)
        there = f"FLATPAK_USER_DIR={installation} " if installation else ""
        return fg.as_user(user, f"{there}python3 {WORK}/allow.py {APP}", timeout=120)

    def paged(commit):
        p = page(commit)
        got = p.ask(do="report", port=1)
        status = p.end()
        return (got and got["build"]), status[0]

    publish(ours, APP, "newer", description("newer"))
    fg.sh(f"chmod -R a+rX {ours}")
    install = fg.as_user(user, f"flatpak install --user -y --noninteractive {SOURCE} {APP}", timeout=600)
    now = pages()[0].get(APP, {})
    newer_commit = now.get("commit", "")
    old, new = paged(image_commit), paged(newer_commit)
    allowed = allow()
    ordinary = started()
    check("with a newer copy in the account, the description and the page are of that build, as the ordinary start is",
          now.get("place") == "account" and newer_commit != image_commit and now.get("description", {}).get("groups", [{}])[0].get("title") == {"en": "newer"}
          and old == (None, 65) and new == ("newer", 0) and ordinary == "newer", (install, now, old, new, allowed, ordinary))
    removed = fg.as_user(user, f"flatpak uninstall --user -y --noninteractive {APP}", timeout=600)
    now = pages()[0].get(APP, {})
    old, new = paged(image_commit), paged(newer_commit)
    allowed = allow(f"{fg.CEIL_SHARE}/core")
    ordinary = started()
    check("and of the image's again after that copy is removed", now.get("place") == "image" and now.get("commit") == image_commit
          and old == ("image", 0) and new == (None, 65) and ordinary == "image", (removed, now, old, new, allowed, ordinary))

    # The app and its page at once, on one database.
    a = Live(user, ["flatpak", "run", "--command=/app/bin/app", APP])
    p = page(image_commit)
    opened = (a.ask(do="open"), p.ask(do="open"))
    check("the app and its page open the same settings.sqlite, with a rollback journal",
          all(isinstance(o, list) and o[0] == "delete" for o in opened) and opened[0] == opened[1], opened)
    for holder, other, names in ((a, p, ("app", "page")), (p, a, ("page", "app"))):
        held = holder.ask(do="hold", word=names[0])
        refusal = other.ask(do="write", wait=0, word="refused")
        other.tell(do="write", wait=30, announce=True, word=names[1])
        trying, early = other.hear(), other.hear(2)
        committed = holder.ask(do="commit")
        written = other.hear()
        rows = holder.ask(do="rows")
        check(f"while the {names[0]} holds a write, the {names[1]} is refused or waits, and gets through after",
              held == "held" and refusal == "database is locked" and trying == "trying" and early is None and committed == "committed"
              and written == "written" and isinstance(rows, list) and rows[-2:] == list(names), (held, refusal, trying, early, committed, written, rows))
    ends = (a.end(), p.end())

    # The app can write in its own folder: a link there is refused.
    away = f"{home}/files/pages-away"
    fg.as_user(user, f"mkdir -p {away} && mv {data} {data}.kept && ln -s {away} {data}")
    since = time.time()
    linked = refused(APP, image_commit)
    # Flatpak refuses such a link too: the line says that the starter did, first.
    said = fg.sh(f"journalctl -q --sync; journalctl -q -o cat --since=@{since:.6f} -t {APP} | grep -c '{data} is not given'")
    check("a link in the place of the data folder is 69, and nothing is put behind it",
          linked[0] == 69 and os.listdir(away) == [] and said[1] != "0", (linked, said, ends))
    fg.as_user(user, f"rm {data} && mv {data}.kept {data}")

    left = fg.as_user(user, f"flatpak uninstall --user -y --noninteractive {OTHER}; flatpak remote-delete --user --force {SOURCE}; "
                            f"flatpak remote-delete --user --force {ELSE}; rm -rf {folder} {home}/apps/{OTHER} {away}")
    undone = fg.sh(f"umount {fg.CEIL_SHARE}/core {SOURCES} {KEYS}; rm -f {CONF}")
    restart()
    note(PREFIX + "the test took away what it made", undone[0] == 0, (left, undone))
