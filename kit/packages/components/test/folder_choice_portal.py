"""`chooseFolder` and `folderChooser` (T2943) end to end: the app's call, the real portal front end, the
desktop's portal service and the framework's half of Files (packages/apps/test/files.mjs, which shows
no dialog and does what the request's title says). The rig is that of desktop/portal/test/dialogs.py.
The app is folder_choice_asker.mjs.

- `portal.available`: no portal, a portal with no service for file dialogs, one with it; the first
  question starts the portal, and no question starts Files.
- `portal.chosen`: a folder, from a title and a start; its path as it is on the disk.
- `portal.canceled`, `.given-up`: the person's cancel; the app's, which takes the dialog away.
- `portal.files-ends`, `.front-ends`: Files, then the front end, killed with the dialog up: `unavailable`,
  and the next call works.
- `portal.off`: a desktop without file dialogs, as the image is: `unavailable` at once.

Linux:

    python3 -I packages/components/test/folder_choice_portal.py ROUGE_PORTAL_PROGRAM"""
import json, os, shutil, signal, subprocess, sys, tempfile, threading, time
from pathlib import Path

HERE = os.path.dirname(os.path.abspath(__file__))
KIT = os.path.abspath(os.path.join(HERE, "..", "..", ".."))
sys.path.insert(0, os.path.join(KIT, "..", "desktop", "portal", "test"))
from check import FRONT, FRONT_ENDS, SETTINGS, Bus, check, failures, until  # noqa: E402
from dialogs import CHOOSER, FILES, Desk  # noqa: E402

ASKER = os.path.join(HERE, "folder_choice_asker.mjs")
FILES_HALF = f"{shutil.which('node')} {os.path.join(KIT, 'packages', 'apps', 'test', 'files.mjs')}"


class App:
    """The asking app: a line in for each thing to do, a line out for each answer."""

    def __init__(self, desk):
        self.desk, self.lines = desk, []
        env = {**os.environ, "DBUS_SESSION_BUS_ADDRESS": desk.bus.address, "XDG_RUNTIME_DIR": str(desk.work / "run"), "HOME": str(desk.work / "home")}
        self.p = subprocess.Popen(["node", ASKER], env=env, stdin=subprocess.PIPE, stdout=subprocess.PIPE, text=True)
        threading.Thread(target=lambda: [self.lines.append(json.loads(line)) for line in self.p.stdout], daemon=True).start()

    def say(self, **command):
        self.p.stdin.write(json.dumps(command) + "\n")
        self.p.stdin.flush()

    def hear(self, key, within=20):
        def heard():
            return next((i for i, line in enumerate(self.lines) if key in line), None) is not None

        if not self.desk.until(heard, within):
            return None
        return self.lines.pop(next(i for i, line in enumerate(self.lines) if key in line))[key]

    def choose(self, title, folder=None):
        self.say(choose={"title": title, "folder": folder})

    def end(self):
        self.p.kill()
        self.p.wait()


def dialogs_of(desk):
    """The requests that Files has been given, and how each ended."""
    lines = [json.loads(line) for line in desk.log().splitlines() if line.startswith("{")]
    return [line["request"] for line in lines if "request" in line], [line["ended"] for line in lines if "ended" in line]


