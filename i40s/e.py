"""Image 41: T3023 (the first press on Link) and T3005 (a file dialog of a program that is not in front)."""
import base64
import json
import os
import sys
import time

os.environ["I38_PARTS"] = ""
H = os.path.dirname(os.path.abspath(__file__))
exec(compile(open(f"{H}/editors.py").read(), f"{H}/editors.py", "exec"))

d = p.d


def root(cmd):
    return d.call("root", cmd)["out"].strip()


ASK = open("os/tests/dialogs-guest.py").read().split("APP = r'''", 1)[1].split("'''", 1)[0]
root(f"echo {base64.b64encode(ASK.encode()).decode()} | base64 -d > /run/g7/ask.py; chmod 644 /run/g7/ask.py; wc -l /run/g7/ask.py")


def e1():
    p.open_settings()
    p.developer_mode_on()
    p.area("environments")
    p.wait_node(ENVS + "-new")
    envs = p.envs()
    S["Dev"] = envs["Development"]
    p.sh("systemd-run --user --quiet --unit=i38-install --property=RemainAfterExit=yes flatpak install --user -y --noninteractive flathub com.visualstudio.code")
    end = time.monotonic() + 600
    while time.monotonic() < end:
        time.sleep(15)
        state = p.sh("systemctl --user show -P SubState -P Result i38-install.service", check=False).split()
        if "running" not in state and "start" not in state:
            break
    say("install:", state, p.sh("flatpak list --app --columns=application,version", check=False))
    eid = S["Dev"]["id"]
    end = time.monotonic() + 420
    while time.monotonic() < end and not root(f"ls /home/g38/config/environments/{eid}/image-ready 2>/dev/null"):
        time.sleep(5)
    p.sh("mkdir -p Projects && printf '{ pwd; } > ran.txt 2>&1\\n' > Projects/w", check=False)
    # The first question of this desktop: whether the editor may open. Answered with one press.
    launch(CODE, f"{U}/Projects")
    p.shot("editor-open")
    p.ui()
    asked = [n for n in p.u["shell"] if (n[0] or "").startswith("question-")]
    verdict("T3023 control: the question before the editor's first start went with one press", editor_window(CODE) and not asked, left=[n[2] for n in asked])
    def dev():
        p.open_settings()
        p.area("environments")
        p.open_environment(eid)
    dev()
    p.press(f"{ENVS}-{CODE}")
    p.wait_node(f"{ENVS}-confirm-confirm")
    p.press(f"{ENVS}-confirm-confirm")
    time.sleep(4)
    say("linked:", record(CODE))
    dev()
    n = p.node(f"{ENVS}-{CODE}")
    if "checked" in (n[4] or []):
        p.press(f"{ENVS}-{CODE}")
        if p.node(f"{ENVS}-confirm-confirm") or (time.sleep(2), p.ui(), p.node(f"{ENVS}-confirm-confirm"))[-1]:
            p.press(f"{ENVS}-confirm-confirm")
        time.sleep(4)
    say("unlinked:", record(CODE))
    focus(CODE)
    say("command with no link:", plain_command(CODE, "no link")[-300:])
    if not verdict("T3023 the link question comes", wait_card("A"), record=record(CODE)):
        return
    time.sleep(3)
    held("link-confirm", "A-first-press")
    linked = any(n[0] == "link-start-again" for n in card())
    verdict("T3023 the FIRST press on Link links", linked, card=[n[2] for n in card() if n[2]], record=record(CODE))
    if not linked and card():
        held("link-confirm", "A-second-press")
        say("second press:", [n[2] for n in card() if n[2]], record(CODE))
    if card():
        held("link-close", "A-close")
    say("card after close:", [n[2] for n in card() if n[2]])


