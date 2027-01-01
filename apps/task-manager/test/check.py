"""Task Manager actions in Kit's disposable headless Linux session (T2544).

Build the app as usual, then build test/launches.mjs with kit-react build
--entry test/launches.mjs --out ../../build/task-manager/app.mjs from the app.
The helper records requests for invented starts. No app is actually ended.
"""
from contextlib import contextmanager
import json
import os
from pathlib import Path
import sys
import tempfile

APP = Path(__file__).resolve().parents[1]
KIT = APP.parents[1] / "kit"
BUILD = KIT.parent / "build"
LOG = BUILD / "ci-logs/task-manager"
HELPER = KIT / "packages/system/test/fakeHelper.mjs"
sys.path.insert(0, str(KIT / "tests/lib"))
from checks import check, failures, not_judged
from driving import click, key, wait_for
from kitapp import App, centre, find, pointer
from reading import node, walk

QUIT = "taskManager-quit"
FORCE = "taskManager-force"
DIALOG = "taskManager-confirm"
STATUS = "taskManager-status"
ROW = "taskManager-table-org.example."
STUDIO, SKETCH, RADIO = ROW + "Studio", ROW + "Sketch", ROW + "Radio"
FIRST, SANDBOX, SECOND, NEW, ONLY, LOOSE, PORTAL = [digit * 32 for digit in "1234567"]


def copies(home, second):
    # The original launcher of Sketch has gone. Its sandbox now runs alone.
    items = [
        {"id": "org.example.Studio", "name": "Studio", "start": FIRST, "starts": [FIRST, SANDBOX],
         "startedAt": 3600000, "memory": 24000000},
        {"id": "org.example.Studio", "name": "Studio", "start": second, "starts": [second],
         "startedAt": 7200000, "memory": 12000000},
        {"id": "org.example.Sketch", "name": "Sketch", "start": "a" * 32, "starts": [ONLY]},
        {"id": "org.example.Radio", "start": LOOSE, "starts": [LOOSE], "isLaunchUnsure": True},
        {"id": "org.example.Radio", "start": PORTAL, "starts": [PORTAL], "isLaunchUnsure": True},
    ]
    temp = home / "copies.new"
    temp.write_text(json.dumps({"copies": items}))
    temp.replace(home / "copies.json")


def capture(app, name):
    app.inspect.idle(5)
    app.inspect.present()
    app.inspect.snapshot(str(LOG / f"{name}.png"))
    (LOG / f"{name}.json").write_text(json.dumps(app.tree(), indent=2))


@contextmanager
def window(home, *, shipped=False, refused=False):
    data = home / "apps/com.rougeos.TaskManager/data"
    reserved = data.parent / "reserved"
    for folder in (data, reserved):
        folder.mkdir(mode=0o700, parents=True)
    names = [["org.example." + name, name, 1] for name in ("Studio", "Sketch", "Radio")]
    # The desktop's helper says the starts as soon as it is watched. Apps are not read before that,
    # or two seconds of silence, which is longer than a check's wait (T3114).
    units = {"lines": [{"family": "units", "protocol": 1},
                       {"source": "apps.runs", "state": "value", "value": {"runs": [], "ends": []}}],
             "then": "wait"}
    if refused:
        units.update(answer={"result": "refused"}, answerWhen=str(home / "reply"))
    plan = home / "plan.json"
    plan.write_text(json.dumps({
        "apps": {"lines": [{"family": "apps", "protocol": 1},
                           {"source": "apps.names", "state": "value", "value": {"apps": names, "isWhole": True}}],
                 "then": "wait"},
        "units": units,
    }))
    if not shipped:
        for name, mb in (("Studio", 36), ("Sketch", 20), ("Radio", 9)):
            unit = home / f"app.slice/app-org.example.{name}.service"
            unit.mkdir(parents=True)
            (unit / "cpu.stat").write_text("usage_usec 1000\n")
            (unit / "memory.stat").write_text(f"anon {mb * 1000000}\nkernel 0\nshmem 0\n")
        copies(home, SECOND)
    bundle = APP / "dist/app.mjs" if shipped else BUILD / "task-manager/app.mjs"
    app = App(bundle=str(bundle), cwd=APP, size=None, env={
        "HOME": str(home), "XDG_DATA_HOME": str(data), "ROUGE_RESERVED_DIR": str(reserved),
        "KIT_APP_ID": data.parent.name, "KIT_LANG": "en", "TZ": "UTC",
        "KIT_SYSTEM_HELPER": str(HELPER), "FAKE_HELPER_PLAN": str(plan),
        "FAKE_HELPER_LOG": str(home / "helper.log"),
    })
    try:
        app.wait_first_frame()
        app.wait_sockets()
        if not shipped:
            ready = wait_for(lambda: "Studio · 2 processes" in node(app, STUDIO).get("label", ""), tries=40)
            check("task-manager.copies." + home.name, ready, node(app, STUDIO).get("label"))
        yield app
    except Exception:
        print(Path(app.err_path).read_text()[-1500:])
        if app.p.poll() is None:
            capture(app, "failed")
        raise
    finally:
        app.stop()


