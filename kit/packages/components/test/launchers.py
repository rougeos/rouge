#!/usr/bin/env python3
"""Standard launchers and an installed app of ours (T1315), in the shard's session and its bus.

The app's desktop entry and unit are the ones `kit-react service-files` writes; the launchers are
the system's own `gio` and `xdg-open`, each run from a script that ends at once; the user manager,
which the container runs none of, is launches.py's stand-in, running the unit's ExecStart. A bus
service file runs the same for a launcher that calls the bus, as systemd activation would.

- **window**: `gio launch` of the entry, and `xdg-open` of a folder, open the app's window, ROUNDS
  times each: with the app running (its window closed) and not running.
- **given**: a file, a folder and a link, with odd characters in the name, reach the app whole, by
  `gio launch`, `gio open` and `xdg-open`.
- **ours**: a file opened by our own library (`openFile`) still reaches the app by the bus: the
  entry's program is not run for it.

Linux:

    python3 packages/components/test/launchers.py

Each check prints PASS or FAIL with what it saw; the exit status is the number of failures."""
import json, os, shlex, shutil, signal, subprocess, sys, tempfile, time, urllib.parse

HERE = os.path.dirname(os.path.abspath(__file__))
KIT = os.path.abspath(os.path.join(HERE, "..", "..", ".."))
sys.path.insert(0, HERE)
sys.path.insert(0, os.path.join(KIT, "tests", "lib"))
from checks import check, failures, not_judged  # noqa: E402
from kitapp import CLI, NODE, PAINTER_ENV, window_rect  # noqa: E402
from compositor import wait_for  # noqa: E402
from lifetime import sway_close  # noqa: E402
from launches import BUNDLE, Manager, owner_pid  # noqa: E402

ROUNDS = 10
# An app takes 10 calls in a second from one caller (launch::MAX_PER_SECOND), and every start here
# is in one cgroup, so counts as one. A person does not reach that; these rounds would.
APART_S = 0.15
KINDS = ["inode/directory", "text/plain"]
# Two apps of the image: one that opens files, and one that takes links too (its id is the one
# that may). Both stay with no window, so that a window that opens is the launch's.
FILES = {"id": "com.rougeos.test.Launches", "name": "Files", "opens": KINDS, "runsWithoutWindow": True}
SETTINGS = {"id": "com.rougeos.Settings", "name": "Settings", "opens": KINDS, "links": ["rouge-settings"], "runsWithoutWindow": True}
# One that opens in one place only, as Files does: its caller is to hear a refusal (D504).
WITHIN = {"id": "com.rougeos.test.LaunchesWithin", "name": "Within", "opens": KINDS, "opensWithin": "home", "runsWithoutWindow": True}
ODD = "a b;'\"$(x) %é#?.txt"
LINK = "rouge-settings:apps.defaults?kind=a%20b&y=$(z)"