def run(program, front_end, work):
    desk = Desk(Path(work).resolve(), program, front_end, FILES_HALF)
    app = App(desk)
    try:
        app.say(follow=True)
        first = app.hear("available")
        has_files = desk.bus.call("org.freedesktop.DBus", "org.freedesktop.DBus", "NameHasOwner", __import__("gi.repository.GLib", fromlist=["Variant"]).Variant("(s)", (FILES,)), path="/org/freedesktop/DBus")[0]
        check("portal.available", first is True and not has_files, (first, has_files))

        home = desk.work / "home/files"
        (home / "Photos a%20 é").mkdir(parents=True)
        app.choose(json.dumps(["Photos a%20 é"]), str(home))
        answer = app.hear("answer")
        check("portal.chosen", answer == {"kind": "chosen", "folder": str(home / "Photos a%20 é")}, answer)
        requests, _ = dialogs_of(desk)
        said = requests[-1]
        check("portal.chosen.request", (said["picks"], said["allowsSeveral"], said.get("folder")) == ("folders", False, str(home)), said)

        app.choose("cancel")
        answer = app.hear("answer")
        check("portal.canceled", answer == {"kind": "canceled"}, answer)

        ended = len(dialogs_of(desk)[1])
        app.choose("wait")
        desk.until(lambda: len(dialogs_of(desk)[0]) == 3, 20)
        app.say(giveUp=True)
        answer = app.hear("answer")
        told = desk.until(lambda: dialogs_of(desk)[1][ended:] == ["by the desktop"])
        check("portal.given-up", answer == {"kind": "canceled"} and told, (answer, dialogs_of(desk)[1][ended:]))

        app.choose("wait")
        desk.until(lambda: len(dialogs_of(desk)[0]) == 4, 20)
        os.kill(desk.bus.pid(FILES), signal.SIGKILL)
        answer = app.hear("answer")
        check("portal.files-ends", answer == {"kind": "unavailable"}, answer)
        desk.wait(1.5)  # the service serves an app once a second
        app.choose(json.dumps(["Photos a%20 é"]), str(home))
        answer = app.hear("answer")
        check("portal.files-ends.next", bool(answer) and answer["kind"] == "chosen", answer)

        desk.wait(1.5)
        app.choose("wait")
        desk.until(lambda: len(dialogs_of(desk)[0]) == 6, 20)
        os.kill(desk.bus.pid(FRONT), signal.SIGKILL)
        answer = app.hear("answer")
        check("portal.front-ends", answer == {"kind": "unavailable"}, answer)
        desk.wait(1.5)
        app.choose(json.dumps(["Photos a%20 é"]), str(home))
        answer = app.hear("answer")
        again = app.hear("available", 3)
        check("portal.front-ends.next", bool(answer) and answer["kind"] == "chosen" and again is None, (answer, again))
    finally:
        app.end()
        desk.bus.close()
        if failures:
            print("the programs' log\n" + desk.log()[-3000:], flush=True)


def without_dialogs(program, front_end, work):
    """As the image is today: the front end has the settings from our service, and no file chooser."""
    work = Path(work).resolve()
    bus = Bus(work, program, front_end, (SETTINGS,))
    desk = type("Waits", (), {"bus": bus, "work": work, "until": staticmethod(until)})()
    app = App(desk)
    try:
        app.say(follow=True)
        available = app.hear("available")
        began = time.monotonic()
        app.choose("cancel")
        answer = app.hear("answer")
        check("portal.off", available is False and answer == {"kind": "unavailable"} and time.monotonic() - began < 3, (available, answer))
    finally:
        app.end()
        bus.close()


def no_portal(work):
    bus = subprocess.Popen(["dbus-daemon", f"--address=unix:path={work}/bus", "--config-file=" + conf(work), "--nofork", "--print-address"], stdout=subprocess.PIPE, text=True)
    try:
        address = bus.stdout.readline().strip()
        desk = type("Waits", (), {"bus": type("Address", (), {"address": address})(), "work": Path(work), "until": staticmethod(until)})()
        app = App(desk)
        app.say(follow=True)
        available = app.hear("available")
        began = time.monotonic()
        app.choose("cancel")
        answer = app.hear("answer")
        check("portal.none", available is False and answer == {"kind": "unavailable"} and time.monotonic() - began < 3, (available, answer))
        app.end()
    finally:
        bus.kill()


def conf(work):
    path = os.path.join(work, "bus.conf")
    Path(path).write_text(f'<busconfig><type>session</type><listen>unix:path={work}/bus</listen><auth>EXTERNAL</auth>'
                          '<policy context="default"><allow send_destination="*" eavesdrop="true"/><allow eavesdrop="true"/><allow own="*"/></policy></busconfig>')
    return path


def main():
    program = Path(sys.argv[1]).resolve()
    front_end = next(path for path in FRONT_ENDS if os.access(path, os.X_OK))
    subprocess.run([front_end, "--version"], check=False)
    for step in (lambda work: run(program, front_end, work), lambda work: without_dialogs(program, front_end, work), no_portal):
        with tempfile.TemporaryDirectory(prefix="kit-choose-") as work:
            step(work)
    return len(failures)


if __name__ == "__main__":
    sys.exit(main())