def portal(where, token):
    """An app asks for a file and names no window; the asker stays until answered."""
    job = json.dumps({"method": "OpenFile", "token": token, "options": {}})
    if where == "code":
        pid = flatpak_pid(CODE)
        root(f"systemd-run --quiet --collect --unit=i41-{token} sh -c \"timeout 300 nsenter -t {pid} -m -S $(id -u g38) -G $(id -g g38) "
             f"/usr/bin/env DBUS_SESSION_BUS_ADDRESS=unix:path=/run/flatpak/bus /usr/bin/python3 - '{job.replace(chr(34), chr(92)+chr(34))}' < /run/g7/ask.py > /run/g7/{token}.log 2>&1\"")
    else:
        p.sh(f"systemd-run --user --quiet --collect --unit=i41-{token} sh -c 'timeout 300 python3 /run/g7/ask.py '\\''{job}'\\'' > /tmp/{token}.log 2>&1'")
    time.sleep(6)
    p.ui()
    say(token, "asker:", root(f"cat /run/g7/{token}.log 2>/dev/null | cut -c1-200 | head -5; systemctl is-active i41-{token}"),
        p.sh(f"cat /tmp/{token}.log 2>/dev/null | head -5 | cut -c1-200; true", check=False))


def windows_():
    return [{k: w.get(k) for k in ("id", "app_id", "focused", "dialog", "attention", "x", "y", "width", "height")} for w in p.u["windows"]]


def dock_words():
    return [(n[0], n[2], n[4]) for n in p.u["shell"] if (n[0] or "").startswith("dock-")]


def close_dialog(token):
    root(f"systemctl stop i41-{token} 2>/dev/null; true")
    p.sh(f"systemctl --user stop i41-{token} 2>/dev/null; true", check=False)
    time.sleep(3)
    p.ui()


def in_front(app):
    p.dock(app)
    time.sleep(2)
    p.ui()
    w = p.window(app)
    if w and not w["focused"]:
        p.dock(app)
    p.ui()


def e2():
    if not editor_window(CODE):
        launch(CODE, f"{U}/Projects")
    # The editor is in front and asks: the control.
    focus(CODE)
    portal("code", "front")
    say("windows:", windows_())
    p.shot("dialog-front")
    dlg = [w for w in p.u["windows"] if w["dialog"]]
    verdict("T3005 control: the editor in front asks and names no window: the dialog is in front with the keyboard", dlg and dlg[-1]["focused"], windows=windows_())
    close_dialog("front")
    # Settings is in front, as large as it goes.
    p.open_settings()
    in_front("com.rougeos.Settings")
    w = p.window("com.rougeos.Settings")
    d.key("meta_l+up")
    time.sleep(2)
    p.ui()
    p.shot("before-behind")
    say("dock before:", dock_words())
    portal("code", "behind")
    say("windows:", windows_())
    say("dock after:", dock_words())
    p.shot("dialog-behind")
    dlg = [w for w in p.u["windows"] if w["dialog"]]
    front = [w for w in p.u["windows"] if w["focused"]]
    verdict("T3005 the editor not in front: its dialog does not take the keyboard", dlg and not dlg[-1]["focused"] and front and front[-1]["app_id"] == "com.rougeos.Settings", windows=windows_())
    verdict("T3005 ... and it is marked as asking for attention", any(w.get("attention") for w in p.u["windows"]), windows=windows_())
    p.type("alpha")
    time.sleep(2)
    p.shot("typed-into-settings")
    p.ui()
    say("typed; settings search", [(n[0], n[2], n[4]) for n in p.nodes() if (n[0] or "") == "settings-search"])
    # Pressing its app's icon brings the dialog.
    p.dock(CODE)
    time.sleep(3)
    p.ui()
    p.shot("dialog-after-dock")
    dlg = [w for w in p.u["windows"] if w["dialog"]]
    verdict("T3005 a press on its app in the dock brings the dialog, with the keyboard", dlg and dlg[-1]["focused"], windows=windows_())
    close_dialog("behind")
    # A program with no window of its own.
    in_front("com.rougeos.Settings")
    portal("host", "nowindow")
    say("windows:", windows_())
    say("dock:", dock_words())
    p.shot("dialog-nowindow")
    dlg = [w for w in p.u["windows"] if w["dialog"]]
    front = [w for w in p.u["windows"] if w["focused"]]
    verdict("T3005 a program with no window: its dialog does not take the keyboard", front and front[-1]["app_id"] == "com.rougeos.Settings", windows=windows_())
    say("for the record: marked / seen:", windows_())
    close_dialog("nowindow")


part(p, "e1", e1)
part(p, "e2", e2)
summary()