def buttons(app, case, enabled):
    def states():
        tree = app.tree()
        controls = [find(tree, button) for button in (QUIT, FORCE)]
        return [control.get("states", []) if control else None for control in controls]

    ok = wait_for(lambda: all(s is not None and ("disabled" not in s) == enabled for s in states()))
    check("task-manager.buttons." + case, ok, states())


def status(app, case, expected):
    def label():
        return node(app, STATUS).get("label")
    check("task-manager.status." + case, wait_for(lambda: label() == expected), label())


def writes(home, case, *starts):
    # Match the entire log, including duplicates, late writes and requests for other apps.
    def actual():
        return sorted(line for line in (home / "helper.log").read_text().splitlines() if " write " in line)

    wanted = sorted("units write " + json.dumps({"end": start}, separators=(",", ":")) for start in starts)
    check("task-manager.writes." + case, wait_for(lambda: actual() == wanted), actual())


def warning(app, case, *expected):
    click(app, FORCE)
    opened = wait_for(lambda: node(app, DIALOG + "-confirm"))
    words = " ".join(n.get("label") or "" for n in walk(node(app, DIALOG + "-middle")))
    check("task-manager.warning." + case, opened and all(w in words for w in (*expected, "Unsaved work")), words)
    capture(app, case + "-warning")
    return words


def aim(home):
    # On image 28 a change in the sort order selected a neighbour before the click.
    # Change a live reading after aiming, then click at the original coordinates.
    with window(home) as app:
        click(app, "taskManager-table-h-memory")
        x, y = centre(app, SKETCH)
        pointer("move", int(x), int(y))
        stats = home / "app.slice/app-org.example.Sketch.service/memory.stat"
        # The reader keeps this counter open between polls. Update its digits in place.
        with stats.open("r+b") as counter:
            counter.write(b"anon 60000000\n")

        def refreshed():
            pointer("move", int(x) + 1, int(y))
            pointer("move", int(x), int(y))
            return "60 MB" in node(app, SKETCH).get("label", "")

        check("task-manager.live-reading", wait_for(refreshed), node(app, SKETCH))
        pointer("click")
        check("task-manager.aim", wait_for(lambda: "selected" in node(app, SKETCH).get("states", [])),
              node(app, QUIT).get("label"))
        check("task-manager.resume-sort", wait_for(lambda: abs(centre(app, SKETCH)[1] - y) > 1),
              node(app, SKETCH).get("bounds"))
        writes(home, "aim")


