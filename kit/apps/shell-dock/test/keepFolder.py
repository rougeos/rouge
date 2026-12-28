#!/usr/bin/env python3
"""A folder that a program of the person's keeps in the dock (T780, T2417), as it ships: the desktop's one
program under our compositor, asked over its socket by a program beside it (askDock.mjs), as Files asks.

- a folder that is kept stands after the others with its own name, and opens as any other; one whose name is
  no text too;
- who follows the list is told of each change, also of one made in the dock;
- one that is moved away drops out and is back with its folder;
- a link, a file, what is not there and what is outside Home are refused, and the dock is as it was;
- the socket is the person's alone, and there is one again after the program ended by a fault, or once what
  was in its way is gone;
- all of it is there after a restart;
- a flood of calls costs the dock no picture;
- no folder's name is in the program's log.

Not here: that an app in a sandbox does not reach the socket, which needs the image; the bounds one by one,
and what is mounted in Home (foldersService.test.mjs).

    python3 apps/shell-dock/test/keepFolder.py

Each check prints PASS or FAIL with what it saw; the exit status is the number of failures."""
import base64, json, os, signal, subprocess, sys, threading, time

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from folders import COMPOSITOR, FILES, FOLDER, KEPT, KIT, RIGHT, Folders, check, copy_of, failures, wait_for, within, write  # noqa: E402
from launcher import NODE  # noqa: E402

ASK = os.path.join(KIT, "apps", "shell-dock", "test", "askDock.mjs")
# No log may have them.
SECRET, ODD = "Projects/Été surprise".encode(), b"Projects/bytes \xff\xfe"
CROWD = 400
SOCKET = "com.rougeos.Dock"


class Keeping(Folders):
    def __init__(self, is_blocked=False, **more):
        """`is_blocked`: a folder is where the socket is to be, as it starts."""
        def fill(path):
            write(os.path.join(path, "one.txt"))
            if is_blocked:
                os.mkdir(os.path.normpath(os.path.join(path, "..", "..", "..", SOCKET)))
        super().__init__(fill, **more)
        self.lines = []
        self.socket = os.path.join(self.work, SOCKET)

    def home(self, *names):
        return os.path.join(os.fsencode(os.path.dirname(self.downloads())), *names)

    def ask(self, what, path=b""):
        return subprocess.Popen([NODE, ASK, what, base64.b64encode(path).decode()], cwd=KIT, env={**os.environ, **self.ours}, stdout=subprocess.PIPE, text=True)

    def asked(self, what, path):
        return self.ask(what, path).communicate(timeout=20)[0].strip()

    def follow(self):
        """What a program is told that follows the list, line by line."""
        p = self.ask("follow")
        threading.Thread(target=lambda: self.lines.extend(json.loads(line) if line[0] == "[" else line.strip() for line in p.stdout), daemon=True).start()
        return p

    def told(self):
        """The last list, each folder by its word or its path."""
        last = self.lines[-1] if self.lines else None
        return [base64.b64decode(f["path"]) if isinstance(f, dict) else f for f in last] if isinstance(last, list) else last

    def threads(self):
        """The processor's time that each of the program's threads has taken, by its number and name."""
        taken = {}
        for pid in self.processes():
            for tid in os.listdir(f"/proc/{pid}/task"):
                try:
                    with open(f"/proc/{pid}/task/{tid}/stat") as f:
                        name, fields = f.read().split("(", 1)[1].rsplit(")", 1)
                except OSError:
                    continue  # It ended.
                taken["first" if tid == pid else f"{name} {tid}"] = sum(map(int, fields.split()[11:13])) / os.sysconf("SC_CLK_TCK")
        return taken

    def kept(self, path):
        return self.node(f"dock-folder-path:{path.decode('latin1')}")

    def shown(self):
        """The folders' items, from the start of the row."""
        found = [n for n in within(self.bar() or {}) if (n.get("id") or "").startswith("dock-folder-") and n.get("role") == "button" and n.get("label")]
        return [n["label"] for n in sorted(found, key=lambda n: n["bounds"][0])]

    def running(self):
        """The program's processes; none between one that ended and the next."""
        try:
            return self.processes()
        except AssertionError:
            return []


