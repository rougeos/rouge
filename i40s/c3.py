"""Image 41: T3010/T2987 (the network goes during an environment's download) and T3040/T3015
(the note that a running environment has its old folders)."""
import json
import os
import subprocess
import sys
import time

os.environ["I38_PARTS"] = ""
H = os.path.dirname(os.path.abspath(__file__))
exec(compile(open(f"{H}/editors.py").read(), f"{H}/editors.py", "exec"))

d = p.d
TERM = "com.rougeos.Terminal"
NOTE = "Restart this environment to apply your folder changes."
p.sh(f"flatpak override --user --env=KIT_INSPECT=$XDG_RUNTIME_DIR/app/{TERM}/inspect.sock {TERM}")


def root(cmd):
    return d.call("root", cmd)["out"].strip()


def link(up):
    d.qmp([{"execute": "set_link", "arguments": {"name": "n0", "up": up}}])
    say("network", "on" if up else "OFF", "at", time.strftime("%H:%M:%S"))


def envs():
    try:
        out = p.sh("varlinkctl call --json=short $XDG_RUNTIME_DIR/rouge-environments/sessions.sock com.rougeos.Environments.List '{}'", check=False)
        got = json.loads(out.strip().splitlines()[-1])
        return {e["name"]: e for e in next(v for v in got.values() if isinstance(v, list))}
    except Exception as e:  # noqa: BLE001
        say("list failed", str(e)[:300])
        return {}


def brief(e):
    return {k: v for k, v in e.items() if k not in ("folders", "id", "color", "name")}


def received(e):
    for v in e.values():
        if isinstance(v, dict) and v.get("received"):
            return v["received"]
    return e.get("received") or 0


def tw():
    p.ui()
    return [t for t in p.texts("Terminal") if any(k in t for k in ("ownload", "network", "connection", "shell", "Shell", "Running", "Stopped", "Retry", "wait", "Wait", " of ", "MB", "B"))][:14]


def sw_():
    p.ui()
    return [t for t in p.texts("Settings") if any(k in t for k in ("ownload", "network", "connection", "Development", "wait", "Wait", "MB", "Restart", "Fedora", "Ubuntu", "Debian", "Arch"))][:10]


def throttle(on):
    """On the runner itself, so on everything the guest fetches."""
    dev = subprocess.run("ip route show default | awk '{print $5; exit}'", shell=True, capture_output=True, text=True).stdout.strip()
    if on:
        cmds = [f"tc filter add dev {dev} ingress prio 1 protocol ip u32 match u32 0 0 police rate 16mbit burst 300k drop flowid :1",
                f"tc qdisc show dev {dev}; tc filter show dev {dev} ingress | head -12"]
    else:
        cmds = [f"tc filter del dev {dev} ingress prio 1"]
    for c in cmds:
        r = subprocess.run(c, shell=True, capture_output=True, text=True)
        print("tc", c, "->", r.returncode, (r.stdout + r.stderr).strip()[:800], flush=True)


def look(tag, shot=True):
    e = envs().get("Development", {})
    got = {"at": time.strftime("%H:%M:%S"), "list": brief(e), "terminal": tw()}
    say(tag, json.dumps(got, ensure_ascii=False))
    if shot:
        p.shot(tag)
    return e, got


def terminal_front():
    p.dock(TERM)
    time.sleep(2)
    p.ui()
    w = p.window(TERM)
    if w and not w["focused"]:
        p.dock(TERM)


def d1():
    throttle(True)
    p.open_settings()
    p.developer_mode_on()
    p.area("environments")
    p.wait_node(ENVS + "-new")
    time.sleep(2)
    say("Settings list right after:", sw_())
    p.shot("net-settings-first")
    terminal_front()
    time.sleep(6)
    e, got = look("net-terminal-before-press")
    say("all terminal words", p.texts("Terminal"))
    end = time.monotonic() + 300
    while time.monotonic() < end and not received(e) > 40_000_000 and e.get("setup", {}).get("state") != "ready":
        time.sleep(1)
        e = envs().get("Development", {})
    say("downloading:", brief(e))
    p.ui()
    say("Settings list while it downloads:", p.texts("Settings")[-10:])
    p.shot("net-settings-downloading")
    link(False)
    gone = time.monotonic()
    for i in range(6):
        time.sleep(8)
        e, got = look(f"net-off-{i}", shot=i in (0, 2, 5))
        say("setup:", e.get("setup"))
    verdict("T3010 the list says no_network while the network is gone", "no_network" in json.dumps(e.get("setup")), list=brief(e), seconds=round(time.monotonic() - gone))
    say("all terminal words, network gone, no press", p.texts("Terminal"))
    # Settings meanwhile: list and page.
    p.dock("com.rougeos.Settings")
    time.sleep(2)
    p.ui()
    say("Settings list, network gone:", p.texts("Settings")[-14:])
    p.shot("net-off-settings-list")
    p.open_environment(e["id"])
    say("Settings page, network gone:", p.texts("Settings")[-16:])
    p.shot("net-off-settings-page")
    # A press in Terminal while the network is gone.
    terminal_front()
    p.press(f"terminal-new-{e['id']}", "Terminal", TERM)
    for i in range(3):
        time.sleep(6)
        e2, got = look(f"net-off-pressed-{i}", shot=i != 1)
    say("all terminal words after the press, network gone", p.texts("Terminal"))
    before = received(e2)
    say("setup before the network is back:", e2.get("setup"))
    link(True)
    back = time.monotonic()
    for i in range(12):
        time.sleep(5)
        e, got = look(f"net-back-{i}", shot=i in (0, 1, 3, 8))
        say("setup:", e.get("setup"))
        if e.get("setup", {}).get("state") == "ready":
            break
    throttle(False)
    end = time.monotonic() + 300
    ready = ""
    while time.monotonic() < end and not ready:
        ready = root(f"ls /home/g38/config/environments/{e['id']}/image-ready 2>/dev/null")
        time.sleep(5)
    verdict("T3010 the network back, no press: the download goes on by itself and ends", ready, seconds=round(time.monotonic() - back), before=before)
    time.sleep(12)
    look("net-done")
    say("all terminal words at the end", p.texts("Terminal"))


