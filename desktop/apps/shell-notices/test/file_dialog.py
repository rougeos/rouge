#!/usr/bin/env python3
"""What the desktop says when a file dialog for another app fails (T2804;
desktop/portal/docs/file-dialogs.md, sections 7 and 13): the real `rouge-portal`, on a bus of its
own, before the desktop's program under our compositor, with a stand-in for Files and this check in
the place of the portal's front end.

- Files ends, hangs, does not start, or hands over what cannot be given: one notice with the app's
  name from its entry;
- none for the person's cancel, for what the app itself asked wrongly, or twice about one app
  within a minute; never two at a time; nothing of the request in it.

The desktop is notices.py's; the stand-in is the portal's own check's (test/dialogs.py).
Pictures, light and dark: KIT_JOB_FILES, else tests/results/notices/.

    python3 ../desktop/apps/shell-notices/test/file_dialog.py   (from kit/)"""
import importlib.util, json, os, sys, tempfile, time
from pathlib import Path

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
from notices import CHAT, COMPOSITOR, GAME, KIT, MAIL, Notices, FAKES, BUNDLE, check, failures, wait_for  # noqa: E402

PORTAL_TESTS = os.path.join(KIT, "..", "desktop", "portal", "test")
PORTAL = next((path for path in (os.environ.get("ROUGE_PORTAL"), os.path.join(os.path.dirname(COMPOSITOR), "rouge-portal"),
                                 os.path.join(KIT, "..", "desktop", "portal", "target", "checked", "rouge-portal"))
               if path and os.access(path, os.X_OK)), None)
FIREFOX = "org.mozilla.firefox"
# What the app says of its request, none of which may be on the screen.
TITLE = "Attach your password here"


def stand_in():
    sys.path.insert(0, PORTAL_TESTS)
    spec = importlib.util.spec_from_file_location("portal_dialogs", os.path.join(PORTAL_TESTS, "dialogs.py"))
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