class Installed:
    """An app as the image has it: its entry and unit from service-files, and what they run."""

    def __init__(self, work, kit, share, units, manager):
        self.id, self.manager = kit["id"], manager
        self.dir = os.path.join(work, self.id)
        os.makedirs(self.dir)
        with open(os.path.join(self.dir, "package.json"), "w") as f:
            json.dump({"name": "launchers", "private": True, "kit": kit}, f)
        self.out, self.runs = os.path.join(self.dir, "launches.jsonl"), os.path.join(self.dir, "runs")
        self.err = os.path.join(self.dir, "app.err")
        # The installed launcher: every start the entry or the unit makes goes through it.
        launcher = self.script("kit-react", f"""printf '%s\\n' "$*" >> {shlex.quote(self.runs)}
export LAUNCHES_OUT={shlex.quote(self.out)} KIT_TEST_IMAGE_UNITS={shlex.quote(units)} KIT_TEST_OWNER_UNCHECKED=1 RUNE_CPU_FIRST=only
unset KIT_NEW_INSTANCE
exec {shlex.quote(NODE)} {shlex.quote(CLI)} "$@" 2>>{shlex.quote(self.err)}
""")
        made = os.path.join(self.dir, "made")
        subprocess.run([NODE, CLI, "service-files", "--installed", self.dir, "--bundle", BUNDLE, "--launcher", launcher, "--out", made], cwd=self.dir, check=True, capture_output=True)
        self.entry = os.path.join(share, "applications", self.id + ".desktop")
        with open(os.path.join(made, "applications", self.id + ".desktop")) as f, open(self.entry, "w") as to:
            to.write(f.read())
        unit = f"app-{self.id}.service"
        with open(os.path.join(made, "systemd", "user", unit)) as f:
            start = next(l for l in f.read().splitlines() if l.startswith("ExecStart=")).split("=", 1)[1]
        open(os.path.join(units, unit), "w").close()
        self.unit = self.script("unit.sh", f"export KIT_TEST_OWN_UNIT=1\nexec {start}\n")
        services = os.path.join(os.environ["XDG_RUNTIME_DIR"], "dbus-1", "services")
        os.makedirs(services, exist_ok=True)
        self.service = os.path.join(services, self.id + ".service")
        with open(self.service, "w") as f:
            f.write(f"[D-BUS Service]\nName={self.id}\nExec={self.unit}\n")
        self.units_run = []

    def script(self, name, body):
        """A script that runs `body` with this session's variables, whatever starts it."""
        path = os.path.join(self.dir, name)
        keep = ("WAYLAND_DISPLAY", "XDG_RUNTIME_DIR", "DBUS_SESSION_BUS_ADDRESS", "SWAYSOCK", "PATH", "HOME")
        with open(path, "w") as f:
            f.write("#!/bin/sh\n" + "".join(f"export {k}={shlex.quote(os.environ.get(k, ''))}\n" for k in keep) + body)
        os.chmod(path, 0o755)
        return path

    def serve(self):
        """The stand-in manager starts this app's unit from now on."""
        self.manager.on_start = lambda n: self.units_run.append(subprocess.Popen([self.unit], stdout=subprocess.DEVNULL))

    def events(self, kind):
        try:
            return [e for e in (json.loads(l) for l in open(self.out) if l.strip()) if e.get("event") == kind]
        except (OSError, ValueError):  # not written yet, or half a line
            return []

    def said(self):
        try:
            return open(self.err, errors="replace").read()[-600:]
        except OSError:
            return ""

    def ran(self):
        try:
            # A name that is not UTF-8 is among the arguments.
            return open(self.runs, errors="surrogateescape").read().splitlines()
        except OSError:
            return []

    def close_window(self):
        pid = owner_pid(self.id)
        if pid and window_rect(pid) is not None:
            sway_close(pid)
            wait_for(lambda: window_rect(pid) is None, 10, 0.02)

    def quit(self):
        pid = owner_pid(self.id)
        if pid:
            os.kill(pid, signal.SIGTERM)
        wait_for(lambda: owner_pid(self.id) is None, 10, 0.02)


