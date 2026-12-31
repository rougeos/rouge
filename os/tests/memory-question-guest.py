#!/usr/bin/env python3
"""Integrity MG2's part in the guest (task T1622): memory runs out under a person's desktop, with the guard and the
desktop as the image ships them. The keys come from outside, on the machine's own keyboard
(os/tests/integrity_memory.py).

Run as root, beside first-question-guest.py, whose account and sign-in this uses, and guest_lib.py:

    sign-in    an account, its sign-in and its desktop
    load       an app with a window, one without, one of ours, and one that takes memory without end
    open-ours  the app of ours is asked to open, over the session bus as a launcher asks
    state      one line of JSON: the desktop's question and where its keyboard is, and the person's units
"""
import importlib.util
import json
import os
import pwd
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import guest_lib  # noqa: E402

spec = importlib.util.spec_from_file_location("first_question", os.path.join(HERE, "first-question-guest.py"))
desk = importlib.util.module_from_spec(spec)
spec.loader.exec_module(desk)
desk.USER, desk.PASSWORD, desk.HOME = "mg2q", "mg2q-Tested-1622", "/home/mg2q"

APPS = {"Window": "/usr/libexec/rouge-test/graphics/rouge-gfx-client shm --size 480x300 --seconds 3600",
        "Idle": "sleep 3600",
        "Hog": "/usr/libexec/rouge/test-memload fill 100000 --rate 500 --seed 1"}


def unit(name):
    return f"app-com.rougeos.{name}@1.service"


def start(name):
    desk.as_person(lambda: desk.must(f"systemd-run --user -q --collect --unit='{unit(name)}' --slice=app.slice -- {APPS[name]}"))


def open_ours():
    """Settings, which runs only while it has a window: a start of it is the bus's to make."""
    desk.as_person(lambda: desk.must("busctl --user --timeout=60 call com.rougeos.Settings /com/rougeos/Settings "
                                     "org.freedesktop.Application Activate 'a{sv}' 0"))


def sign_in():
    desk.no_other_apps()
    desk.must(f"rouge-accounts create {desk.USER} --size 1G", {"NEWPASSWORD": desk.PASSWORD})
    desk.sign_in()


NOBODY = "mg2n"


def no_desktop():
    """A second person with a service manager and an app, and no desktop: nobody could be asked about theirs."""
    desk.must(f"rouge-accounts create {NOBODY} --size 512M", {"NEWPASSWORD": desk.PASSWORD})
    desk.must(f"rouge-accounts signin {NOBODY}", {"PASSWORD": desk.PASSWORD})
    desk.must(f"systemctl start user@{pwd.getpwnam(NOBODY).pw_uid}.service")
    desk.must(f"systemd-run -M {NOBODY}@.host --user -q --collect --unit='{unit('Nobody')}' --slice=app.slice -- sleep 3600")


def unasked_frozen():
    """Whether their app is frozen; None where it has no process, or before they have an account."""
    try:
        uid = pwd.getpwnam(NOBODY).pw_uid
    except KeyError:
        return None
    group = f"/sys/fs/cgroup/user.slice/user-{uid}.slice/user@{uid}.service/app.slice/{unit('Nobody')}"
    try:
        with open(f"{group}/cgroup.freeze") as f:
            return f.read().strip() == "1"
    except OSError:
        return None


def units():
    """Each unit of the person's manager that has a process: its path from the manager's, and whether it is frozen."""
    uid = pwd.getpwnam(desk.USER).pw_uid
    top = f"/sys/fs/cgroup/user.slice/user-{uid}.slice/user@{uid}.service"
    found = {}
    for folder, _, files in os.walk(top):
        if not folder.endswith((".service", ".scope")) or "cgroup.freeze" not in files or folder == top:
            continue
        try:
            with open(f"{folder}/cgroup.events") as f:
                events = f.read().split("\n")
            with open(f"{folder}/cgroup.freeze") as f:
                frozen = f.read().strip() == "1"
        except OSError:
            continue  # it ended since it was listed
        if "populated 1" in events:
            found[folder[len(top) + 1:]] = frozen
    return found


def tree(found):
    run = f"/run/user/{os.getuid()}"
    seen = {"nobody": unasked_frozen(), "surface": False, "question": False, "focus": None, "rows": [], "windows": 0, "units": found, "errors": []}
    try:
        control = os.path.join(run, sorted(n for n in os.listdir(run) if n.endswith(".control"))[0])
        seen["windows"] = len(desk.ask(control, {"cmd": "windows"})["windows"])
        said = desk.ask(f"{run}/g38.sock", {"op": "tree"})["ok"]
        for n in (n for top in (said if isinstance(said, list) else [said]) for n in desk.nodes(top)):
            id = n.get("id") or ""
            seen["surface"] |= id == "memory-surface"
            seen["question"] |= id == "memory-question"
            if id.startswith("memory-app-") and id.endswith("-label"):
                seen["rows"].append(id[len("memory-app-"):-len("-label")])
            if id.startswith("memory-") and "focused" in (n.get("states") or []):
                seen["focus"] = id
    except (OSError, ValueError, LookupError, TypeError) as e:
        seen["errors"].append(f"{type(e).__name__}: {e}")
    print(json.dumps(seen))


def main():
    guest_lib.test_machine_only()
    what = sys.argv[1]
    if what == "sign-in":
        sign_in()
    elif what == "load":
        start("Window")
        start("Idle")
        open_ours()
        start("Hog")
        no_desktop()
    elif what == "open-ours":
        open_ours()
    elif what == "state":
        found = units()
        desk.as_person(lambda: tree(found))
    else:
        sys.exit(__doc__)


if __name__ == "__main__":
    main()