def keeps():
    d = Keeping()
    follower, file = None, None
    try:
        d.is_there()
        wait_for(d.folder, 10)
        for path in (SECRET, ODD, b"Projects/plain"):
            os.makedirs(d.home(path))
        write(d.home(SECRET, b"inside.txt"))
        write(d.home(b"file.txt"))
        os.symlink(d.home(b"Projects"), d.home(b"link"))
        there = wait_for(lambda: os.path.exists(d.socket), 10, 0.05)
        follower = d.follow()
        first = wait_for(d.told, 10, 0.02)
        check("keepfolder.the-socket-is-the-persons-alone", bool(there) and os.stat(d.socket).st_mode & 0o777 == 0o600 and first == ["downloads"], {"mode": oct(os.stat(d.socket).st_mode), "told": first})

        said = d.asked("keep", SECRET)
        item = wait_for(lambda: d.kept(SECRET), 5, 0.02)
        told = wait_for(lambda: d.told() == ["downloads", SECRET], 5, 0.02)
        check("keepfolder.stands-after-the-others-by-its-name", said == "kept" and bool(item) and d.shown() == ["Downloads", "Été surprise"] and bool(told) and d.row() == KEPT, {"said": said, "shown": d.shown(), "told": d.told()})
        d.still(f"folder-path:{SECRET.decode('latin1')}")
        d.press(f"folder-path:{SECRET.decode('latin1')}")
        card = f"dock-folder-path:{SECRET.decode('latin1')}-card"
        inside = wait_for(lambda: d.node(f"{card}-item-{os.stat(d.home(SECRET, b'inside.txt')).st_ino}"), 5, 0.02)
        d.app.act(f"{card}-files", surface="dock")
        given = d.opened(FILES)
        check("keepfolder.opens-as-itself", bool(inside) and inside.get("label") == "inside.txt" and given == d.home(SECRET), {"inside": inside and inside.get("label"), "given": given})

        said = d.asked("keep", ODD)
        item = wait_for(lambda: d.kept(ODD), 5, 0.02)
        d.still(f"folder-path:{ODD.decode('latin1')}")
        d.press(f"folder-path:{ODD.decode('latin1')}")
        card = f"dock-folder-path:{ODD.decode('latin1')}-card"
        wait_for(lambda: d.node(f"{card}-files"), 5, 0.02)
        d.app.act(f"{card}-files", surface="dock")
        given = d.opened(FILES)
        check("keepfolder.one-whose-name-is-no-text", said == "kept" and bool(item) and given == d.home(ODD) and d.told() == ["downloads", SECRET, ODD], {"said": said, "given": given, "told": d.told()})

        # Refused.
        before = (d.shown(), d.told(), len(d.lines))
        said = {path: d.asked("keep", path) for path in (b"Projects/none", b"file.txt", b"link", b"link/plain", b"../../etc", b"", b"Projects/../Projects")}
        want = dict(zip(said, ("notThere", "notThere", "notThere", "notThere", "notAllowed", "notAllowed", "notAllowed")))
        time.sleep(0.5)
        check("keepfolder.what-is-no-folder-of-home-is-refused", said == want and (d.shown(), d.told(), len(d.lines)) == before, {"said": {os.fsdecode(path): how for path, how in said.items()}, "shown": d.shown()})
        again = d.asked("keep", SECRET)
        time.sleep(0.3)
        check("keepfolder.a-second-time-changes-nothing", again == "kept" and (d.shown(), d.told(), len(d.lines)) == before, {"said": again, "told": len(d.lines) - before[2]})

        # Away, and back; it stays kept meanwhile.
        os.rename(d.home(b"Projects"), d.home(b"Later"))
        gone = wait_for(lambda: d.shown() == ["Downloads"], 5, 0.05)
        still = d.told()
        os.rename(d.home(b"Later"), d.home(b"Projects"))
        back = wait_for(lambda: len(d.shown()) == 3, 5, 0.05)
        check("keepfolder.drops-out-while-it-is-away", bool(gone) and still == ["downloads", SECRET, ODD] and bool(back) and d.shown()[1] == "Été surprise", {"gone": bool(gone), "told": still, "back": d.shown()})

        # Taken out in the dock, and by the program.
        place = f"folder-path:{ODD.decode('latin1')}"
        d.still(place)
        d.press(place, RIGHT)
        row = f"dock-{place}-place-menu-remove"
        wait_for(lambda: d.node(row), 5, 0.02)
        d.app.act(row, surface="dock")
        told = wait_for(lambda: d.told() == ["downloads", SECRET], 5, 0.02)
        said = d.asked("letGo", b"Downloads")
        only = wait_for(lambda: d.told() == [SECRET] and d.shown() == ["Été surprise"], 5, 0.02)
        check("keepfolder.let-go-in-the-dock-and-by-the-program", bool(told) and said == "letGo" and bool(only), {"told": d.told(), "said": said, "shown": d.shown()})

        # The program ends by a fault, and the compositor starts it again.
        old = d.processes()
        for pid in old:
            os.kill(int(pid), signal.SIGKILL)
        wait_for(lambda: d.running() and d.running() != old, 20, 0.1)
        lost = wait_for(lambda: "unknown" in d.lines or "noService" in d.lines, 10, 0.05)
        anew = wait_for(lambda: d.told() == [SECRET], 30, 0.05)
        said = d.asked("keep", b"Projects/plain")
        check("keepfolder.there-again-after-a-fault", bool(lost) and bool(anew) and said == "kept", {"lines": d.lines[-3:] if not anew else "as before", "said": said})
        wait_for(lambda: d.told() == [SECRET, b"Projects/plain"], 5, 0.02)
        time.sleep(0.5)
        log = d.text()
        check("keepfolder.no-name-in-the-log", len(log) > 0 and "surprise" not in log and "bytes" not in log and "plain" not in log, {"characters": len(log)})
        file = copy_of(d)
    finally:
        if follower:
            follower.kill()
        d.stop("keepfolder")

    second = Keeping(is_blocked=True, file=file)
    try:
        for path in (SECRET, b"Projects/plain"):
            os.makedirs(second.home(path))
        second.is_there()
        there = wait_for(lambda: second.shown() == ["Été surprise", "plain"], 10, 0.05)
        check("keepfolder.kept-over-a-restart", bool(there), {"shown": second.shown()})
        refused = second.asked("keep", SECRET)
        os.rmdir(second.socket)
        made = wait_for(lambda: os.path.exists(second.socket), 10, 0.05)
        said = second.asked("keep", SECRET)
        check("keepfolder.tried-again-until-it-can-be-reached", refused == "noDock" and bool(made) and said == "kept", {"while_blocked": refused, "after": said})
        flooded(second)
    finally:
        second.stop("keepfolder-second")


