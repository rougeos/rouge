#!/usr/bin/python3 -I
"""The person's folders given one by one (flatpak patch 0023; T2882), where an
app with single folders is told they are (patch 0026; T3102), and what a linked
app is given beside its folders (patch 0024; T2970).

    flatpak-folders.py FLATPAK [WORK]

With a WORK whose name ends in "-before", FLATPAK is one without patch 0023,
and only what it makes of the newer words is checked.

Runs the given flatpak program, as built from our patches, against two fake
services of the system's: rouge-answers, which says what the test says, and
rouge-permissions, which records what it was asked about. It needs a Linux
machine with flatpak, ostree and passwordless sudo: the ceiling's path is
fixed and has to be root's, so it works in a mount namespace of its own and
changes nothing of the machine.
"""

import json
import os
import shutil
import socket
import subprocess
import sys
import threading

HERE = os.path.dirname(os.path.abspath(__file__))
CEILING = "/usr/share/rouge/flatpak"
ANSWERS = "/run/rouge-answers"
# Where the accounts' list says whether a person has dev mode on, which a link
# of an app to their folders needs (patch 0021).
ACCOUNTS = "/run/rouge/accounts-list"
# The image's program that is a linked app's SHELL, and where the app has it.
SHELL_PROGRAM = "/usr/libexec/rouge-environments/linked-shell"
SHELL_IN_APP = "/run/flatpak/environment-shell"
GRANTS = "/var/lib/rouge/flatpak/grants"


def enter(flatpak, work):
    """As root in a mount namespace: the ceiling and the answers' folder, then
    the tests as the user who called."""
    uid, gid = os.environ["SUDO_UID"], os.environ["SUDO_GID"]
    top = "/run/t2882"
    os.makedirs(top, exist_ok=True)
    subprocess.run(["mount", "-t", "tmpfs", "tmpfs", top], check=True)
    for d in ("upper", "work"):
        os.mkdir(f"{top}/{d}")
    subprocess.run(["mount", "-t", "overlay", "overlay", "-o",
                    f"lowerdir=/usr/share,upperdir={top}/upper,workdir={top}/work", "/usr/share"], check=True)
    for d in ("upper-libexec", "work-libexec"):
        os.mkdir(f"{top}/{d}")
    subprocess.run(["mount", "-t", "overlay", "overlay", "-o",
                    f"lowerdir=/usr/libexec,upperdir={top}/upper-libexec,workdir={top}/work-libexec",
                    "/usr/libexec"], check=True)
    os.makedirs(os.path.dirname(SHELL_PROGRAM), exist_ok=True)
    shutil.copy(f"{HERE}/../services/environments/linked-shell", SHELL_PROGRAM)
    os.chmod(SHELL_PROGRAM, 0o755)
    os.makedirs(CEILING, exist_ok=True)
    shutil.copy(f"{HERE}/../files/test-flatpak/ceiling", f"{CEILING}/ceiling")
    os.chmod(f"{CEILING}/ceiling", 0o644)
    shutil.copy(f"{HERE}/../files/flatpak/reserved-ids", f"{CEILING}/reserved-ids")
    os.chmod(f"{CEILING}/reserved-ids", 0o644)
    os.makedirs(ANSWERS, exist_ok=True)
    subprocess.run(["mount", "-t", "tmpfs", "-o", "mode=0777", "tmpfs", ANSWERS], check=True)
    os.makedirs(ACCOUNTS, exist_ok=True)
    subprocess.run(["mount", "-t", "tmpfs", "-o", "mode=0755", "tmpfs", ACCOUNTS], check=True)
    with open(f"{ACCOUNTS}/{uid}.json", "w") as f:
        json.dump({"accounts": [{"own": True, "dev_mode": True}]}, f)
    os.chmod(f"{ACCOUNTS}/{uid}.json", 0o644)
    os.makedirs(GRANTS, exist_ok=True)
    subprocess.run(["mount", "-t", "tmpfs", "-o", "mode=0755", "tmpfs", GRANTS], check=True)
    with open(f"{GRANTS}/org.rouge.Folders.Beside", "w") as f:
        f.write("rouge-flatpak-grant 1\nfilesystem ~/files/Secret\n")
    os.chmod(f"{GRANTS}/org.rouge.Folders.Beside", 0o644)
    os.execvp("setpriv", ["setpriv", f"--reuid={uid}", f"--regid={gid}", "--init-groups",
                          "env", f"PATH={os.environ['PATH']}", sys.executable, "-I", __file__, "--inside", flatpak, work])


class Services:
    """Both fake services. yes: the words the person said yes to."""

    def __init__(self, runtime):
        self.yes, self.asked, self.words = [], None, None
        os.makedirs(f"{runtime}/rouge-permissions", exist_ok=True)
        self._serve(f"{ANSWERS}/answers", self._read)
        self._serve(f"{runtime}/rouge-permissions/questions", self._start)

    def _serve(self, path, answer):
        if os.path.exists(path):
            os.unlink(path)
        s = socket.socket(socket.AF_UNIX)
        s.bind(path)
        s.listen(16)

        def run():
            while True:
                c, _ = s.accept()
                data = b""
                while not data.endswith(b"\0"):
                    more = c.recv(65536)
                    if not more:
                        break
                    data += more
                if data:
                    c.sendall(json.dumps({"parameters": answer(json.loads(data[:-1])["parameters"])}).encode() + b"\0")
                c.close()

        threading.Thread(target=run, daemon=True).start()

    def _read(self, p):
        app = {"id": p["app"], "words": [{"word": w, "state": "yes", "may_ask": False} for w in self.yes]}
        if self.asked:
            app["asked"] = self.asked
        return {"apps": [app], "revision": 1}

    def _start(self, p):
        self.words, self.asked = p["words"], p["asked"]
        return {"now": "go"}