def exercise(home):
    with window(home) as app:
        buttons(app, "empty", False)
        click(app, STUDIO)
        buttons(app, "group", True)
        capture(app, "selected")
        warning(app, "group", "Studio", "2 processes")
        key("Escape")  # Return is Force Quit's: the person asked for it by name.
        check("task-manager.cancel", wait_for(lambda: not node(app, DIALOG)), "Escape")
        writes(home, "cancel")
        buttons(app, "cancel", True)

        warning(app, "before-restart", "Studio", "2 processes")
        copies(home, NEW)
        check("task-manager.restart", wait_for(lambda: not node(app, DIALOG)), "same count and readings")
        status(app, "restart", "The selected processes changed. Select the app again.")
        buttons(app, "restart", False)
        writes(home, "restart")

        click(app, STUDIO + "-disclosure")
        child = STUDIO + "/" + FIRST
        check("task-manager.expanded", wait_for(lambda: node(app, child)), child)
        click(app, child)
        buttons(app, "child", True)
        warning(app, "child", "Studio", "started at", "1:00")
        writes(home, "before-confirm")
        click(app, DIALOG + "-confirm")
        first_launch = [FIRST, SANDBOX]
        writes(home, "child", *first_launch)

        click(app, STUDIO)
        buttons(app, "new-group", True)
        warning(app, "new-group", "Studio", "2 processes")
        click(app, DIALOG + "-confirm")
        new_group = [FIRST, SANDBOX, NEW]
        writes(home, "new-group", *first_launch, *new_group)

        row = node(app, RADIO)
        check("task-manager.group-only", row and "processes" not in row["label"]
              and not node(app, RADIO + "-disclosure"), row.get("label"))
        click(app, RADIO)
        buttons(app, "unsure", True)
        words = warning(app, "unsure", "Radio")
        check("task-manager.no-invented-count", "processes" not in words, words)
        click(app, DIALOG + "-confirm")
        writes(home, "unsure", *first_launch, *new_group, LOOSE, PORTAL)


def refusal(home):
    with window(home, refused=True) as app:
        # Sway lacks the desktop's Quit protocol. The request must fail visibly
        # and must never fall back to stopping the selected units.
        click(app, STUDIO)
        click(app, QUIT)
        status(app, "quit", "The desktop refused to quit “Studio”.")
        buttons(app, "quit-refused", True)
        writes(home, "quit-refused")
        capture(app, "quit-refused")

        click(app, SKETCH)
        buttons(app, "single", True)
        warning(app, "single", "Sketch")
        click(app, DIALOG + "-confirm")
        writes(home, "single", ONLY)
        buttons(app, "pending", False)
        (home / "reply").touch()
        status(app, "force", "The desktop refused to quit “Sketch”.")
        buttons(app, "force-refused", True)
        writes(home, "force-refused", ONLY)
        capture(app, "force-refused")


def missing():
    """What this session lacks to run the check. Nothing is started where anything is."""
    state = os.environ.get("SESS_STATE")
    uid = os.getuid()
    session = (state and os.environ.get("KIT_NEW_INSTANCE") == "test"
               and os.environ.get("XDG_RUNTIME_DIR") == f"{state}/xdg"
               and os.environ.get("DBUS_SESSION_BUS_ADDRESS") == f"unix:path={state}/bus"
               and os.environ.get("SWAYSOCK", "").startswith(f"{state}/xdg/sway-ipc.")
               and os.environ.get("WAYLAND_DISPLAY", "").startswith("wayland-"))
    lacks = {
        "Linux": sys.platform != "linux",
        "Kit's disposable headless session": not session,
        "the input program": not (state and (Path(state) / "vinput").is_fifo()),
        "the executable fake helper": not os.access(HELPER, os.X_OK),
        # The shipped app would read the account's own apps there.
        "an account with no app.slice of its own":
            Path(f"/sys/fs/cgroup/user.slice/user-{uid}.slice/user@{uid}.service/app.slice").exists(),
    }
    return [what for what, is_lacking in lacks.items() if is_lacking]


if __name__ == "__main__":
    lacks = missing()
    if lacks:
        not_judged("task-manager.unavailable", "this session cannot run the check", {"missing": lacks})
        sys.exit(0)
    LOG.mkdir(parents=True, exist_ok=True)
    with tempfile.TemporaryDirectory(dir=BUILD, prefix="task-manager-") as root:
        with window(Path(root) / "shipped", shipped=True) as shipped:
            empty = wait_for(lambda: node(shipped, "taskManager-table-empty").get("label") == "App activity is unavailable")
            check("task-manager.unavailable", empty, node(shipped, "taskManager-table-empty").get("label"))
            buttons(shipped, "unavailable", False)
            capture(shipped, "unavailable")
        aim(Path(root) / "aim")
        exercise(Path(root) / "actions")
        refusal(Path(root) / "refusal")
    sys.exit(len(failures))