def flooded(d):
    """The pointer goes along the dock, each icon showing its name, while nobody asks and while one floods."""
    points = [d.place(id) for id in KEPT]

    def sweep():
        trips, frames, began, spent = [], d.app.frames(), time.monotonic(), d.threads()
        for i in range(CROWD // 10):
            d.over(*points[i % len(points)])
            for _ in range(10):
                at = time.perf_counter()
                d.app.frames()
                trips.append((time.perf_counter() - at) * 1000)
                time.sleep(0.005)
        trips.sort()
        seconds = time.monotonic() - began
        return {"frames": d.app.frames() - frames, "seconds": round(seconds, 2), "busy": round((d.threads()["first"] - spent["first"]) / seconds, 2), "p50": round(trips[len(trips) // 2], 2), "p99": round(trips[int(len(trips) * 0.99)], 2), "most": round(trips[-1], 2)}

    sweep()
    calm = [sweep() for _ in range(3)]
    before = d.threads()
    p = d.ask("flood", b"Projects/plain")
    counts = []
    threading.Thread(target=lambda: counts.extend(int(line) for line in p.stdout), daemon=True).start()
    time.sleep(1.5)
    try:
        flood = [sweep() for _ in range(3)]
    finally:
        p.kill()
    spent = d.seconds()
    most = sorted(((round(s - before.get(name, 0), 2), name) for name, s in d.threads().items()), reverse=True)[:6]
    print(f"MEASURE keepfolder: seconds of the processor in the flood by thread: {most}", flush=True)
    print(f"MEASURE keepfolder: {counts} calls a second; the thread that draws, calm {calm}, and in the flood {flood}; the program has {d.megabytes():.0f} MB", flush=True)
    middle = lambda runs, what: sorted(run[what] for run in runs)[1]  # noqa: E731
    check("keepfolder.a-flood-costs-no-picture", len(counts) > 1 and min(counts[1:]) > 200 and middle(flood, "frames") >= 0.95 * middle(calm, "frames") and middle(flood, "p99") < max(16, 2 * middle(calm, "p99")),
          {"frames": [middle(calm, "frames"), middle(flood, "frames")], "p99_ms": [middle(calm, "p99"), middle(flood, "p99")], "busy": [middle(calm, "busy"), middle(flood, "busy")], "calls": counts})
    time.sleep(1)
    rested = d.seconds()
    time.sleep(2)
    check("keepfolder.at-rest-after-it", d.seconds() - rested < 0.1 and d.asked("letGo", b"Projects/plain") == "letGo", {"processor_ms_in_2_s": round((d.seconds() - rested) * 1000), "in_all_s": round(spent, 1)})


def main():
    if not os.access(COMPOSITOR, os.X_OK):
        required = os.path.exists(os.path.join(KIT, "target", "compositor", "required"))
        print(f"{'FAIL' if required else 'UNJUDGED'} keepfolder: no compositor at {COMPOSITOR}", flush=True)
        return int(required)
    keeps()
    return len(failures)


if __name__ == "__main__":
    sys.exit(main())