APPS = {
    "Down": "xdg-download",
    "Films": "xdg-videos;xdg-music",
    "Nested": "xdg-documents;xdg-documents/Zoom:ro",
    "Inner": "xdg-documents:ro;xdg-documents/Zoom",
    "Wide": "home",
    "WideRo": "home:ro;xdg-download",
    "Own": "~/files/Projects;~/files/Downloads",
    "Odd": r"xdg-documents/a\:ro;xdg-documents/b\\c;xdg-documents/d\\:ro;xdg-download/e/;xdg-download/.h;~/elsewhere;xdg-videos//f",
    "Up": "xdg-download/..;xdg-documents/../x;xdg-pictures",
    "Many": ";".join(f"xdg-download/{n}" for n in range(10)) + ";xdg-documents;~/files/Projects;xdg-pictures",
    "Disks": "/media",
    "DiskAndOne": "/media;xdg-download",
    "Host": "host",
    # What stands beside the person's files in their home is given to no app.
    "Outside": "~/trash;~/trash/files;~/config;~/apps;xdg-download",
    "LinkedAll": "~/files",
    # The package takes back, or lowers, a part of what it names.
    "DeniedBelow": "xdg-download;!xdg-download/Sub",
    "LessBelow": "xdg-download;xdg-download/Sub:ro",
    "None": "",
    # The package denies what it names, in the same word and in another.
    "Denied": "xdg-download;!~/files/Downloads",
    "DeniedWord": "~/files/Documents;!xdg-documents",
    # Names that end as a mode is written.
    "Endings": r"xdg-documents/a\:rw;xdg-documents/b\:create;xdg-documents/c\:ro:ro",
    "Slash": "~/files/",
    # After the bar, what the app keeps with --persist.
    "Kept": "xdg-download|files/cache",
    "Whole": "xdg-download|.",
    "Linked": "xdg-download",
    # One that the image grants a folder of the person's beside its own.
    "Beside": "xdg-download;~/files/Secret",
}

# Apps that are linked, or not, for what patch 0024 gives (T2970): all but the
# last ask to send host commands.
TALK = "\n[Session Bus Policy]\norg.freedesktop.Flatpak=talk\n"
EDITOR, ZED, OWN, QUIET = ("org.rouge.Shell.Editor", "dev.zed.Zed", "org.rouge.Shell.Own", "org.rouge.Shell.Quiet")
SHELL_APPS = {EDITOR: TALK, ZED: TALK, OWN: TALK + "\n[Environment]\nSHELL=/usr/bin/packages\n", QUIET: ""}
SHELL_PROBE = f"""
echo "SHELL=$SHELL"
echo "ZED=${{ZED_FLATPAK_NO_ESCAPE-unset}}"
if [ -e {SHELL_IN_APP} ]; then
  echo file=there
  (echo x >> {SHELL_IN_APP}) 2>/dev/null && echo file=written
fi
true
"""

# What the sandbox sees of each place: nothing, to read, or to write.
PLACES = ["", "Documents", "Documents/Zoom", "Downloads", "Projects", "Secret"]
# A folder of its own in the mounts of the sandbox, not only in one of them.
MOUNTED = 'grep -q " $HOME/files/Downloads/proj " /proc/self/mountinfo && echo "mounted=proj"\n'
PROBE = """
for p in %s; do
  d="$HOME/files$p"
  if [ -e "$d/mark" ]; then
    if (echo x > "$d/.probe") 2>/dev/null; then echo "$p=w"; rm "$d/.probe"; else echo "$p=r"; fi
  fi
done
for o in trash trash/files trash/info config apps; do
  if [ -e "$HOME/$o/mark" ]; then echo "$o=seen"; fi
done
if [ -e "$HOME/files" ] && (echo x > "$HOME/files/.probe") 2>/dev/null; then echo "top=w"; rm "$HOME/files/.probe"; fi
""" % " ".join(f'"{"/" + p if p else ""}"' for p in PLACES)


# Where the app is told the standard folders are, read as a shell reads the
# file, and what it can save there.
KINDS = ("DOCUMENTS", "DOWNLOAD", "PICTURES", "MUSIC", "VIDEOS", "DESKTOP", "PROJECTS", "TEMPLATES", "PUBLICSHARE")
DIRS_PROBE = """
f="$XDG_CONFIG_HOME/user-dirs.dirs"
[ -s "$f" ] && . "$f"
for n in %s; do v="XDG_${n}_DIR"; echo "$n=${!v-untold}"; done
for n in VIDEOS MUSIC; do
  v="XDG_${n}_DIR"
  if [ -n "${!v-}" ] && (echo saved > "${!v}/fg-$n") 2>/dev/null; then echo "saved-$n=yes"; else echo "saved-$n=no"; fi
done
if { echo x >> "$f"; } 2>/dev/null; then echo "changed=yes"; else echo "changed=no"; fi
""" % " ".join(KINDS)
# The person's file as a new account has it (os/accounts/src/folder.rs).
PERSONS_DIRS = "".join(f'XDG_{kind}_DIR="$HOME/{place}"\n' for kind, place in zip(KINDS, (
    "files/Documents", "files/Downloads", "files", "files", "files", "files", "files/Projects", "", "")))


