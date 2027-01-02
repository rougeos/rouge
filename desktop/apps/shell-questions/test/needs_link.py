#!/usr/bin/env python3
"""An app that needs the computer's commands and is not linked to a dev environment, opened in the desktop's
one program under our compositor (D585), over stand-ins for com.rougeos.Permissions and
com.rougeos.Environments, in the words of the base system's form:

- `link`: the link dialog's card, which says that the app needs an environment; a press that comes at once
  does nothing; Link makes the link and then answers; a link that fails answers nothing; Don't Open closes;
  the dialog for the app's own command waits behind it;
- with no environment, or none that is ready, the card says so, and Open Settings opens Environments and
  closes the question; one that is renamed or becomes ready is shown anew;
- `no_dev_mode`: a message with Close; an administrator is also led to Account;
- a kind that is not known is neither drawn nor told Shown.

The base system's own examples of the two kinds come with its service: `asked` is where they go.

The desktop is the one of kit/tests/lib/desktop.py.

    python3 ../desktop/apps/shell-questions/test/needs_link.py

Each check prints PASS or FAIL with what it saw; the exit status is the number of failures."""
import json, os, sys, time, traceback

HERE = os.path.dirname(os.path.abspath(__file__))
KIT = os.path.abspath(os.path.join(HERE, "..", "..", "..", "..", "kit"))
for folder in (("tests", "lib"), ("packages", "components", "test"), ("..", "desktop", "apps", "shell-launcher", "test"), ("..", "desktop", "apps", "shell-switcher", "test"), ("..", "desktop", "apps", "shell-menubar", "test")):
    sys.path.insert(0, os.path.join(KIT, *folder))
from checks import check, failures  # noqa: E402
from compositor import COMPOSITOR, wait_for  # noqa: E402
from desktop import BUNDLE, Desktop, ask_ok  # noqa: E402
from link_question import Environments  # noqa: E402
from menubar import settings_env, settings_stand_in  # noqa: E402
from questions import Service as Permissions, question  # noqa: E402

APP = "org.example.Editor"
WORK, HOME = {"id": "0123456789ab", "name": "work"}, {"id": "ba9876543210", "name": "home-server"}
# Where the program reads the list of accounts (packages/system/src/accountsList.ts), here a folder of the check's.
LISTS = "/run/rouge/accounts-list/"


def asked(number, kind, token=None):
    return question(number, token, kind=kind, id=APP, name="Editor", permissions=[])


class Needs:
    def __init__(self):
        env = {}
        self.bundle = os.path.join(os.path.dirname(BUNDLE), "needs-link.mjs")

        def prepare(desktop):
            desktop.install(APP, "Editor")
            with open(desktop.at("ceiling"), "w") as f:
                f.write("rouge-flatpak-ceiling 1\nask files\n")
            env["ROUGE_PERMISSIONS_CEILING"] = desktop.at("ceiling")
            self.image, self.lists = desktop.at("settings-image"), desktop.at("lists")
            os.makedirs(self.image)
            os.makedirs(self.lists, mode=0o700)
            env.update(settings_env(self.image))
            with open(BUNDLE) as f:
                program = f.read()
            with open(self.bundle, "w") as f:
                f.write(program.replace(LISTS, self.lists + "/"))
            self.permissions = Permissions(desktop.at("rouge-permissions", "questions"))
            self.environments = Environments(desktop.at("rouge-environments"))
            self.environments.environments = []
            # The file is there from the start, so that the list is not asked for a word of its changes.
            self.environments.changed()

        self.d = Desktop(self.bundle, env, prepare=prepare)
        self.up = bool(wait_for(lambda: self.d.node("menu-bar-clock"), 30)) and bool(wait_for(lambda: self.permissions.watcher, 10))

    def has(self, *environments):
        self.environments.environments = list(environments)
        self.environments.changed()

    def card(self):
        return json.dumps(self.d.node("link-card"), ensure_ascii=False).replace("\u2068", "").replace("\u2069", "")

    def says(self, words, timeout=8):
        return bool(wait_for(lambda: words in self.card(), timeout, 0.05))

    def goes(self):
        return bool(wait_for(lambda: self.d.node("question-surface") is None, 5, 0.02))

    def comes(self, number, kind, words):
        """The question, its card with `words` in it, and in sight long enough to be answered."""
        self.permissions.ask(asked(number, kind))
        came = self.says(words) and bool(wait_for(lambda: self.permissions.of("Shown", number), 8, 0.02))
        time.sleep(0.8)
        return came

    def press(self, id):
        node = wait_for(lambda: self.d.node(id), 5)
        if not node:
            raise LookupError(f"no {id} to press; the card: {self.card()[:300]}")
        x, y, w, h = node["bounds"]
        ask_ok(self.d.ctl, {"cmd": "test_click", "x": round(x + w / 2), "y": round(y + h / 2)})

    def sent(self, method, number):
        return bool(wait_for(lambda: self.permissions.of(method, number), 5, 0.02))

    def answered(self, number):
        return len(self.permissions.of("Answer", number))

    def seen(self):
        return {"card": self.card(), "permissions": [c[:2] for c in self.permissions.calls[-4:]], "environments": self.environments.calls[-4:]}

    def stop(self):
        self.d.stop("needs-link")
        os.remove(self.bundle)