def running(eid):
    return root(f"ps -u g38 -o args= | grep -E 'conmon' | grep -v grep | head -3 | cut -c1-80; cat /run/user/$(id -u g38)/rouge-environments/view-{eid} 2>/dev/null | head -5")


def note():
    p.ui()
    return any(NOTE in t for t in p.texts("Settings"))


def note_becomes(want, seconds=20):
    end = time.monotonic() + seconds
    while time.monotonic() < end:
        if note() == want:
            return True
        time.sleep(2)
    return False


def state_of(eid):
    e = next((e for e in envs().values() if e["id"] == eid), {})
    return {k: e.get(k) for k in ("folders", "restart_needed", "state")}


def page(eid):
    p.open_settings()
    p.area("environments")
    p.open_environment(eid)


def remove_folder(name):
    p.ui()
    tid = next(t for t, label in p.remove_buttons(ENVS + "-folders") if name in (label or ""))
    say("remove buttons", p.remove_buttons(ENVS + "-folders"))
    p.press(tid)
    time.sleep(3)


def reopen_settings():
    p.sh("systemctl --user stop app-com.rougeos.Settings.service; true", check=False)
    time.sleep(4)


def d2():
    eid = envs()["Development"]["id"]
    # Something of the person's runs: a shell in Terminal.
    terminal_front()
    p.ui()
    if p.node(f"terminal-new-{eid}", "Terminal"):
        p.press(f"terminal-new-{eid}", "Terminal", TERM)
    time.sleep(20)
    p.shot("note-shell")
    say("runs:", running(eid))
    page(eid)
    p.shot("note-page-before")
    verdict("T3040 no note before a change", not note(), state=state_of(eid))
    p.add_folder(ENVS + "-folders-add", "Alpha")
    ok = note_becomes(True)
    p.shot("note-added")
    verdict("T3040 a folder added while it runs: the note comes", ok, state=state_of(eid), page=p.texts()[-12:])
    remove_folder("Alpha")
    ok = note_becomes(False)
    p.shot("note-changed-back")
    verdict("T3040 the change taken back: the note goes", ok, state=state_of(eid))
    p.add_folder(ENVS + "-folders-add", "Alpha")
    verdict("T3040 added again: the note comes", note_becomes(True), state=state_of(eid))
    reopen_settings()
    page(eid)
    ok = note_becomes(True, 10)
    p.shot("note-anew")
    verdict("T3040 Settings opened anew says it too", ok, state=state_of(eid))
    p.area("general")
    page(eid)
    verdict("T3040 after another page and back", note_becomes(True, 10))
    # The shell ends: nothing of the person's runs.
    terminal_front()
    p.type("exit\n")
    time.sleep(6)
    p.shot("note-shell-exited")
    say("runs after exit:", running(eid), state_of(eid))
    p.dock("com.rougeos.Settings")
    time.sleep(6)
    ok = note_becomes(False, 15)
    p.shot("note-after-exit")
    verdict("T3040 the shell has ended, Settings taken to the front: the note is gone (where nothing runs any more)", ok or bool(state_of(eid).get("restart_needed")), note=note(), state=state_of(eid))
    # A shell again, then another folder change, then stop from outside while the page is open.
    p.sh("systemctl --user stop 'app-com.rougeos.Terminal*'; flatpak kill com.rougeos.Terminal; true", check=False)
    time.sleep(4)
    p.dock(TERM)
    time.sleep(8)
    p.ui()
    say("terminal opened again:", tw())
    if p.node(f"terminal-new-{eid}", "Terminal"):
        p.press(f"terminal-new-{eid}", "Terminal", TERM)
    time.sleep(15)
    page(eid)
    p.add_folder(ENVS + "-folders-add", "Beta")
    verdict("T3040 a new shell, a folder added: the note comes", note_becomes(True), state=state_of(eid))
    p.sh(f"{RE} stop {eid} </dev/null 2>&1 | tail -5; true", check=False)
    time.sleep(8)
    say("after stop:", state_of(eid))
    ok = note_becomes(False, 10)
    p.shot("note-after-stop")
    verdict("T3040 stopped by command, the page left alone: the note goes", ok, state=state_of(eid))
    if not ok:
        w = p.window("com.rougeos.Settings")
        terminal_front()
        p.dock("com.rougeos.Settings")
        ok = note_becomes(False, 15)
        p.shot("note-after-stop-refocus")
        verdict("T3040 stopped, Settings left and taken again: the note goes", ok, state=state_of(eid))
    reopen_settings()
    page(eid)
    time.sleep(5)
    verdict("T3040 after the stop, opened anew: no note", not note(), state=state_of(eid))
    say("terminal at the end", tw())


part(p, "d1", d1)
summary()