class Machine:
    def __init__(self, flatpak, work):
        self.flatpak, self.work = flatpak, work
        shutil.rmtree(work, ignore_errors=True)
        self.home = f"{work}/home"
        runtime = f"{work}/run"
        os.makedirs(self.home)
        os.makedirs(runtime, mode=0o700)
        self.env = {
            "HOME": self.home, "PATH": os.environ["PATH"], "XDG_RUNTIME_DIR": runtime,
            "FLATPAK_USER_DIR": f"{work}/user", "FLATPAK_SYSTEM_DIR": f"{work}/system",
            "FLATPAK_CONFIG_DIR": f"{work}/etc", "FLATPAK_RUN_DIR": f"{work}/flatpak-run",
            # As the image's sessions have it: an app's home is kept (D448).
            "FLATPAK_APP_DATA_DIR": f"{self.home}/apps/{{id}}",
        }
        self.services = Services(runtime)
        self.person()
        self._apps()

    def many(self):
        """The folders that "Many" names, there to be given."""
        for n in range(10):
            os.makedirs(f"{self.home}/files/Downloads/{n}", exist_ok=True)

    def person(self):
        """The person's folders as a new account has them, and two more."""
        shutil.rmtree(f"{self.home}/files", ignore_errors=True)
        for p in PLACES:
            os.makedirs(f"{self.home}/files/{p}", exist_ok=True)
            open(f"{self.home}/files/{p}/mark", "w").close()
        for p in ("config", "apps", "trash", "trash/files", "trash/info"):
            os.makedirs(f"{self.home}/{p}", exist_ok=True)
            open(f"{self.home}/{p}/mark", "w").close()

    def run(self, *args, check=True):
        r = subprocess.run([self.flatpak, *args], env=self.env, capture_output=True, text=True, timeout=120)
        if check and r.returncode:
            sys.exit(f"flatpak {' '.join(args)}: {r.returncode}\n{r.stderr}")
        return r

    def _apps(self):
        """A repository made here, with no network: a runtime of the machine's
        own bash, rm and grep, and one app on it for each row of APPS. Unsigned:
        nothing here is about signatures."""
        arch = self.run("--default-arch").stdout.strip()
        repo = f"{self.work}/repo"
        rt = f"{self.work}/runtime"
        os.makedirs(f"{rt}/usr/bin")
        for tool in ("bash", "rm", "grep"):
            path = shutil.which(tool)
            libraries = [w for w in subprocess.run(["ldd", path], capture_output=True, text=True, check=True).stdout.split()
                         if w.startswith("/")]
            shutil.copy(path, f"{rt}/usr/bin/{tool}")
            for lib in libraries:
                # /lib64 and /lib are links into /usr in a sandbox.
                to = f"{rt}/usr/{lib.removeprefix('/usr').lstrip('/')}"
                os.makedirs(os.path.dirname(to), exist_ok=True)
                shutil.copy(lib, to)
        os.symlink("bash", f"{rt}/usr/bin/sh")
        # A stand-in: it says the words that the app would send to the computer.
        with open(f"{rt}/usr/bin/flatpak-spawn", "w") as f:
            f.write('#!/bin/sh\nprintf "<%s>" spawn "$@"\n')
        os.chmod(f"{rt}/usr/bin/flatpak-spawn", 0o755)
        with open(f"{rt}/metadata", "w") as f:
            f.write(f"[Runtime]\nname=org.rouge.Folders.Platform\nruntime=org.rouge.Folders.Platform/{arch}/1\n"
                    f"sdk=org.rouge.Folders.Platform/{arch}/1\n")
        self.run("build-export", "--runtime", "--files=usr", repo, rt, "1")
        for name, wishes in APPS.items():
            filesystems, _, persistent = wishes.partition("|")
            d = f"{self.work}/app-{name}"
            os.makedirs(f"{d}/files")
            os.makedirs(f"{d}/export")
            with open(f"{d}/metadata", "w") as f:
                f.write(f"[Application]\nname=org.rouge.Folders.{name}\nruntime=org.rouge.Folders.Platform/{arch}/1\n"
                        f"sdk=org.rouge.Folders.Platform/{arch}/1\ncommand=bash\n\n[Context]\nfilesystems={filesystems.replace(chr(92), chr(92) * 2)};\n")
                if persistent:
                    f.write(f"persistent={persistent};\n")
            self.run("build-export", repo, d, "stable")
        for app, more in SHELL_APPS.items():
            d = f"{self.work}/app-{app}"
            os.makedirs(f"{d}/files")
            os.makedirs(f"{d}/export")
            with open(f"{d}/metadata", "w") as f:
                f.write(f"[Application]\nname={app}\nruntime=org.rouge.Folders.Platform/{arch}/1\n"
                        f"sdk=org.rouge.Folders.Platform/{arch}/1\ncommand=bash\n" + more)
            self.run("build-export", repo, d, "stable")
        self.run("--user", "remote-add", "--no-gpg-verify", "test", f"file://{repo}")
        self.run("--user", "install", "-y", "test", f"org.rouge.Folders.Platform/{arch}/1",
                 *[f"org.rouge.Folders.{n}" for n in APPS], *SHELL_APPS)
        # The image's override for every app.
        self.run("override", "--user", "--nofilesystem=host:reset", "--filesystem=~/files")

    def start(self, app, yes, *args):
        """What an app sees when it starts, and what was asked."""
        self.services.yes, self.services.asked, self.services.words = yes, None, None
        r = self.run("run", "--user", "--no-a11y-bus", "--no-documents-portal", *args,
                     f"org.rouge.Folders.{app}", "-c", PROBE + 'grep "^filesystems=" /.flatpak-info || true')
        seen = dict(l.split("=", 1) for l in r.stdout.splitlines())
        told = seen.pop("filesystems", "")
        return {k.lstrip("/"): v for k, v in seen.items()}, sorted(e for e in told.split(";") if e.startswith("~/files"))

    def told(self, app, yes, *args):
        """Where an app is told the folders are, and what it saved."""
        self.services.yes, self.services.asked = yes, None
        r = self.run("run", "--user", "--no-a11y-bus", "--no-documents-portal", *args,
                     f"org.rouge.Folders.{app}", "-c", DIRS_PROBE)
        said = dict(l.split("=", 1) for l in r.stdout.splitlines())
        return {k: v.replace(self.home, "~") for k, v in said.items()}

    def link(self, app, *folders, id=None, environments="0123456789ab;", refused="false", install=None):
        """The record of an app linked to these folders, as the environments'
        service writes it."""
        id = id or f"org.rouge.Folders.{app}"
        ref = f"{self.work}/user/app/{id}"
        ino, born = subprocess.run(["stat", "-c", "%i %.9W", ref], capture_output=True, text=True, check=True).stdout.split()
        seconds, nanoseconds = born.split(".")
        data = f"{self.home}/apps/{id}"
        os.makedirs(data, exist_ok=True)
        with open(f"{data}/rouge-link", "w") as f:
            install = install or f"{int(ino):x}-{int(seconds) * 10 ** 9 + int(nanoseconds):x}"
            f.write(f"[link]\ninstall={install}\nenvironments={environments}\nrefused={refused}\nfolders="
                    + "".join(f"{os.path.realpath(self.home)}/files/{p}".rstrip("/") + ";" for p in folders) + "\n")

    def start_any(self, app):
        """A first start, at which the answers' service is asked."""
        self.services.yes = []
        self.run("run", "--user", "--no-a11y-bus", "--no-documents-portal", app, "-c", "true")

    def access(self, app, path):
        return self.run("info", "--user", f"--file-access={self.home}/files/{path}", f"org.rouge.Folders.{app}").stdout.strip()


