"""An app that quits in the same turn as it asks for another app (T1230; docs/app-structure.md,
"When the process ends"). The app (test/app/starter.tsx, SHELL_TEST_LEAVE) asks as it first renders
and at once calls `quit()`; its process waits for what it asked, 3 s at most, and then ends with 0.
The app asked for runs and is stopped until HELD_S after the quit, so that the call is surely
not answered when the quit comes: an app that did not wait would be gone by the time the other
reads it, which then refuses a caller it cannot ask the bus about.

- `quit-start.app`: `startApp`: it has the launch.
- `quit-start.file`: `openFile` of a file of a kind it opens: it has the file.
- `quit-start.settings`: `openSettings`: the image's Settings has the link.
- `quit-start.deaf`: the app asked for does not answer (it is stopped): the other one is there for
  about 3 s after it quit, says that it did not end its request, and ends.
- `quit-start.signal`: the same, ended by SIGTERM and not by itself: it does not wait.

Linux, in the shard's sway session. Each check prints PASS or FAIL with what it saw; the exit status
is the number of failures."""
import json, os, shutil, signal, sys, tempfile, time

HERE = os.path.dirname(os.path.abspath(__file__))
KIT = os.path.abspath(os.path.join(HERE, "..", "..", ".."))
sys.path.insert(0, HERE)
sys.path.insert(0, os.path.join(KIT, "tests", "lib"))
from checks import check, failures  # noqa: E402
from kitapp import App  # noqa: E402
from lifetime import Early, folder  # noqa: E402
from compositor import wait_for  # noqa: E402

STARTER = os.path.join(HERE, "app", "dist", "starter.mjs")
APP = {"id": "com.rougeos.test.QuitStart", "opens": ["text/plain"]}
SETTINGS = {"id": "com.rougeos.Settings", "links": ["rouge-settings"]}
SAID = "to open or start another app had not ended"
# How long the app asked for stays stopped after the quit.
HELD_S = 0.5


def written(path, text, mode=None):
    os.makedirs(os.path.dirname(path), exist_ok=True)
    with open(path, "w") as f:
        f.write(text)
    if mode:
        os.chmod(path, mode)
    return path


def read(path):
    try:
        return open(path, errors="replace").read()
    except OSError:
        return ""


def main():
    work = tempfile.mkdtemp(prefix="kit-quit-start-", dir="/tmp")
    # The file that is opened is not under /tmp: a file of a temporary folder is given to no app.
    saved = os.path.join(KIT, "tests", "results", "quit-start")
    text_file = written(os.path.join(saved, "a.txt"), "a\n")
    entry = "[Desktop Entry]\nType=Application\nName=x\n"
    written(os.path.join(work, "data", "applications", APP["id"] + ".desktop"), entry + "DBusActivatable=true\nMimeType=text/plain;\n")
    written(os.path.join(work, "config", "mimeapps.list"), f"[Default Applications]\ntext/plain={APP['id']}.desktop\n")
    # Settings is the image's: its entry and its unit, which no manager here runs.
    written(os.path.join(work, "image", "applications", SETTINGS["id"] + ".desktop"),
            entry + "DBusActivatable=true\nMimeType=x-scheme-handler/rouge-settings;\n")
    written(os.path.join(work, "units", f"app-{SETTINGS['id']}.service"), "")
    # The image's share is this folder, so its file kinds are too.
    written(os.path.join(work, "image", "mime", "globs2"), "50:text/plain:*.txt\n")
    image = {"KIT_TEST_MIME_DIR": os.path.join(work, "image", "mime"), "KIT_TEST_IMAGE_UNITS": os.path.join(work, "units"), "KIT_TEST_OWNER_UNCHECKED": "1"}
    starting = {**image, "KIT_TEST_IMAGE_SHARE": os.path.join(work, "image"), "KIT_TEST_USER_MANAGER": "0",
                "XDG_DATA_HOME": os.path.join(work, "data"), "XDG_CONFIG_HOME": os.path.join(work, "config"),
                "SHELL_TEST_APP": written(os.path.join(work, "named-app"), APP["id"]),
                "SHELL_TEST_FILE": written(os.path.join(work, "named-file"), text_file)}
    app = settings = starter = None

    def leave(what, stays=False):
        env = {**starting, "SHELL_TEST_LEAVE": what, "SHELL_TEST_STAYS": "1" if stays else None}
        return App(bundle=STARTER, size="600x500", n=0, painter="cpu", cwd=KIT, env=env)

    def left(a):
        """When the app had asked and was about to quit."""
        return wait_for(lambda: "shell-left" in read(a.err_path), 30, 0.005) and time.monotonic()

    def ended(a, since):
        """The app's status once it has ended, and how long after `since`."""
        wait_for(lambda: a.p.poll() is not None, 15, 0.005)
        return a.p.poll(), round(time.monotonic() - since, 2) if since else None

    try:
        app = Early(work, "app", APP, {"LIFETIME_HOLD_MS": "0", **image}, by_bus=False)
        settings = Early(work, "settings", SETTINGS, {"LIFETIME_HOLD_MS": "0", "KIT_TEST_OWN_UNIT": "1", **image}, by_bus=False)
        ready = wait_for(lambda: len(app.events("launch")) == 1 and len(settings.events("launch")) == 1, 30)
        check("quit-start.ready", ready, {"app": read(app.err_path)[-1500:], "settings": read(settings.err_path)[-1500:]})
        if not ready:
            return len(failures)

        for what, target in (("app", app), ("file", app), ("settings", settings)):
            before = len(target.events("launch"))
            os.kill(target.pid, signal.SIGSTOP)
            starter = leave(what)
            since = left(starter)
            time.sleep(HELD_S)
            os.kill(target.pid, signal.SIGCONT)
            status, took = ended(starter, since)
            arrived = wait_for(lambda: len(target.events("launch")) > before, 5, 0.02)
            err = read(starter.err_path)
            check(f"quit-start.{what}", since and arrived and status == 0 and SAID not in err,
                  {"arrived": arrived, "status": status, "took_s": took, "said": err[-600:]})

        os.kill(app.pid, signal.SIGSTOP)
        starter = leave("app")
        since = left(starter)
        status, took = ended(starter, since)
        err = read(starter.err_path)
        # The quit's 3 s, less what passed before the line was seen, and the process's own end.
        check("quit-start.deaf", status == 0 and took is not None and 2.5 <= took <= 6 and err.count(SAID) == 1,
              {"status": status, "took_s": took, "said": err[-600:]})

        starter = leave("app", stays=True)
        since = left(starter)
        time.sleep(0.5)
        running = starter.p.poll() is None
        asked = time.monotonic()
        starter.p.terminate()
        status, took = ended(starter, asked)
        err = read(starter.err_path)
        check("quit-start.signal", since and running and status == 0 and took < 2 and SAID not in err,
              {"status": status, "took_s": took, "said": err[-600:]})
    finally:
        for target in (app, settings):
            if target and target.alive():
                os.kill(target.pid, signal.SIGCONT)
        for a in (starter, app, settings):
            if a:
                a.stop()
        shutil.rmtree(work, ignore_errors=True)
    print(f"{len(failures)} failures", flush=True)
    return len(failures)


if __name__ == "__main__":
    sys.exit(main())
