#!/usr/bin/env python3
"""The dialog of a disk that cannot be ejected, in the desktop's one program under our compositor
(T111), over a stand-in for com.rougeos.Disks and for the look at who holds a disk:

- an eject that had ended before the desktop started opens nothing; a new one that ended busy does;
- a press that comes at once does nothing;
- Quit and Eject half a second on asks that app's window to close, and no other app's; the notice
  stands while the window does; the window gone and nothing holding, the disk is ejected once;
- Cancel on the notice ejects nothing, then or when the window goes later;
- no said to the app's own question gives the dialog back, and the window closed later ejects nothing;
- the same question answered and the window closed by hand at once, before the desktop is told that it
  stays: nothing is ejected. So too where the question is inside the window, with no dialog;
- what let go of the disk by itself has it ejected;
- Files is asked as any app is: its window goes, and the disk is ejected;
- Files with a copy running lets its window go and holds on: it is named as still open and runs on; the
  copy done, the dialog says that nothing uses the disk, and only a press ejects it;
- Escape closes the dialog with no eject, and a disk pulled out takes its dialog with it.

The desktop is the launcher's check's (../desktop/apps/shell-launcher/test/launcher.py).

    python3 ../desktop/apps/shell-questions/test/disk_question.py

Each check prints PASS or FAIL with what it saw; the exit status is the number of failures."""
import json, os, socket, sys, threading, time

HERE = os.path.dirname(os.path.abspath(__file__))
KIT = os.path.abspath(os.path.join(HERE, "..", "..", "..", "..", "kit"))
for folder in (("tests", "lib"), ("packages", "components", "test"), ("..", "desktop", "apps", "shell-launcher", "test"), ("..", "desktop", "apps", "shell-switcher", "test")):
    sys.path.insert(0, os.path.join(KIT, *folder))
from checks import check, failures  # noqa: E402
from compositor import COMPOSITOR, ask, wait_for  # noqa: E402
import launcher  # noqa: E402
from launcher import BUNDLE, Desktop, ask_ok  # noqa: E402
from switcher import Window  # noqa: E402

PHOTOS, FILM = "org.example.Photos", "org.example.Film"
FILES = "com.rougeos.Files"
NAME = {"text": "Atlas", "is_exact": True}
ESC = 1


class Disks:
    """In the place of rouge-disks: its file, written as the check says, and Eject, which ends well."""

    def __init__(self, folder):
        self.file, self.path = os.path.join(folder, "state.json"), os.path.join(folder, "disks")
        self.holders = os.path.join(folder, "holders.json")
        self.helper = os.path.join(folder, "holders")
        self.ejects, self.written, self.number, self.is_there, self.ended = [], 0, 0, True, []
        # Until when the desktop may still be reading the answer to its last eject.
        self.is_read_at = 0.0
        with open(self.helper, "w") as f:
            f.write(f"#!/bin/sh\ncat '{self.holders}'\n")
        os.chmod(self.helper, 0o700)
        self.held_by(PHOTOS)
        self.listener = socket.socket(socket.AF_UNIX)
        self.listener.bind(self.path)
        self.listener.listen(8)
        threading.Thread(target=self.accept, daemon=True).start()

    def accept(self):
        while True:
            try:
                caller, _ = self.listener.accept()
            except OSError:
                return
            threading.Thread(target=self.answer, args=(caller,), daemon=True).start()

    def answer(self, caller):
        said = b""
        while not said.endswith(b"\0"):
            piece = caller.recv(4096)
            if not piece:
                return
            said += piece
        call = json.loads(said[:-1])
        if call["method"].endswith(".Eject"):
            self.is_read_at = float("inf")
            self.ejects.append(call["parameters"]["attachment"])
            number = self.ends("done", power="off")
            caller.sendall(json.dumps({"parameters": {"eject": number, "power": "off"}}).encode() + b"\0")
            self.is_read_at = time.monotonic() + 0.5
        caller.close()

    def held_by(self, *apps):
        with open(self.holders + ".new", "w") as f:
            json.dump({"holders": [{"app": app, "writes": False, "how": "open", "units": []} for app in apps]}, f)
        os.rename(self.holders + ".new", self.holders)

    def write(self):
        volume = {"volume": "a-p1", "number": 1, "size": 1000}
        disk = {"attachment": "a", "name": NAME, "number": 1, "kind": "stick", "size": 1000,
                "volumes": [dict(volume, state="open", opening=1, folder="/run/media/ann/atlas")]}
        self.written += 1
        with open(self.file + ".new", "w") as f:
            json.dump({"version": 1, "written": self.written, "disks": [disk] if self.is_there else [], "ejected": self.ended, "vanished": []}, f)
        os.rename(self.file + ".new", self.file)

    def ends(self, end, **more):
        """An eject that the person asked for has ended so."""
        self.number += 1
        self.ended = [{"attachment": "a", "name": NAME, "number": 1, "kind": "stick", "size": 1000, "volumes": [{"volume": "a-p1", "number": 1, "size": 1000}],
                       "eject": self.number, "asked_by": "person", "end": end, **({"busy": ["a-p1"]} if end == "busy" else {}), **more}]
        self.write()
        return self.number