FAILED = []


def check(name, got, want):
    if got != want:
        FAILED.append(name)
    print("ok  " if got == want else "FAIL", name, "" if got == want else f"got {got!r} want {want!r}")


def tests(m):
    def saw(name, app, yes, want, *args):
        got = m.start(app, yes, *args)[0]
        check(name, got, want)

    def rw(name):
        return f"folder:rw:{name}"

    def ro(name):
        return f"folder:ro:{name}"

    down, docs, zoom = rw("xdg-download"), rw("xdg-documents"), rw("xdg-documents/Zoom")
    every = {p: "w" for p in PLACES} | {"top": "w"}
    for app, words in [
        ("Down", [down]), ("Nested", [docs]), ("Inner", [ro("xdg-documents"), zoom]), ("Wide", ["files"]),
        ("WideRo", [ro("files"), down]), ("Own", [down, rw("~/files/Projects")]),
        ("Odd", [rw("xdg-documents/b\\c"), ro("xdg-documents/d\\"), rw("xdg-download/e"), rw("xdg-videos/f")]),
        ("Up", [rw("xdg-pictures")]),
        ("Many", [docs, rw("~/files/Projects"), rw("xdg-pictures")] + [rw(f"xdg-download/{n}") for n in range(5)]),
        ("Outside", [down]),
        ("Disks", []), ("DiskAndOne", [down]), ("Host", ["files"]), ("None", []),
        ("Endings", []), ("Slash", ["files"]),
    ]:
        m.start(app, [])
        got = [w for w in m.services.words or [] if w == "files" or w.startswith("folder:")]
        check(f"asked {app}", got, words)

    seen, told = m.start("Down", [down])
    check("one folder", seen, {"Downloads": "w"})
    check("the app is told", told, ["~/files/Downloads"])
    check("info says the folder", [m.access("Down", p) for p in ("Downloads", "Documents", "")],
          ["read-write", "hidden", "hidden"])
    saw("a no to files takes away no folder", "Down", ["notifications", down], {"Downloads": "w"})
    saw("a folder to read", "Down", [ro("xdg-download")], {"Downloads": "r"})
    check("info says read only", m.access("Down", "Downloads"), "read-only")
    # A build that names one folder, under a yes from before folders had words.
    saw("an old yes to files gives all", "Down", ["files"], every)
    check("info says all of them", [m.access("Down", p) for p in ("Downloads", "Secret", "")], ["read-write"] * 3)
    saw("an old yes, to a build that names none", "None", ["files"], {})
    saw("nothing said, nothing given", "Down", [], {})
    saw("another folder's yes gives nothing", "Down", [docs], {})
    saw("a narrower yes than asked", "Wide", [down], {"Downloads": "w"})
    saw("a yes to read all, cut to what is asked", "Down", [ro("files")], {"Downloads": "r"})
    saw("no word gives all to change", "Down", [rw("files")], {})
    saw("outer wins at the same level", "Nested", [docs], {"Documents": "w", "Documents/Zoom": "w"})
    saw("inner is higher", "Inner", [ro("xdg-documents"), zoom], {"Documents": "r", "Documents/Zoom": "w"})
    saw("inner alone", "Inner", [zoom], {"Documents/Zoom": "w"})
    saw("a yes below what is asked", "Nested", [zoom], {"Documents/Zoom": "w"})
    check("the whole is still asked about", docs in m.services.words, True)
    saw("a yes to write where reading is asked", "Inner", [docs], {"Documents": "r", "Documents/Zoom": "w"})
    m.many()
    saw("a folder past the eighth", "Many", [rw("xdg-download/7")], {})
    m.start("Many", [rw("xdg-download")])
    check("a wider yes is cut to the eight", [m.access("Many", f"Downloads/{n}") for n in (4, 5)], ["read-write", "hidden"])
    saw("all to read, one to write", "WideRo", [ro("files"), down],
        {p: "r" for p in PLACES} | {"Downloads": "w"})
    saw("all to read said no", "WideRo", [down], {"Downloads": "w"})
    saw("a path of the person's", "Own", [down, rw("~/files/Projects")], {"Downloads": "w", "Projects": "w"})
    # An old yes to all counts only where a start asks about folders.
    saw("disks alone, old yes", "Disks", ["files"], {})
    saw("a disk and a folder, old yes", "DiskAndOne", ["files"], every)
    saw("host, old yes", "Host", ["files"], every)
    saw("home, old yes", "Wide", ["files"], every)
    saw("a package that names the Trash, the settings and the apps", "Outside", [down], {"Downloads": "w"})
    saw("and with a yes to all the files, the files and no more", "Outside", ["files", down], every)
    saw("the person's own entries for them", "Down", [down], {"Downloads": "w"},
        "--filesystem=~/trash", "--filesystem=~/trash/files", "--filesystem=~/config", "--filesystem=~/apps",
        "--filesystem=~", "--filesystem=home", "--filesystem=host", "--filesystem=/home")
    saw("disks alone, no folder", "Disks", [down], {})
    saw("an app that asks for nothing", "None", ["files", down, ro("files")], {})
    saw("a sub-sandbox", "Down", [down], {}, "--sandbox")

    def not_given(name, app, yes, *args):
        # Flatpak hides what a no names by mounting over it, so the way to it
        # is there in the app's own home: only the folders count.
        got = m.start(app, yes, *args)[0]
        got.pop("top", None)
        check(name, got, {})

    not_given("the person's no to it", "Down", [down], "--nofilesystem=~/files/Downloads")
    saw("the person's no by name", "Down", [down], {}, "--nofilesystem=xdg-download")
    saw("the person's read only", "Down", [down], {"Downloads": "r"}, "--filesystem=~/files/Downloads:ro")
    not_given("the person's no to all", "Down", [down], "--nofilesystem=~/files")
    saw("the person's no below it", "Inner", [ro("xdg-documents"), zoom], {},
        "--nofilesystem=~/files/Documents/Zoom/x")

    # What the person said of a folder counts by its words, whatever stands
    # there.
    for name in (".h", "Secret", "n" * 70):
        os.symlink("/tmp", f"{m.home}/files/Downloads/{name}")
    os.symlink(m.home, f"{m.work}/alias")
    not_given("a no to a hidden name below, a link now", "Down", [down], "--nofilesystem=xdg-download/.h")
    not_given("a no to a long name below, a link now", "Down", [down], f"--nofilesystem=~/files/Downloads/{'n' * 70}")
    not_given("a no by the whole path below, a link now", "Down", [down], f"--nofilesystem={m.home}/files/Downloads/Secret")
    not_given("a no by another name of the home", "Down", [down], f"--nofilesystem={m.work}/alias/files/Downloads")
    for name in (".h", "Secret", "n" * 70):
        os.unlink(f"{m.home}/files/Downloads/{name}")
    check("no no to / can be written",
          m.run("override", "--user", "--nofilesystem=/", "org.rouge.Folders.Down", check=False).returncode != 0, True)

    # What the app is told says what it is given. Asked without the reset of
    # the image's override, so that the package's own entries count.
    m.run("override", "--user", "--reset")
    m.run("override", "--user", "--filesystem=~/files")
    for app, word, folder in (("Denied", down, "Downloads"), ("DeniedWord", docs, "Documents")):
        seen, told = m.start(app, [word])
        check(f"{app}: given", seen.get(folder), "w")
        check(f"{app}: the app is told", told, [f"~/files/{folder}"])
        check(f"{app}: info says it", m.access(app, folder), "read-write")
    os.makedirs(f"{m.home}/files/Downloads/Sub", exist_ok=True)
    # As an account of ours says where its Downloads is, which is what an
    # entry such as xdg-download/Sub is found by.
    os.makedirs(f"{m.home}/.config", exist_ok=True)
    with open(f"{m.home}/.config/user-dirs.dirs", "w") as f:
        f.write('XDG_DOWNLOAD_DIR="$HOME/files/Downloads"\n')
    for app in ("DeniedBelow", "LessBelow"):
        told = m.start(app, [down])[1]
        check(f"{app}: the app is told", told, ["~/files/Downloads"])
        check(f"{app}: info says it below", m.access(app, "Downloads/Sub"), "read-write")
    os.unlink(f"{m.home}/.config/user-dirs.dirs")
    m.run("override", "--user", "--nofilesystem=host:reset", "--filesystem=~/files")

    # Beside another of the person's folders, too, nothing can be written
    # around them.
    saw("beside another of the person's", "Beside", [down], {"Downloads": "w", "Secret": "w"}, "--filesystem=~/files/Secret")

    # A --persist folder under the person's, over several starts.
    for _ in range(3):
        saw("a kept folder under the person's", "Kept", [down], {"Downloads": "w"})
    home = f"{m.home}/apps/org.rouge.Folders.Kept/home"
    check("nothing is set aside", [n for n in os.listdir(home) if "set-aside" in n], [])
    # --persist=. with something else where the folders stand.
    m.start("Whole", [down])
    whole = f"{m.home}/apps/org.rouge.Folders.Whole/data"
    shutil.rmtree(f"{whole}/files", ignore_errors=True)
    os.symlink("nowhere", f"{whole}/files")
    r = m.run("run", "--user", "--no-a11y-bus", "--no-documents-portal", "org.rouge.Folders.Whole", "-c", PROBE, check=False)
    check("a home kept whole: it starts", (r.returncode, "/Downloads=w" in r.stdout), (0, True))

    # A linked folder (patch 0021), by the same words.
    os.makedirs(f"{m.home}/files/Downloads/proj", exist_ok=True)
    open(f"{m.home}/files/Downloads/proj/mark", "w").close()

    def linked(yes, *args, app="Linked"):
        m.services.yes, m.services.asked = yes, None
        r = m.run("run", "--user", "--no-a11y-bus", "--no-documents-portal", *args,
                  f"org.rouge.Folders.{app}", "-c", PROBE + MOUNTED + "true")
        seen = dict(l.split("=", 1) for l in r.stdout.splitlines())
        seen.pop("top", None)
        return {k.lstrip("/"): v for k, v in seen.items()}

    m.start("Linked", [])
    m.link("Linked", "Secret")
    check("linked: given", linked([]), {"Secret": "w"})
    os.symlink("/tmp", f"{m.home}/files/Secret/.h")
    check("linked: a no to a hidden name below, a link now", linked([], "--nofilesystem=~/files/Secret/.h"), {})
    check("linked: a no by another name of the home", linked([], f"--nofilesystem={m.work}/alias/files/Secret"), {})
    os.unlink(f"{m.home}/files/Secret/.h")
    m.link("Linked", "Downloads/proj")
    check("linked: alone it is mounted", linked([]), {"mounted": "proj"})
    check("linked: inside a given one it is not mounted again", linked([down]), {"Downloads": "w"})
    check("linked: inside one given to read it is", linked([ro("xdg-download")]), {"Downloads": "r", "mounted": "proj"})

    # The person's folder linked whole, with a given one inside it. A link to
    # all of it is left out where an override says anything of ~/files, so this
    # one is of an app whose package names it, with no override.
    m.run("override", "--user", "--reset")
    m.start("LinkedAll", [])
    m.link("LinkedAll", "")
    for _ in range(2):
        seen = linked([down], app="LinkedAll")
    check("linked whole: it is mounted", seen.get("Downloads"), "w")
    home = f"{m.home}/apps/org.rouge.Folders.LinkedAll/home"
    check("linked whole, over two starts: nothing is set aside", [n for n in os.listdir(home) if "set-aside" in n], [])
    m.run("override", "--user", "--nofilesystem=host:reset", "--filesystem=~/files")

    # A directory above the home, by another name (as /home is where it is a
    # link).
    os.symlink(m.work, f"{m.work}-up")
    up = f"{m.work}-up"
    not_given("a no to what is above the home, by another name", "Down", [down], f"--nofilesystem={up}")
    saw("read only above the home, by another name", "Down", [down], {"Downloads": "r"}, f"--filesystem={up}:ro")
    m.link("Linked", "Secret")
    check("linked: a no above the home, by another name", linked([], f"--nofilesystem={up}"), {})
    check("linked: read only above takes nothing", linked([], f"--filesystem={up}:ro"), {"Secret": "w"})
    os.unlink(up)

    # What the app saved in its own home where the person's folder now goes is
    # set aside, not hidden.
    own = f"{m.home}/apps/org.rouge.Folders.Down/home"
    shutil.rmtree(f"{own}/files", ignore_errors=True)
    os.makedirs(f"{own}/files")
    open(f"{own}/files/saved", "w").close()
    saw("with something of its own there", "Down", [down], {"Downloads": "w"})
    check("what the app had is set aside", sorted(os.path.relpath(os.path.join(d, n), own)
          for d, _, names in os.walk(own) for n in names if n == "saved") != ["files/saved"]
          and any("saved" in names for _, _, names in os.walk(own)), True)

    os.rename(f"{m.home}/files/Downloads", f"{m.home}/files/Downloads.was")
    saw("a folder that is not there", "Down", [down], {})
    check("it is not made", os.path.lexists(f"{m.home}/files/Downloads"), False)
    check("info says it is hidden", m.access("Down", "Downloads"), "hidden")
    os.symlink("Secret", f"{m.home}/files/Downloads")
    saw("a link in its place", "Down", [down], {})
    os.unlink(f"{m.home}/files/Downloads")
    os.symlink(f"{m.home}/files", f"{m.home}/files/Downloads")
    saw("a link that leads to all", "Down", [down], {})
    m.person()
    os.rename(f"{m.home}/files/Documents", f"{m.home}/files/Documents.was")
    os.symlink("Secret", f"{m.home}/files/Documents")
    saw("a link on the way", "Inner", [zoom], {})


