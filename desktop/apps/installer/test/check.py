#!/usr/bin/env python3
"""The installer's pages against the service's stand-in (os/tests/installer-standin.py, T2445), the program
started as it ships and driven by real keys and presses. Between the two stands a relay that notes every
call, can say of the disks what the stand-in does not, and can end.

- only the stick's own start draws anything;
- the first page, then the disks with what is on each; a disk that cannot be used has no button;
- each disk's button is told to a screen reader with the disk's name and what is on it, and a new page's
  title is announced; with it, once, what the page says: what the last question erases, what the progress
  asks of the person and how it ended (T2644);
- the last question names the disk, and Return alone starts nothing;
- a disk that comes or goes asks the choice again, before the question is answered and as it is;
- Start is sent once; a program that was killed and started again shows the run and sends none;
- a Start that the service never gets gives the choice back, and one that it gets late is followed;
- every ending says what became of the disk, and a lost service says that it is not known.

Linux, after the app's build, inside a session: python3 test/check.py"""
import json, os, socket, subprocess, sys, tempfile, threading, time

HERE = os.path.dirname(os.path.abspath(__file__))
APP = os.path.dirname(HERE)
KIT = os.path.join(os.path.dirname(os.path.dirname(os.path.dirname(APP))), "kit")
STANDIN = os.path.join(os.path.dirname(KIT), "os", "tests", "installer-standin.py")
sys.path.insert(0, os.path.join(KIT, "tests", "lib"))
from atspi import Client, said  # noqa: E402
from kitapp import App, find  # noqa: E402
from checks import check, failures  # noqa: E402
from driving import click, key, wait_for  # noqa: E402
from reading import walk  # noqa: E402

BUNDLE = os.path.join(APP, "dist", "app.mjs")


class Relay:
    """The service's socket as the program has it. `calls` are the methods asked, `heard` what each was
    answered and when, `hides` the disks left out of Probe's answers, `ends` what an installation's good end
    says otherwise than the stand-in. `start_after` takes the next Start
    from the program unanswered, and gives it to the service that many seconds later, or never (inf). A caller that leaves is passed on:
    the service holds a place for each connection, and has eight."""

    def __init__(self, path, upstream):
        self.path, self.upstream = path, upstream
        self.calls, self.heard, self.hides, self.open = [], [], set(), []
        self.since = time.monotonic()
        self.start_after, self.ends = None, {}
        self.listener = socket.socket(socket.AF_UNIX)
        self.listener.bind(path)
        self.listener.listen(8)
        threading.Thread(target=self.accept, daemon=True).start()

    def accept(self):
        while True:
            try:
                caller, _ = self.listener.accept()
            except OSError:
                return
            threading.Thread(target=self.carry, args=(caller,), daemon=True).start()

    def carry(self, caller):
        said = b""
        while not said.endswith(b"\0"):
            piece = caller.recv(4096)
            if not piece:
                return
            said += piece
        method = json.loads(said[:-1])["method"].rsplit(".", 1)[1]
        self.calls.append(method)
        if method == "Start" and self.start_after is not None:
            after, self.start_after = self.start_after, None
            caller.close()
            if after == float("inf"):
                return
            time.sleep(after)
        service = socket.socket(socket.AF_UNIX)
        service.connect(self.upstream)
        service.sendall(said)
        self.open += [caller, service]
        said = [round(time.monotonic() - self.since, 1), method]
        self.heard.append(said)
        if caller.fileno() >= 0:
            threading.Thread(target=self.leave, args=(caller, service), daemon=True).start()
        rest = b""
        try:
            while piece := service.recv(65536):
                rest += piece
                *whole, rest = rest.split(b"\0")
                for message in whole:
                    answer = json.loads(message)
                    disks = answer.get("parameters", {}).get("disks")
                    if method == "Probe" and disks is not None:
                        answer["parameters"]["disks"] = [d for d in disks if d["id"] not in self.hides]
                    if method == "Watch" and answer.get("parameters", {}).get("state") == "installed":
                        answer["parameters"].update(self.ends)
                    said.append(answer.get("error") or answer.get("parameters", {}).get("state") or "answered")
                    caller.sendall(json.dumps(answer).encode() + b"\0")
        except OSError:
            pass
        if len(said) == 2:
            said.append("closed with no answer")
        caller.close()
        service.close()

    def leave(self, caller, service):
        try:
            while caller.recv(4096):
                pass
            service.shutdown(socket.SHUT_WR)
        except OSError:
            pass

    def stop(self):
        """Also a second time, after a check that ended it."""
        try:
            self.listener.shutdown(socket.SHUT_RDWR)
        except OSError:
            pass
        self.listener.close()
        for one in self.open:
            try:
                one.shutdown(socket.SHUT_RDWR)
            except OSError:
                pass