def the_cards(q, opened):
    grants = "Editor can read and change everything in “{}”, including what you type in its terminals."
    q.has(WORK)
    # A copy of the app that is still open asks to run a command too: its dialog waits behind the start's.
    q.environments.ask(APP)
    first = bool(wait_for(lambda: q.d.node("link-refuse"), 8, 0.05))
    came = q.comes("1", "link", "It opens once it is linked to one.")
    check("needs-link.the-starts-card-goes-first", q.up and first and came and "This App Needs an Environment" in q.card() and grants.format("work") in q.card()
          and q.d.node("link-close") is None and q.d.node("link-refuse") is not None and len(q.permissions.of("Shown", "1")) == 1, q.seen())

    q.permissions.ask(asked("2", "link"))
    wait_for(lambda: q.permissions.of("Shown", "2"), 8, 0.02)
    q.press("link-confirm")
    time.sleep(0.8)
    check("needs-link.a-press-at-once-does-nothing", bool(q.permissions.of("Shown", "2")) and not q.environments.calls and not q.answered("2"), q.seen())

    q.environments.refusal = "failed"
    q.press("link-confirm")
    failed = q.says("Not saved. Try again.")
    time.sleep(0.5)
    check("needs-link.a-link-that-fails-answers-nothing", failed and q.environments.of("Link") == [{"app": APP, "environment": WORK["id"]}] and not q.answered("2"), q.seen())

    q.environments.calls.clear()
    time.sleep(0.5)
    q.press("link-confirm")
    answered = q.sent("Answer", "2")
    linked = q.environments.of("Link") == [{"app": APP, "environment": WORK["id"]}]
    gone = q.goes()
    time.sleep(1)
    check("needs-link.link-then-answer", answered and linked and gone and q.permissions.of("Answer", "2")[0][0]["answers"] == []
          and q.d.node("question-surface") is None and not q.environments.of("Answer"), q.seen())

    q.environments.calls.clear()
    came = q.comes("3", "link", "It opens once it is linked to one.")
    q.has(dict(WORK, name="office"))
    renamed = q.says(grants.format("office"))
    time.sleep(0.8)
    q.press("link-refuse")
    check("needs-link.dont-open-closes-and-links-nothing", came and renamed and q.sent("Close", "3") and q.goes() and not q.environments.calls and not q.answered("3"), q.seen())

    q.has()
    came = q.comes("4", "link", "There is none yet.")
    nothing = q.d.node("link-confirm") is None
    q.press("link-settings")
    closed, gone = q.sent("Close", "4"), q.goes()
    went = bool(wait_for(lambda: "rouge-settings:environments" in opened(), 5, 0.05))
    check("needs-link.with-no-environment-settings", came and nothing and closed and gone and went and not q.answered("4"), {"opened": opened(), **q.seen()})

    q.has(dict(WORK, setup={"state": "fetching"}))
    came = q.comes("5", "link", "Yours is still being set up.")
    q.has(WORK)
    ready = q.says("It opens once it is linked to one.")
    check("needs-link.one-that-becomes-ready-is-offered", came and ready and q.d.node("link-confirm") is not None, q.seen())

    # Developer Mode goes off while it stands: the question ends and comes again under a new number.
    came = q.comes("6", "no_dev_mode", "An administrator can turn it on in Settings.")
    only = q.d.node("link-confirm") is None and q.d.node("link-settings") is None and q.d.node("link-close") is None
    q.press("link-done")
    check("needs-link.without-developer-mode-close-alone", came and only and q.sent("Close", "6") and q.goes() and not q.answered("6"), q.seen())

    rows = [{"account": "ada", "revision": 1, "name": "ada", "administrator": True, "own": True, "may": []}]
    with open(os.path.join(q.lists, f"{os.getuid()}.json"), "w") as f:
        json.dump({"version": 1, "complete": True, "accounts": rows}, f)
    came = q.comes("7", "no_dev_mode", "You can turn it on in Settings.")
    q.press("link-settings")
    closed, gone = q.sent("Close", "7"), q.goes()
    went = bool(wait_for(lambda: "rouge-settings:account" in opened(), 5, 0.05))
    check("needs-link.an-administrator-is-led-to-account", came and closed and gone and went and not q.answered("7"), {"opened": opened(), **q.seen()})

    q.permissions.ask(asked("8", "a_kind_to_come"))
    time.sleep(3)
    check("needs-link.a-kind-that-is-not-known-is-not-shown", q.d.node("question-surface") is None and not q.permissions.of("Shown", "8"), q.seen())


def main():
    if not os.path.exists(BUNDLE):
        check("needs-link.app", False, f"no bundle at {os.path.relpath(BUNDLE, KIT)} (behaviour.sh builds it)")
    elif not os.access(COMPOSITOR, os.X_OK):
        if os.path.exists(os.path.join(KIT, "target", "compositor", "required")):
            check("needs-link.compositor", False, f"no compositor at {os.path.relpath(COMPOSITOR, KIT)}, and this run must have one (arm64 in the workflow)")
        else:
            print(f"UNJUDGED needs-link: SKIPPED, no compositor at {os.path.relpath(COMPOSITOR, KIT)} (KIT_COMPOSITOR)", flush=True)
    else:
        q = None
        try:
            q = Needs()
            with settings_stand_in(q.image) as opened:
                the_cards(q, opened)
        except Exception as e:  # noqa: BLE001
            lines = [f.lineno for f in traceback.extract_tb(e.__traceback__) if f.filename == __file__]
            check("needs-link.ran-to-its-end", False, {"error": repr(e), "lines": lines})
        finally:
            if q:
                q.stop()
    print(f"{len(failures)} failures", flush=True)
    return len(failures)


if __name__ == "__main__":
    sys.exit(main())