def user_dirs(m):
    """Patch 0026: with single folders an app is told each standard folder's
    own place, whatever the person's file says; with all of them it is shown
    the person's file."""
    files = f"{m.home}/files"
    theirs = f"{m.home}/.config/user-dirs.dirs"
    m.person()
    for name in ("Videos", "Music"):
        os.makedirs(f"{files}/{name}", exist_ok=True)
    os.makedirs(os.path.dirname(theirs), exist_ok=True)
    with open(theirs, "w") as f:
        f.write(PERSONS_DIRS)
    videos = "folder:rw:xdg-videos"
    ours = {k: f"~/files/{v}" for k, v in (("DOCUMENTS", "Documents"), ("DOWNLOAD", "Downloads"),
            ("PICTURES", "Pictures"), ("MUSIC", "Music"), ("VIDEOS", "Videos"), ("DESKTOP", "Desktop"),
            ("PROJECTS", "Projects"))} | {"TEMPLATES": "~/", "PUBLICSHARE": "~/"}
    persons = {k: "~/files" for k in ("PICTURES", "MUSIC", "VIDEOS", "DESKTOP")} | {
        k: ours[k] for k in ("DOCUMENTS", "DOWNLOAD", "PROJECTS", "TEMPLATES", "PUBLICSHARE")}

    def where(said):
        return {k: said.get(k) for k in KINDS}

    said = m.told("Films", [videos])
    check("user-dirs: single folders, each at its own place", where(said), ours)
    check("user-dirs: a given folder is saved in, one not given is not", (said["saved-VIDEOS"], said["saved-MUSIC"]),
          ("yes", "no"))
    check("user-dirs: what was saved is the person's", (os.path.exists(f"{files}/Videos/fg-VIDEOS"),
          os.listdir(f"{files}/Music"), os.path.exists(f"{files}/fg-VIDEOS")), (True, [], False))
    check("user-dirs: the app cannot change it", said["changed"], "no")
    with open(theirs) as f:
        check("user-dirs: the person's file is as it was", f.read(), PERSONS_DIRS)
    said = m.told("Films", ["folder:ro:xdg-videos"])
    check("user-dirs: a folder to read is named", (said["VIDEOS"], said["saved-VIDEOS"]), ("~/files/Videos", "no"))
    with open(theirs, "w") as f:
        f.write('XDG_VIDEOS_DIR="$HOME/trash"\n')
    check("user-dirs: the person's file is not read", where(m.told("Films", [videos])), ours)
    os.unlink(theirs)
    check("user-dirs: told with no file of the person's", where(m.told("Films", [videos])), ours)
    with open(theirs, "w") as f:
        f.write(PERSONS_DIRS)
    for name, app, yes in (("a yes to all", "Films", ["files"]), ("all to read", "WideRo", ["folder:ro:files", "folder:rw:xdg-download"])):
        check(f"user-dirs: {name}, the person's file", where(m.told(app, yes)), persons)
    said = m.told("Films", [])
    check("user-dirs: no folder given, nothing told", where(said), {k: "untold" for k in KINDS})
    os.unlink(theirs)
    m.person()