class Stick:
    """One start of the stick: the stand-in, the relay and the program."""

    def __init__(self, ending="installed", seconds=4, n=0):
        self.work = tempfile.mkdtemp(prefix="installer-")
        real = os.path.join(self.work, "service")
        self.service = subprocess.Popen([sys.executable, STANDIN, real, ending, "--seconds", str(seconds)],
                                        stdout=subprocess.DEVNULL, stderr=open(os.path.join(self.work, "service.log"), "w"))
        assert wait_for(lambda: os.path.exists(real), 100), "the stand-in did not start"
        self.relay = Relay(os.path.join(self.work, "relay"), real)
        self.n, self.a = n, None
        self.run()

    def run(self):
        self.a = App(bundle=BUNDLE, size=None, cwd=APP, n=self.n,
                     env={"ROUGE_SETUP": "stick", "ROUGE_INSTALLER_SOCKET": self.relay.path})
        self.a.wait_first_frame()
        self.a.wait_sockets()

    def has(self, id):
        return find(self.a.tree(), id) is not None

    def comes(self, id, tries=60):
        return bool(wait_for(lambda: self.has(id), tries))

    def says(self):
        return " / ".join(str(n.get("label")) for n in walk(self.a.tree()) if n.get("label"))

    def press(self, id):
        assert self.comes(id), f"no {id}: {self.says()}"
        click(self.a, id)

    def to_the_question(self, disk=11):
        self.press("installer-continue")
        self.press(f"installer-choose-{disk}")
        return self.comes("installer-confirm")

    def logged(self):
        """The program's own lines, and the stand-in's last ones."""
        ours = [l.strip() for l in open(self.a.err_path, errors="replace") if "[installer]" in l]
        theirs = open(os.path.join(self.work, "service.log"), errors="replace").read().splitlines()
        return {"heard": self.relay.heard[-12:], "program": ours[-5:], "service": theirs[-8:]}

    def starts(self):
        return self.relay.calls.count("Start")

    def stop(self):
        self.a.stop()
        self.relay.stop()
        self.service.kill()
        self.service.wait()


def assistive(is_on):
    subprocess.run([os.path.join(KIT, "tests", "lib", "session.sh"), "assistive", "on" if is_on else "off"], check=is_on, capture_output=True, timeout=10)


