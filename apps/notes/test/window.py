"""Notes' new keys, pressed on our desktop under our compositor, with either choice of shortcut key
(T3165): Show and Hide Note List (Control-Command-S, or Control-Option-S where the shortcut key is
Control) and Checklist (Shift and the shortcut key with L). The app as it ships, over a folder of the
check's own. Build it first (`yarn run build`). UNJUDGED without the compositor (KIT_COMPOSITOR)."""
import os
from pathlib import Path
import sys
import tempfile

APP = Path(__file__).resolve().parents[1]
KIT = APP.parents[1] / "kit"
sys.path.insert(0, str(KIT / "tests/lib"))
from checks import check, failures, not_judged  # noqa: E402
from compositor import COMPOSITOR  # noqa: E402
from desktop_app import app_on_desktop  # noqa: E402
from driving import wait_for  # noqa: E402
from reading import focused, node  # noqa: E402


def run(chosen, n, work):
    home = Path(work) / chosen
    data = home / "apps/com.rougeos.Notes/data"
    for folder in (data, data.parent / "reserved"):
        folder.mkdir(mode=0o700, parents=True)
    env = {"HOME": str(home), "XDG_DATA_HOME": str(data), "ROUGE_RESERVED_DIR": str(data.parent / "reserved"),
           "KIT_APP_ID": "com.rougeos.Notes"}
    name = "notes." + chosen
    sidebar = ("s", "mod", "ctrl" if chosen == "command" else "alt")
    with app_on_desktop(chosen, str(APP / "dist/app.mjs"), APP, "860x550", n, env=env) as (app, press, _):
        shown = lambda: bool(node(app, "notes-list"))
        editor = lambda: node(app, "notes-editor")
        check(name + ".list.first", wait_for(shown, tries=100), focused(app))
        press(*sidebar)
        check(name + ".list.hides", wait_for(lambda: not shown()), focused(app))
        press(*sidebar)
        check(name + ".list.shows", wait_for(shown), focused(app))
        press("n", "mod")
        check(name + ".note", wait_for(lambda: "notes-editor" in focused(app)), focused(app))
        press.write("milk")
        written = wait_for(lambda: "milk" in str(editor().get("value")) and editor().get("value"))
        check(name + ".typed", written, editor())
        press(*sidebar)
        check(name + ".list.hides-in-note", wait_for(lambda: not shown()), focused(app))
        press("l", "mod", "shift")
        turned = wait_for(lambda: editor().get("value") != written and editor().get("value"))
        check(name + ".checklist", turned and "milk" in str(turned), editor())


def main():
    if not os.path.exists(COMPOSITOR):
        not_judged("notes.keys", "no compositor", COMPOSITOR)
        return 0
    with tempfile.TemporaryDirectory(prefix="nt-") as work:
        run("command", 82, work)
        run("control", 83, work)
    return len(failures)


if __name__ == "__main__":
    sys.exit(main())