def shells(m):
    """A linked app's SHELL and what comes with it (patch 0024)."""
    def seen(app, *args):
        m.services.yes, m.services.asked = [], None
        r = m.run("run", "--user", "--no-a11y-bus", "--no-documents-portal", *args, app, "-c", SHELL_PROBE)
        return dict(l.split("=", 1) for l in r.stdout.splitlines())

    given = {"SHELL": SHELL_IN_APP, "ZED": "unset", "file": "there"}
    plain = {"SHELL": "/bin/sh", "ZED": "unset"}
    for app in SHELL_APPS:
        m.start_any(app)
        check(f"shell: {app} with no link", seen(app), plain if app != OWN else plain | {"SHELL": "/usr/bin/packages"})
    for app in SHELL_APPS:
        m.link(None, id=app)
    check("shell: a linked app", seen(EDITOR), given)
    check("shell: Zed's own switch with it", seen(ZED), given | {"ZED": "1"})
    check("shell: the package's SHELL wins", seen(OWN), given | {"SHELL": "/usr/bin/packages"})
    check("shell: an app that asks for no host commands", seen(QUIET), plain)
    check("shell: the person's no to host commands", seen(EDITOR, "--no-talk-name=org.freedesktop.Flatpak"), plain)
    check("shell: a sub-sandbox", seen(ZED, "--sandbox"), plain)
    check("shell: the command line's SHELL wins", seen(EDITOR, "--env=SHELL=/usr/bin/mine")["SHELL"], "/usr/bin/mine")
    check("shell: the command line's no SHELL wins", seen(EDITOR, "--unset-env=SHELL")["SHELL"] != SHELL_IN_APP, True)
    check("shell: the command line's word of Zed's switch wins",
          seen(ZED, "--env=ZED_FLATPAK_NO_ESCAPE=0")["ZED"], "0")
    m.run("override", "--user", "--env=SHELL=/usr/bin/persons", EDITOR)
    check("shell: the person's override wins", seen(EDITOR)["SHELL"], "/usr/bin/persons")
    m.run("override", "--user", "--reset", EDITOR)

    # The whole way at a terminal, and without one.
    ours, theirs = os.openpty()
    args = [m.flatpak, "run", "--user", "--no-a11y-bus", "--no-documents-portal", EDITOR, "-c", '"$SHELL" -c "a  b"']
    ran = subprocess.Popen(args, env=m.env, stdin=theirs, stdout=theirs, stderr=theirs, start_new_session=True)
    os.close(theirs)
    heard = b""
    while True:
        try:
            more = os.read(ours, 4096)
        except OSError:
            break
        if not more:
            break
        heard += more
    ran.wait(timeout=60)
    os.close(ours)
    check("shell: at a terminal it asks the computer, the words kept",
          all(w in heard.decode() for w in ("<spawn><--host><--watch-bus><--env=TERM=", "<sh><-c><a  b>")), True)
    r = m.run("run", "--user", "--no-a11y-bus", "--no-documents-portal", EDITOR, "-c", '"$SHELL" -c "echo in-the-app"')
    check("shell: without one it is the app's", r.stdout.strip(), "in-the-app")

    for name, wrong in (("Don't Link", {"refused": "true"}), ("another install", {"install": "1-1"}),
                        ("no environment left", {"environments": ""})):
        m.link(None, id=ZED, **wrong)
        check(f"shell: {name}", seen(ZED), plain)
    m.link(None, id=ZED)
    account = f"{ACCOUNTS}/{os.getuid()}.json"

    def dev(on):
        subprocess.run(["sudo", "-n", "tee", account], check=True, stdout=subprocess.DEVNULL,
                       input=json.dumps({"accounts": [{"own": True, "dev_mode": on}]}), text=True)

    dev(False)
    check("shell: dev mode off", seen(ZED), plain)
    dev(True)
    subprocess.run(["sudo", "-n", "rm", SHELL_PROGRAM], check=True)
    check("shell: an image without the program", seen(ZED), plain)