def heard():
    """What a screen reader is told: of each disk's button, and of a page that comes."""
    assistive(True)
    s = None
    try:
        s = Stick(seconds=8)
        reader = Client(s.a.p.pid)
        with reader.events() as events:
            s.press("installer-continue")
            wait_for(lambda: any(w.startswith("Where should Rouge go?") for w in said(events.lines)), 60)
        told = said(events.lines)
        # With the title, the disks that no key reaches, each with why it cannot be chosen.
        check("installer.heard.a-new-page-says-its-title",
              any(w.startswith("Where should Rouge go?") and "too small" in w and "STANDIN14" in w and "STANDIN11" not in w for w in told), {"told": told})
        nodes = {d: find(s.a.tree(), f"installer-choose-{d}") or {} for d in (11, 12)}
        names = {d: str(n.get("label")) for d, n in nodes.items()}
        about = str(nodes[12].get("description"))
        check("installer.heard.each-button-says-its-disk",
              names[11].startswith("Choose ") and "Empty disk" in names[11] and "Disk with other systems" in names[12]
              and all(w in about for w in ("Has Windows on it", "Has a Linux system on it", "STANDIN12")),
              {"names": names, "about": about})

        def once(event, title, words):
            """The announcements that `event` brings: one of them begins with the title and has all the words,
            and no other has any of them."""
            with reader.events() as events:
                event()
                wait_for(lambda: any(words[-1] in w for w in said(events.lines)), 200)
                time.sleep(0.5)
            told = said(events.lines)
            having = [w for w in told if any(x in w for x in words)]
            return len(having) == 1 and having[0].startswith(title) and all(x in having[0] for x in words), {"told": told}

        check("installer.heard.the-last-question-says-what-it-erases",
              *once(lambda: s.press("installer-choose-11"), "Erase this disk?",
                    ["Empty disk", "STANDIN11", "will be deleted", "start-up keys will be set"]))
        check("installer.heard.the-progress-says-what-not-to-do",
              *once(lambda: s.press("installer-erase"), "Installing Rouge", ["take the stick out"]))
        check("installer.heard.the-end-says-how-it-went",
              *once(lambda: None, "Rouge is installed", ["Take the stick out, then restart", "start-up keys are set"]))
    finally:
        if s:
            s.stop()
        assistive(False)


def not_the_stick():
    env = dict(os.environ, ROUGE_SETUP="computer")
    out = subprocess.run(["node", os.path.join(KIT, "packages", "cli", "node", "cli.mjs"), "start", "--bundle", BUNDLE],
                         cwd=APP, env=env, capture_output=True, text=True, timeout=60)
    # (The program's own line is not passed on by the command that starts it.)
    check("installer.only-the-stick-draws", out.returncode != 0 and "ended before it drew anything" in out.stderr and "first-frame" not in out.stderr,
          {"status": out.returncode, "said": out.stderr[-300:]})


def the_way():
    s = Stick(seconds=15)
    try:
        s.press("installer-continue")
        listed = s.comes("installer-disks") and s.comes("installer-disk-11")
        buttons = [s.has(f"installer-choose-{d}") for d in (11, 12, 13, 14)]
        check("installer.the-disks-with-what-is-on-them", listed and buttons == [True, True, False, False] and "Has Windows on it" in s.says() and "too small" in s.says(),
              {"buttons": buttons, "says": s.says()})
        s.press("installer-choose-12")
        asked = s.comes("installer-confirm")
        for _ in range(3):
            key("Return")
        time.sleep(1)
        check("installer.return-alone-starts-nothing", asked and s.starts() == 0 and s.has("installer-confirm") and "Disk with other systems" in s.says(),
              {"asked": asked, "starts": s.starts(), "says": s.says()})
        # A disk goes while the question stands.
        s.relay.hides = {13}
        again = s.comes("installer-disks")
        check("installer.a-changed-disk-asks-again", again and not s.has("installer-confirm") and "not as they were" in s.says() and s.starts() == 0,
              {"again": again, "says": s.says()})
        # One goes between two looks, just before the answer.
        s.press("installer-choose-11")
        s.comes("installer-confirm")
        s.relay.hides = set()
        s.press("installer-erase")
        again = s.comes("installer-disks")
        check("installer.no-start-on-disks-that-changed", again and s.starts() == 0, {"again": again, "starts": s.starts(), "says": s.says()})
        s.press("installer-choose-11")
        s.press("installer-erase")
        running = s.comes("installer-progress")
        before = {"log": s.logged(), "says": s.says()}
        s.a.p.kill()
        s.a.p.wait()
        s.a.stop()
        s.run()
        # The run is long enough to be going on still: its page, not an ending's.
        joined = s.comes("installer-progress")
        done = s.comes("installer-installed", 200)
        check("installer.started-again-joins-and-starts-nothing", running and joined and done and s.starts() == 1,
              {"running": running, "joined": joined, "done": done, "starts": s.starts(), "says": s.says(), "before": before})
    finally:
        s.stop()