def run():
    env = {}
    made = {}

    def prepare(desktop):
        os.mkdir(desktop.at("disks-service"), 0o700)
        desktop.install(PHOTOS, "Photos")
        desktop.install(FILM, "Film")
        desktop.install(FILES, "Files")
        disks = made["disks"] = Disks(desktop.at("disks-service"))
        disks.ends("busy")
        env.update(ROUGE_DISKS_FILE=disks.file, ROUGE_DISKS_SOCKET=disks.path, ROUGE_DISK_HOLDERS=disks.helper)

    d = Desktop(BUNDLE, env, prepare=prepare)
    disks = made["disks"]
    windows = []

    def window(app):
        ask_ok(d.ctl, {"cmd": "test_units", "entries": d.apps, "group": f"/user.slice/user-1000.slice/user@1000.service/app.slice/app-{app}@1.service"})
        opened = Window(d, app)
        windows.append(opened)
        return opened

    asked = lambda w: int(w.say("pings").split()[3])
    there = lambda id: d.node(id) is not None
    comes = lambda id: bool(wait_for(lambda: there(id), 8, 0.02))
    goes = lambda id: bool(wait_for(lambda: not there(id), 8, 0.02))

    def click(id):
        x, y, w, h = d.node(id)["bounds"]
        ask_ok(d.ctl, {"cmd": "test_click", "x": round(x + w / 2), "y": round(y + h / 2)})

    def dialog():
        """A new busy end, and its dialog in sight long enough to be answered."""
        # (One that ends while the desktop's own eject is under way is taken for that one's end.)
        wait_for(lambda: time.monotonic() >= disks.is_read_at, 5, 0.02)
        disks.ends("busy")
        came = comes("disk-question")
        time.sleep(0.8)
        return came

    try:
        up = bool(wait_for(lambda: d.node("menu-bar-clock"), 30)) and bool(d.is_ready())
        photos, film = window(PHOTOS), window(FILM)
        # What should not come has no end to wait for.
        time.sleep(3)
        check("disk.an-eject-from-before-says-nothing", up and not there("disk-question"), {"up": up, "dialog": d.node("disk-question")})

        disks.ends("busy")
        came = comes("disk-question")
        click("disk-question-confirm")
        time.sleep(0.3)
        check("disk.a-press-at-once-does-nothing", came and asked(photos) == 0 and there("disk-question") and not there("disk-waiting"),
              {"came": came, "asked": asked(photos), "dialog": there("disk-question")})

        time.sleep(0.6)
        click("disk-question-confirm")
        waiting = comes("disk-waiting")
        time.sleep(1.5)
        check("disk.quit-asks-that-app-alone", waiting and asked(photos) == 1 and asked(film) == 0 and not there("disk-question") and not disks.ejects,
              {"waiting": waiting, "photos": asked(photos), "film": asked(film), "ejects": disks.ejects, "dialog": there("disk-question")})

        disks.held_by()
        photos.close()
        ejected = bool(wait_for(lambda: disks.ejects, 8, 0.02))
        time.sleep(2.5)
        check("disk.the-window-gone-it-is-ejected-once", ejected and disks.ejects == ["a"] and goes("disk-waiting") and not there("disk-question"),
              {"ejects": disks.ejects, "dialog": there("disk-question"), "waiting": there("disk-waiting")})

        disks.ejects.clear()
        disks.held_by(PHOTOS)
        photos = window(PHOTOS)
        came = dialog()
        click("disk-question-confirm")
        waiting = comes("disk-waiting")
        click("disk-waiting-cancel")
        gone = goes("disk-waiting")
        disks.held_by()
        photos.close()
        time.sleep(3)
        check("disk.cancel-ejects-nothing", came and waiting and gone and not disks.ejects and not there("disk-question"),
              {"came": came, "waiting": waiting, "gone": gone, "ejects": disks.ejects})

        # The app asks about unsaved work and the person says no: the compositor says that the window stays.
        disks.held_by(PHOTOS)
        photos = window(PHOTOS)
        came = dialog()
        click("disk-question-confirm")
        waiting = comes("disk-waiting")
        photos.say("d open dlg 120 80 cc2222 over=main")
        time.sleep(0.5)
        photos.say("d close dlg")
        back = bool(wait_for(lambda: there("disk-question"), 12, 0.05))
        disks.held_by()
        photos.close()
        time.sleep(3)
        check("disk.said-no-in-the-app-nothing-is-ejected-later", came and waiting and back and not disks.ejects and there("disk-question"),
              {"came": came, "waiting": waiting, "back": back, "ejects": disks.ejects})
        d.key(ESC)
        goes("disk-question")

        # The person says no and closes the window themselves, before the desktop is told that it stays:
        # first at a dialog of the app's, then at a question inside its window. Each answer is a press.
        def press_on(x, y):
            ask_ok(d.ctl, {"cmd": "test_click", "x": x, "y": y})
            time.sleep(0.3)

        def middle_of(app, is_dialog):
            def found():
                every = ask(d.ctl, {"cmd": "windows"})["windows"]
                if is_dialog:
                    # A probe's dialog names no app: it is the one of its size, with the keyboard.
                    return next((w for w in every if w["focused"] and (w["width"], w["height"]) == (120, 80)), None)
                of = [w for w in every if w["app_id"] == app]
                return of[0] if len(of) == 1 else None
            w = wait_for(found, 8, 0.05)
            assert w, ("no window to press", is_dialog, ask(d.ctl, {"cmd": "windows"})["windows"])
            return round(w["x"] + w["width"] / 2), round(w["y"] + w["height"] / 2)

        for name, has_dialog in (("disk.said-no-and-closed-by-hand-ejects-nothing", True),
                                 ("disk.said-no-inside-the-window-and-closed-ejects-nothing", False)):
            disks.ejects.clear()
            disks.held_by(PHOTOS)
            photos = window(PHOTOS)
            came = dialog()
            click("disk-question-confirm")
            waiting = comes("disk-waiting")
            if has_dialog:
                # The probe opens a window as one the person asked for, which counts as a press of theirs.
                photos.say("asked off")
                photos.say("d open dlg 120 80 cc2222 over=main")
                time.sleep(0.5)
                press_on(*middle_of(PHOTOS, True))
                photos.say("d close dlg")
                time.sleep(0.3)
            press_on(*middle_of(PHOTOS, False))
            disks.held_by()
            photos.close()
            # Longer than the desktop waits for an app to let go.
            time.sleep(7)
            stands = d.node("disk-question")
            check(name, came and waiting and not disks.ejects and stands is not None,
                  {"came": came, "waiting": waiting, "ejects": disks.ejects, "dialog": stands})
            d.key(ESC)
            goes("disk-question")

        # An answer in the app's dialog that lets it close by itself is no press of the person's own.
        disks.ejects.clear()
        disks.held_by(PHOTOS)
        photos = window(PHOTOS)
        came = dialog()
        click("disk-question-confirm")
        waiting = comes("disk-waiting")
        photos.say("asked off")
        photos.say("d open dlg 120 80 cc2222 over=main")
        time.sleep(0.5)
        press_on(*middle_of(PHOTOS, True))
        photos.say("d close dlg")
        disks.held_by()
        photos.close()
        ejected = bool(wait_for(lambda: disks.ejects, 8, 0.02))
        check("disk.saved-in-the-app-the-disk-is-ejected", came and waiting and ejected and disks.ejects == ["a"] and goes("disk-waiting"),
              {"came": came, "waiting": waiting, "ejects": disks.ejects, "dialog": d.node("disk-question")})

        disks.ejects.clear()
        disks.held_by(PHOTOS)
        came = dialog()
        disks.held_by()
        ejected = bool(wait_for(lambda: disks.ejects, 8, 0.02))
        check("disk.let-go-by-itself-it-is-ejected", came and ejected and disks.ejects == ["a"] and goes("disk-question"), {"came": came, "ejects": disks.ejects})

        disks.ejects.clear()
        disks.held_by(PHOTOS)
        came = dialog()
        d.key(ESC)
        gone = goes("disk-question")
        time.sleep(0.5)
        check("disk.escape-closes-with-no-eject", came and gone and not disks.ejects, {"came": came, "gone": gone, "ejects": disks.ejects})

        disks.ejects.clear()
        disks.held_by(FILES)
        files = window(FILES)
        came = dialog()
        click("disk-question-confirm")
        waiting = comes("disk-waiting")
        time.sleep(1)
        closes = asked(files), asked(film)
        disks.held_by()
        files.say("drop-main")
        ejected = bool(wait_for(lambda: disks.ejects, 8, 0.02))
        check("disk.files-is-asked-and-the-disk-ejected", came and waiting and closes == (1, 0) and ejected and disks.ejects == ["a"] and goes("disk-waiting"),
              {"came": came, "waiting": waiting, "asked": closes, "ejects": disks.ejects})

        def says(words):
            return lambda: words in json.dumps(d.node("disk-question"), ensure_ascii=False)

        disks.ejects.clear()
        disks.held_by(FILES)
        files = window(FILES)
        came = dialog()
        click("disk-question-confirm")
        waiting = comes("disk-waiting")
        # As Files does with a copy under way: the window goes, the program and its hold stay.
        files.say("drop-main")
        still = bool(wait_for(says("Files is still open."), 14, 0.1))
        runs, early = files.p.poll() is None, list(disks.ejects)
        disks.held_by()
        nothing = bool(wait_for(says("Nothing is using “Atlas” any more."), 8, 0.1))
        time.sleep(2.5)
        by_itself = list(disks.ejects)
        # A dialog that has gone must not break the run: the line below says what was seen.
        if there("disk-question"):
            click("disk-question-confirm")
        ejected = bool(wait_for(lambda: disks.ejects, 8, 0.02))
        check("disk.files-with-a-copy-is-named-and-a-press-ejects-after",
              came and waiting and still and runs and not early and nothing and not by_itself and ejected and disks.ejects == ["a"],
              {"came": came, "waiting": waiting, "still": still, "runs": runs, "early": early, "nothing": nothing, "by itself": by_itself,
               "ejects": disks.ejects, "dialog": d.node("disk-question")})

        disks.ejects.clear()
        came = dialog()
        disks.is_there = False
        disks.write()
        gone = goes("disk-question")
        check("disk.pulled-out-the-dialog-goes", came and gone and not disks.ejects, {"came": came, "gone": gone, "ejects": disks.ejects})
    finally:
        for w in windows:
            w.close()
        d.stop("disk-question")


def main():
    if not os.path.exists(BUNDLE):
        check("disk.app", False, f"no bundle at {os.path.relpath(BUNDLE, KIT)} (behaviour.sh builds it)")
    elif not os.access(COMPOSITOR, os.X_OK):
        if os.path.exists(os.path.join(KIT, "target", "compositor", "required")):
            check("disk.compositor", False, f"no compositor at {os.path.relpath(COMPOSITOR, KIT)}, and this run must have one (arm64 in the workflow)")
        else:
            print(f"UNJUDGED disk-question: SKIPPED, no compositor at {os.path.relpath(COMPOSITOR, KIT)} (KIT_COMPOSITOR)", flush=True)
    else:
        try:
            run()
        except Exception as e:  # noqa: BLE001
            check("disk.ran-to-its-end", False, repr(e))
    print(f"{len(failures)} failures", flush=True)
    return len(failures)


if __name__ == "__main__":
    sys.exit(main())