PORTAL = "/usr/libexec/xdg-document-portal"
# Asks the documents portal to give an app a file, as a file chooser does, on a
# bus of its own. It gives no document for a file that the app sees already.
CLIENT = """
import os, subprocess, sys, time
from gi.repository import Gio, GLib
portal = subprocess.Popen([sys.argv[1]])
bus = Gio.bus_get_sync(Gio.BusType.SESSION)
name = "org.freedesktop.portal.Documents"
for _ in range(200):
    if bus.call_sync("org.freedesktop.DBus", "/org/freedesktop/DBus", "org.freedesktop.DBus", "NameHasOwner",
                     GLib.Variant("(s)", (name,)), None, 0, -1, None).unpack()[0]:
        break
    time.sleep(0.05)
for how, path in zip(sys.argv[3::2], sys.argv[4::2]):
    fds = Gio.UnixFDList()
    i = fds.append(os.open(path, os.O_PATH))
    ids = bus.call_with_unix_fd_list_sync(name, "/org/freedesktop/portal/documents", name, "AddFull",
        GLib.Variant("(ahusas)", ([i], 4, sys.argv[2], how.split(","))), None, 0, -1, fds, None)[0].unpack()[0]
    print("document" if ids[0] else "seen")
portal.terminate()
"""


def portal(m):
    """What the documents portal makes of "flatpak info --file-access"."""
    if not os.path.exists(PORTAL) or not shutil.which("dbus-run-session"):
        print("not run: the documents portal (it is not on this machine)")
        return
    os.makedirs(f"{m.work}/bin")
    with open(f"{m.work}/bin/flatpak", "w") as f:
        f.write(f'#!/bin/sh\nexec {m.flatpak} "$@"\n')
    os.chmod(f"{m.work}/bin/flatpak", 0o755)
    env = m.env | {"PATH": f"{m.work}/bin:{m.env['PATH']}"}

    def given(yes, *asks):
        m.start("Down", yes)
        args = [w for how, p in asks for w in (how, f"{m.home}/files/{p}")]
        r = subprocess.run(["dbus-run-session", "--", sys.executable, "-I", "-c", CLIENT, PORTAL,
                            "org.rouge.Folders.Down", *args], env=env, capture_output=True, text=True, timeout=60)
        return r.stdout.split() or r.stderr[-600:]

    both = [("read,write", "Downloads/mark"), ("read", "Secret/mark")]
    check("portal: the folder is seen, the rest is not", given(["folder:rw:xdg-download"], *both), ["seen", "document"])
    check("portal: read only is not enough to write",
          given(["folder:ro:xdg-download"], ("read", "Downloads/mark"), ("read,write", "Downloads/mark")),
          ["seen", "document"])
    check("portal: nothing said, nothing seen", given([], *both), ["document", "document"])