def checks(n, desk, portal):
    d = n.d
    ready = bool(wait_for(lambda: d.node("menu-bar-clock"), 30))
    check("file-dialog.the-desktop-is-there", ready, d.text()[-1500:])
    if not ready:
        return
    d.install(FIREFOX, "Firefox")
    time.sleep(2)

    def banners():
        return n.banners("fileDialog")

    def said(words, timeout=8):
        return bool(wait_for(lambda: words in json.dumps(banners(), ensure_ascii=False), timeout, 0.05))

    def none(seconds=3):
        return not wait_for(banners, seconds, 0.1)

    def ask(app, method="OpenFile"):
        return portal.Asked(desk, method, app=app, title=TITLE)

    def show(app, method="OpenFile"):
        return desk.show(method, app=app, title=TITLE)

    # What is nobody's fault, or the app's own.
    asked, dialog = show(CHAT)
    dialog.end("canceled")
    check("file-dialog.a-cancel-says-nothing", desk.ended(asked) == portal.CANCELED and none(), asked.result)
    asked = ask(CHAT, "SaveFiles")
    check("file-dialog.what-is-not-served-says-nothing", desk.ended(asked) == portal.ENDED and none(), asked.result)
    asked, dialog = show(CHAT)
    asked.close()
    check("file-dialog.an-app-that-takes-it-back-says-nothing", none() and desk.ended(asked) == portal.ENDED, asked.result)

    # Files ends with the dialog on the screen.
    n.aside()
    asked, dialog = show(FIREFOX)
    desk.files.connection.close_sync(None)
    ended = desk.ended(asked)
    is_said = said("Firefox asked for a file, but Files is not responding.")
    text = json.dumps(banners(), ensure_ascii=False)
    check("file-dialog.files-ends", ended == portal.ENDED and is_said and "Try again." in text and len(banners()) == 1, {"result": asked.result, "banners": text[:900]})
    check("file-dialog.nothing-of-the-request-is-shown", TITLE not in text and "password" not in text, text[:900])
    time.sleep(0.8)
    n.keep("file-dialog-light")
    d.app.call("appearance", dark=True)
    time.sleep(1.2)
    n.keep("file-dialog-dark")
    d.app.call("appearance", dark=False)
    wait_for(lambda: not banners(), 30, 0.2)

    asked, dialog = show(FIREFOX)
    desk.files.connection.close_sync(None)
    check("file-dialog.one-a-minute-for-an-app", desk.ended(asked) == portal.ENDED and none(), {"result": asked.result, "banners": banners()})

    # Files stands still.
    asked, dialog = show(CHAT, "SaveFile")
    desk.files.is_silent = True
    ended = desk.ended(asked, 30)
    is_said = said("Chat wanted to save a file, but Files is not responding.")
    check("file-dialog.files-hangs", ended == portal.ENDED and is_said, {"result": asked.result, "banners": banners()})
    desk.files.connection.close_sync(None)
    desk.wait(1)

    # Files does not start: the first one's notice gives way to this one.
    desk.next = None
    asked = ask(MAIL)
    ended = desk.ended(asked, 45)
    is_said = said("Mail asked for a file, but Files is not responding.")
    check("file-dialog.files-does-not-start", ended == portal.ENDED and is_said, {"result": asked.result, "banners": banners()})
    check("file-dialog.one-at-a-time", is_said and len(banners()) == 1, banners())
    opened = n.open_column()
    listed = n.nodes(r"column-fileDialog-\d+")
    check("file-dialog.one-in-the-column", opened and len(listed) == 1, listed)
    n.close_column()

    # The chosen file cannot be handed over. (The bus still waits for the Files that did not start: one
    # comes now.)
    desk.files, desk.next = portal.Files(desk), lambda: portal.Files(desk)
    asked, dialog = show(GAME)
    dialog.choose(desk.folder, "not-there.txt")
    ended = desk.ended(asked)
    is_said = said("Chess did not get the file you chose.")
    check("file-dialog.the-choice-is-not-handed-over", ended == portal.ENDED and is_said and len(banners()) == 1, {"result": asked.result, "banners": banners()})


def main():
    if not os.path.exists(BUNDLE):
        check("file-dialog.app", False, f"no bundle at {os.path.relpath(BUNDLE, KIT)} (behaviour.sh builds it)")
    elif not os.access(COMPOSITOR, os.X_OK) or not PORTAL:
        if os.path.exists(os.path.join(KIT, "target", "compositor", "required")):
            check("file-dialog.programs", False, "no compositor or no rouge-portal, and this run must have them (arm64 in the workflow)")
        else:
            print("UNJUDGED file-dialog: SKIPPED, no compositor or no rouge-portal (KIT_COMPOSITOR, ROUGE_PORTAL)", flush=True)
    elif not all(os.access(os.path.join(FAKES, f"kit-system-fake-{name}"), os.X_OK) for name in ("helper", "units", "power")):
        check("file-dialog.stand-ins", False, "not all built")
    else:
        portal = stand_in()
        n = Notices()
        desk = None
        try:
            with tempfile.TemporaryDirectory(prefix="t2804-", dir="/tmp") as work:
                # The portal writes where this desktop reads: its runtime folder.
                desk = portal.Desk(Path(work).resolve(), f"env XDG_RUNTIME_DIR={n.d.work} {os.path.abspath(PORTAL)}", None)
                try:
                    checks(n, desk, portal)
                finally:
                    if failures:
                        print("the portal's log\n" + desk.log()[-3000:], flush=True)
                    desk.bus.close()
        finally:
            if failures:
                print(n.d.text()[-3000:], flush=True)
                n.keep("file-dialog-at-the-end")
            n.stop()
    print(f"{len(failures)} failures", flush=True)
    return len(failures)


if __name__ == "__main__":
    sys.exit(main())