def main():
    # In an OrbStack machine that is a bridge to the Mac it runs on: it would open these files there.
    opener = shutil.which("xdg-open")
    if opener and os.path.realpath(opener).startswith("/opt/orbstack-guest/"):
        not_judged("launchers", "xdg-open here opens on the Mac that runs this machine: run it in a container or on Actions", opener)
        return 0
    work = tempfile.mkdtemp(prefix="kit-launchers-", dir="/tmp")
    share, units, config = (os.path.join(work, d) for d in ("share", "units", "config"))
    for d in (os.path.join(share, "applications"), os.path.join(share, "mime"), units, config):
        os.makedirs(d)
    # Not under /tmp: a file of a temporary folder is given to no app by our own library.
    saved = os.path.join(KIT, "tests", "results", "launchers")
    os.makedirs(os.path.join(saved, ODD + ".d"), exist_ok=True)
    text, folder = os.path.join(saved, ODD), os.path.join(saved, ODD + ".d")
    raw = os.fsencode(saved) + b"/caf\xe9.txt"
    for name in (text, raw):
        with open(name, "w") as f:
            f.write("a\n")
    with open(os.path.join(share, "mime", "globs2"), "w") as f:
        f.write("50:text/plain:*.txt\n")
    with open(os.path.join(config, "mimeapps.list"), "w") as f:
        f.write(f"[Default Applications]\ninode/directory={FILES['id']}.desktop\ntext/plain={FILES['id']}.desktop\nx-scheme-handler/rouge-settings={SETTINGS['id']}.desktop\n")
    manager = Manager()
    apps = []
    env = {k: v for k, v in os.environ.items() if k != "KIT_NEW_INSTANCE"}
    env.update(XDG_DATA_HOME=share, XDG_CONFIG_HOME=config, XDG_CURRENT_DESKTOP="Rouge")

    def launcher(*argv):
        """From a script that ends once the launcher returns: its status and what it said."""
        p = subprocess.run(["sh", "-c", '"$@" >/dev/null 2>&1; exit $?', "sh", *argv], env=env, timeout=30)
        return p.returncode

    try:
        files, settings, within = (Installed(work, kit, share, units, manager) for kit in (FILES, SETTINGS, WITHIN))
        apps = [files, settings, within]
        subprocess.run(["gdbus", "call", "--session", "--dest", "org.freedesktop.DBus", "--object-path", "/org/freedesktop/DBus",
                        "--method", "org.freedesktop.DBus.ReloadConfig"], capture_output=True, timeout=10)
        check("launchers.ready", manager.owns, manager.owns)

        for name, argv in (("gio-launch", ["gio", "launch", files.entry]), ("xdg-open", ["xdg-open", folder])):
            for state in ("running", "not-running"):
                files.serve()
                files.quit()
                if state == "running":
                    # Its first window is shown before the rounds begin, or the first would count
                    # it as its own.
                    before = len(files.events("shown"))
                    launcher("gio", "launch", files.entry)
                    wait_for(lambda: len(files.events("shown")) > before, 20, 0.02)
                    wait_for(lambda: owner_pid(files.id) and window_rect(owner_pid(files.id)), 5, 0.02)
                rounds = []
                for _ in range(ROUNDS):
                    files.close_window() if state == "running" else files.quit()
                    time.sleep(APART_S)
                    before, t = len(files.events("shown")), time.monotonic()
                    status = launcher(*argv)
                    shown = wait_for(lambda: len(files.events("shown")) > before, 8, 0.01)
                    ms = round((time.monotonic() - t) * 1000)
                    window = shown and wait_for(lambda: owner_pid(files.id) and window_rect(owner_pid(files.id)), 5, 0.02)
                    # An app that was not running is in its own unit: what the manager started.
                    if window and state == "not-running":
                        window = owner_pid(files.id) == files.units_run[-1].pid
                    rounds.append({"status": status, "ms": ms if window else None})
                    if not window:
                        # One that opens nothing opens nothing ten times: said once.
                        break
                opened = sum(r["ms"] is not None for r in rounds)
                check(f"launchers.window.{name}.{state}", opened == ROUNDS and all(r["status"] == 0 for r in rounds),
                      {"windows": f"{opened}/{ROUNDS}", "ms": [r["ms"] for r in rounds], "stderr": None if opened == ROUNDS else files.said()})

        bytes_of = lambda p: {"type": "Buffer", "data": list(p)}
        cases = [
            ("gio-launch.file", files, ["gio", "launch", files.entry, text], {"kind": "open", "paths": [text]}),
            ("gio-launch.not-utf8", files, ["gio", "launch", files.entry, os.fsdecode(raw)], {"kind": "open", "paths": [bytes_of(raw)]}),
            ("gio-launch.two", files, ["gio", "launch", files.entry, text, folder], {"kind": "open", "paths": [text, folder]}),
            ("gio-open.file", files, ["gio", "open", text], {"kind": "open", "paths": [text]}),
            ("xdg-open.file", files, ["xdg-open", text], {"kind": "open", "paths": [text]}),
            ("xdg-open.folder", files, ["xdg-open", folder], {"kind": "open", "paths": [folder]}),
            ("gio-open.link", settings, ["gio", "open", LINK], {"kind": "link", "uri": LINK}),
            ("gio-launch.link", settings, ["gio", "launch", settings.entry, LINK], {"kind": "link", "uri": LINK}),
            ("xdg-open.link", settings, ["xdg-open", LINK], {"kind": "link", "uri": LINK}),
            # The entry that takes addresses takes files all the same.
            ("gio-launch.file-by-uris", settings, ["gio", "launch", settings.entry, text], {"kind": "open", "paths": [text]}),
            ("uri.file", settings, ["gio", "launch", settings.entry, "file://" + urllib.parse.quote(folder)], {"kind": "open", "paths": [folder]}),
        ]
        for name, app, argv, wanted in cases:
            app.serve()
            before = len(app.events("launch"))
            status = launcher(*argv)
            wait_for(lambda: len(app.events("launch")) > before, 8, 0.02)
            got = [e["launch"] for e in app.events("launch")[before:]]
            # A start that was not running may be handed an activate by its unit first.
            check(f"launchers.given.{name}", status == 0 and got[-1:] == [wanted], {"status": status, "got": got, "wanted": wanted, "stderr": None if got[-1:] == [wanted] else app.said()})

        # An address the app does not take is refused in words, with a failing code: never dropped.
        for name, address, words in (("link-of-another-scheme", "other-scheme:x", "only local file: URIs"), ("file-of-another-host", "file://elsewhere/tmp", "only local file: URIs")):
            settings.serve()
            before = len(settings.events("launch"))
            p = subprocess.run(["sh", "-c", f"{shlex.quote(os.path.join(settings.dir, 'kit-react'))} start --app {shlex.quote(settings.dir)} --bundle {shlex.quote(BUNDLE)} --uris {shlex.quote(address)}"], env=env, timeout=30)
            err = settings.said()
            check(f"launchers.refused.{name}", p.returncode == 1 and words in err and len(settings.events("launch")) == before, {"status": p.returncode, "stderr": err[-300:]})

        # gio waits for the answer of an app it calls on the bus, and ends with it.
        within.serve()
        with open(os.path.join(config, "mimeapps.list"), "r+") as f:
            saved_defaults = f.read()
            f.seek(0)
            f.write(saved_defaults.replace(f"inode/directory={FILES['id']}", f"inode/directory={WITHIN['id']}"))
        p = subprocess.run(["gio", "open", "/usr"], env=env, capture_output=True, text=True, timeout=60)
        check("launchers.refused.outside-home", p.returncode != 0 and "opens only what is in Files" in p.stderr and within.events("launch") == [],
              {"status": p.returncode, "stderr": p.stderr[-300:], "got": within.events("launch")})
        with open(os.path.join(config, "mimeapps.list"), "w") as f:
            f.write(saved_defaults)

        files.serve()
        before, ran = len(files.events("launch")), files.ran()
        code = f"""import {{ openFile }} from {json.dumps("file://" + os.path.join(KIT, "packages", "apps", "src", "index.ts"))};
            console.log((await openFile({json.dumps(text)})).kind); process.exit(0);"""
        p = subprocess.run([NODE, "--input-type=module", "-e", code], capture_output=True, text=True, timeout=60,
                           env=dict(env, KIT_TEST_IMAGE_UNITS=units, KIT_TEST_IMAGE_SHARE=share, KIT_TEST_MIME_DIR=os.path.join(share, "mime"),
                                    KIT_TEST_OWN_FOLDER=os.path.join(work, "temporary"), KIT_TEST_OWNER_UNCHECKED="1"))
        wait_for(lambda: len(files.events("launch")) > before, 8, 0.02)
        got = [e["launch"] for e in files.events("launch")[before:]]
        more = files.ran()[len(ran):]
        check("launchers.ours.by-bus", p.stdout.strip() == "delivered" and got == [{"kind": "open", "paths": [text]}] and more == [],
              {"answer": p.stdout.strip() or p.stderr[-400:], "got": got, "program_run": more})
    finally:
        for app in apps:
            app.quit()
            os.remove(app.service)
            for unit in app.units_run:
                if unit.poll() is None:
                    unit.kill()
        manager.close()
    print(f"{len(failures)} failures", flush=True)
    return len(failures)


if __name__ == "__main__":
    sys.exit(main())
