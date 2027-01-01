"""Image 42: T2968 (VS Code's own dialogs come in front) and T3043 (no empty picture as a terminal goes)."""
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


TERM = "com.rougeos.Terminal"
SETTINGS = "com.rougeos.Settings"


def wins():
    p.ui()
    return [{k: w.get(k) for k in ("id", "app_id", "box", "title", "focused", "attention", "x", "y", "width", "height")} for w in p.u["windows"]]


def code_wins(u):
    return [w for w in u if w["box"] == CODE or str(w["app_id"]).lower() in ("code", CODE)]


def dock(app):
    p.dock(app)
    time.sleep(2)


def install():
    p.open_settings()
    p.developer_mode_on()
    p.area("environments")
    p.wait_node(ENVS + "-new")
    S["Dev"] = p.envs()["Development"]
    p.sh("systemd-run --user --quiet --unit=i38-install --property=RemainAfterExit=yes flatpak install --user -y --noninteractive flathub com.visualstudio.code")
    end = time.monotonic() + 600
    while time.monotonic() < end:
        time.sleep(15)
        state = p.sh("systemctl --user show -P SubState -P Result i38-install.service", check=False).split()
        if "running" not in state and "start" not in state:
            break
    say("install:", state, p.sh("flatpak list --app --columns=application,version", check=False))
    p.sh("mkdir -p Projects && echo hello > Projects/a.txt", check=False)
    launch(CODE, f"{U}/Projects")
    p.shot("code-open")
    say("windows:", wins())


def dialog_case(step, before):
    """A new window of the editor's: in front, with the keyboard."""
    end = time.monotonic() + 25
    new = []
    while time.monotonic() < end and not new:
        time.sleep(1)
        now = wins()
        new = [w for w in now if w["id"] not in before]
    time.sleep(3)
    now = wins()
    new = [w for w in now if w["id"] not in before]
    p.shot(step)
    say(step, "windows:", now)
    return new


def t2968():
    for name, act in (("open-folder", lambda: (d.key("ctrl+k"), d.key("ctrl+o"))), ("restart-question", lambda: restart("native"))):
        dock(CODE)
        p.ui()
        before = {w["id"] for w in wins()}
        say(name, "before:", wins())
        act()
        new = dialog_case(name, before)
        verdict(f"T2968 {name}: a dialog opens in front of VS Code, with the keyboard", new and new[-1]["focused"], new=new, all=wins())
        if not new:
            continue
        ids = {w["id"] for w in new}
        dock(SETTINGS)
        p.shot(name + "-behind-settings")
        say("settings in front:", wins())
        dock(CODE)
        time.sleep(2)
        now = wins()
        p.shot(name + "-after-dock")
        got = [w for w in now if w["id"] in ids]
        verdict(f"T2968 {name}: a press on VS Code in the dock brings the dialog forward with the keyboard", got and got[-1]["focused"], windows=now)
        d.key("esc")
        time.sleep(3)
        say(name, "after Escape:", wins())
    # Not asked for by the person: it must not take the keyboard from another app.
    dock(CODE)
    time.sleep(1)
    dock(SETTINGS)
    before = {w["id"] for w in wins()}
    restart("custom")
    new = dialog_case("unasked", before)
    now = wins()
    front = [w for w in now if w["focused"]]
    verdict("T2968 another app in front: VS Code's question does not take the keyboard", new and front and front[-1]["app_id"] == SETTINGS and not new[-1]["focused"], new=new, all=now)
    dock(CODE)
    now = wins()
    p.shot("unasked-after-dock")
    got = [w for w in now if new and w["id"] == new[-1]["id"]]
    verdict("T2968 ... and a press on VS Code in the dock brings it", got and got[-1]["focused"], windows=now)
    d.key("esc")
    time.sleep(2)


def restart(style):
    """A setting that VS Code says needs a restart, written where its settings are."""
    code = ("import json,glob,os,sys\n"
            "at=[]\n"
            "for base,dirs,files in os.walk(os.path.expanduser('~')):\n"
            "    if base.endswith('Code/User'): at.append(base)\n"
            "    if base.count('/')>8: dirs[:]=[]\n"
            "print(at)\n"
            "f=os.path.join(at[0],'settings.json')\n"
            "d=json.load(open(f)) if os.path.exists(f) else {}\n"
            f"d['window.titleBarStyle']='{style}'\n"
            "json.dump(d,open(f,'w'))\n")
    say("setting:", p.sh(f"echo {base64.b64encode(code.encode()).decode()} | base64 -d | python3", check=False)[-300:])


def burst(name, count=24):
    """Quick pictures, as fast as the machine gives them; the keys before them go on the same line."""
    shots = [{"execute": "screendump", "arguments": {"filename": f"{OUT}/{name}-{i:02}.png", "format": "png"}} for i in range(count)]
    return shots


def act_and_film(name, events):
    cmds = [{"execute": "input-send-event", "arguments": {"events": e}} for e in events] + burst(name)
    t = time.monotonic()
    d.qmp(cmds)
    say(name, "24 pictures in", round(time.monotonic() - t, 2), "s")


def click_events(x, y):
    b = lambda down: [{"type": "btn", "data": {"down": down, "button": "left"}}]
    return [d.pointer(x, y), b(True), b(False)]


def term_words():
    p.ui()
    return p.texts("Terminal")


def t3043():
    p.sh("flatpak override --user --env=KIT_INSPECT=$XDG_RUNTIME_DIR/app/com.rougeos.Terminal/inspect.sock com.rougeos.Terminal")
    dock(TERM)
    time.sleep(5)
    p.ui()
    eid = S["Dev"]["id"]
    p.press("terminal-new-" + eid, "Terminal", TERM)
    p.until("a shell", lambda u: self_has("terminal-split-below"), 420)
    time.sleep(6)
    p.type("seq 1 30\n")
    time.sleep(2)
    d.key("ctrl+shift+t")
    time.sleep(4)
    p.type("seq 100 130\n")
    time.sleep(2)
    p.shot("two-tabs")
    say("tabs:", [(n[0], n[1], n[2]) for n in p.nodes("Terminal") if "tab" in str(n[0]).lower() or n[1] == "tab" or "Close" in str(n[2])])
    closes = [n for n in p.nodes("Terminal") if n[1] == "button" and str(n[2]).startswith("Close") and n[0] != "terminal-close-pane"]
    say("close buttons:", closes)
    if not closes:
        return verdict("T3043 a tab's close button is found (script)", False)
    w = p.window(TERM)
    act_and_film("beside", click_events(*p.point(w, closes[-1])))
    time.sleep(3)
    p.shot("beside-after")
    say("words after:", term_words())
    # The last tab: the window goes.
    p.type("seq 200 230\n")
    time.sleep(2)
    p.shot("last-before")
    act_and_film("last", d.key_events("ctrl+shift+w"))
    time.sleep(3)
    p.shot("last-after")
    say("windows:", wins())


def self_has(nid):
    return p.node(nid, "Terminal")


part(p, "install", install)
part(p, "t2968", t2968)
part(p, "t3043", t3043)
summary()