def ending(name, ending, words):
    s = Stick(ending=ending, seconds=3)
    try:
        s.to_the_question()
        s.press("installer-erase")
        done = s.comes("installer-failed", 200)
        check(name, done and all(w in s.says() for w in words) and s.starts() == 1, {"done": done, "starts": s.starts(), "says": s.says()})
    finally:
        s.stop()


def start_up_keys():
    """Said before the disk is erased, and how it went at the end: a reason that has words of its own, and one
    that has none."""
    others = {"windows_would_not_start": "Windows would not start with Secure Boot", "of_another_day": "Rouge works all the same"}
    for code, words in [(None, "start-up keys are set."), *others.items()]:
        s = Stick(seconds=2)
        try:
            if code:
                s.relay.ends = {"protection": "failed", "protection_note": {"code": code, "names": {}, "sentence": "Not to be shown."}}
            before = s.to_the_question() and "start-up keys will be set" in s.says()
            s.press("installer-erase")
            done = s.comes("installer-installed", 200)
            check(f"installer.start-up-keys.{code or 'set'}", before and done and words in s.says() and "factory keys" not in s.says() and "Not to be shown" not in s.says(),
                  {"before": before, "done": done, "says": s.says()})
        finally:
            s.stop()


def swallowed_start():
    s = Stick(seconds=15)
    try:
        s.to_the_question()
        s.relay.start_after = float("inf")
        s.press("installer-erase")
        time.sleep(4)
        held = s.has("installer-confirm") and s.starts() == 1
        back = s.comes("installer-disks", 120)
        said = s.says()
        if not back:
            check("installer.a-start-that-never-arrives-gives-the-choice-back", False, {"held": held, "says": said, "log": s.logged()})
            return
        # Nothing is held: the disk is chosen anew, and the question asked, before a second Start.
        plans = s.relay.calls.count("Plan")
        s.press("installer-choose-11")
        asked = s.comes("installer-confirm") and s.relay.calls.count("Plan") == plans + 1
        s.press("installer-erase")
        runs = s.comes("installer-progress")
        check("installer.a-start-that-never-arrives-gives-the-choice-back",
              held and back and "could not be started" in said and asked and runs and s.starts() == 2,
              {"held": held, "back": back, "asked": asked, "runs": runs, "starts": s.starts(), "says": said, "log": s.logged()})
    finally:
        s.stop()


def late_start():
    s = Stick(seconds=15)
    try:
        s.to_the_question()
        s.relay.start_after = 5
        s.press("installer-erase")
        runs = s.comes("installer-progress", 120)
        # Past the wait for a Start that is not there: the page stays with the run.
        time.sleep(7)
        check("installer.a-late-start-is-followed", runs and s.has("installer-progress") and s.starts() == 1,
              {"runs": runs, "starts": s.starts(), "says": s.says(), "log": s.logged()})
    finally:
        s.stop()


def lost():
    s = Stick(seconds=30)
    try:
        s.to_the_question()
        s.press("installer-erase")
        s.comes("installer-progress")
        s.relay.stop()
        gone = s.comes("installer-lost")
        said = s.says()
        check("installer.a-lost-service-is-not-an-ending", gone and "is not known" in said and "not installed" not in said and "Nothing" not in said,
              {"gone": gone, "says": said})
    finally:
        s.stop()


def main():
    not_the_stick()
    the_way()
    heard()
    ending("installer.failed-before-anything-was-written", "failed_early", ["failed before anything was changed", "Nothing on the disk was changed"])
    ending("installer.failed-after", "failed_late", ["could not be copied", "may be lost"])
    start_up_keys()
    swallowed_start()
    late_start()
    lost()
    print(f"{len(failures)} failures", flush=True)
    sys.exit(len(failures))


if __name__ == "__main__":
    main()