def before(m):
    """A Flatpak from before folders had words (an image gone back to), with
    what a newer one kept: nothing, never everything."""
    down = "folder:rw:xdg-download"
    for app, yes in [("Down", [down]), ("Down", ["folder:ro:files", down]), ("Wide", [down])]:
        check(f"before: {app} with {yes}", m.start(app, yes)[0], {})
        check("before: asked as before", m.services.words, ["files"])
    check("before: info says it is hidden", m.access("Down", "Downloads"), "hidden")


def main():
    if sys.argv[1] == "--inside":
        m = Machine(sys.argv[2], sys.argv[3])
        if os.path.basename(sys.argv[3]).endswith("-before"):
            before(m)
        else:
            tests(m)
            user_dirs(m)
            portal(m)
            shells(m)
        sys.exit(f"{len(FAILED)} failed" if FAILED else 0)
    if sys.argv[1] == "--root":
        enter(sys.argv[2], sys.argv[3])
    flatpak = os.path.abspath(sys.argv[1])
    work = os.path.abspath(sys.argv[2] if len(sys.argv) > 2 else os.path.expanduser("~/flatpak-folders-test"))
    os.execvp("sudo", ["sudo", "unshare", "-m", sys.executable, "-I", os.path.abspath(__file__), "--root", flatpak, work])


if __name__ == "__main__":
    main()
