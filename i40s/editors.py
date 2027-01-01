"""Two environments and VS Code, then Zed, linked to both."""
import json
import os
import shlex
import sys
import time

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from common import *  # noqa: E402,F401,F403

p = start(D)  # noqa: F821
U = "/home/g38/files"
CODE, ZED = "com.visualstudio.code", "dev.zed.Zed"
S = {}


def flatpak_pid(app):
    """The app's own sandbox, not one that it makes inside (an editor's helpers have no folders)."""
    out = p.sh("flatpak ps --columns=application,child-pid 2>&1 || true", check=False)
    pids = [l.split()[1] for l in out.splitlines() if l.split()[:1] == [app]]
    if not pids:
        return None
    r = p.d.call("root", " ".join(f"grep -qa 'zypak-helper.child' /proc/{i}/cmdline || echo main {i};" for i in pids))
    main = [l.split()[1] for l in r["out"].splitlines() if l.startswith("main ")]
    return (main or pids)[0]


def app_sees(app):
    """Which of the folders' files the running app's sandbox has, read in its own mount namespace."""
    pid = flatpak_pid(app)
    if not pid:
        return None
    files = ("Alpha/alpha.txt", "Beta/beta.txt", "Beside/secret.txt", "Projects/projects.txt")
    r = p.d.call("root", " ".join(f"if nsenter -t {pid} -m test -e {U}/{f}; then echo {f.split('/')[0]}; fi;" for f in files))
    got = sorted(w for w in r["out"].split() if w in ("Alpha", "Beta", "Beside", "Projects"))
    if not got:
        say("sandbox:", p.d.call("root", f"tr '\\0' ' ' </proc/{pid}/cmdline | cut -c1-200; echo; grep -E 'g38' /proc/{pid}/mountinfo | cut -d' ' -f4,5 | head -20; "
                                       f"nsenter -t {pid} -m ls -la {U} 2>&1 | head")["out"])
    return got


def plain_command(app, mark):
    """A command the running app sends to the computer with no terminal: in the sandbox's files, as the person."""
    pid = flatpak_pid(app)
    r = p.d.call("root", f"timeout 60 nsenter -t {pid} -m -S $(id -u g38) -G $(id -g g38) "
                         f"/usr/bin/env DBUS_SESSION_BUS_ADDRESS=unix:path=/run/flatpak/bus "
                         f"/usr/bin/flatpak-spawn --host sh -c 'cat /var/tmp/envname' 2>&1; echo rc=$?")
    say(f"plain command {mark}:", r["out"][-600:])
    return r["out"]


def ran():
    out = p.sh("for f in Alpha Beta; do if [ -e $f/ran.txt ]; then echo $f: $(cat $f/ran.txt); fi; done", check=False)
    return out.strip()


def launch(app, folder=None):
    p.sh(f"systemd-run --user --quiet --collect --unit=i38-{app.split('.')[-1]}-{int(time.time())} flatpak run {app} {folder or ''}")
    end = time.monotonic() + 120
    while time.monotonic() < end:
        u = p.ui()
        if any(w["box"] == app for w in u["windows"]):
            break
        card = [n for n in u["shell"] if (n[0] or "").startswith("question-")]
        if card:
            # The system's question at an app's first start: its defaults, and Open.
            button = next((n for n in card if n[1] == "button" and n[2] and n[2].strip("\u2068\u2069") == "Open"), None)
            say("first start question:", [(n[0], n[1], n[2], n[4]) for n in card if n[2]])
            p.shot("question-" + app.split(".")[-1])
            if button:
                time.sleep(2)
                x, y, w, h = button[3]
                p.d.click(x + w / 2, y + h / 2)
        time.sleep(3)
    time.sleep(15)
    p.ui()
    if app == CODE and not S.get("welcomed") and editor_window(app):
        # Its own welcome at the first start: closed, as its cross.
        p.shot("code-welcome")
        p.d.key("esc")
        time.sleep(5)
        p.shot("code-after-welcome")
        S["welcomed"] = True
    w = editor_window(app)
    if app == ZED and w:
        # No graphics card here: Zed's own dialog, Skip; then its own question of trust, Enter.
        p.shot("zed-first")
        p.d.click(w["x"] + w["width"] / 2, w["y"] + w["height"] / 2 + 106)
        time.sleep(3)
        p.d.key("ret")
        time.sleep(3)
        p.shot("zed-ready")
    p.ui()
    say("windows:", [(w["box"] or w["app_id"], w["title"], w["focused"]) for w in p.u["windows"]])
    if not flatpak_pid(app):
        say(app, "is not running:", p.sh("journalctl --user -o cat --since=-3min | grep -i -E 'code|zed' | tail -15", check=False))


def editor_window(app):
    p.ui()
    return next((w for w in p.u["windows"] if w["box"] == app), None)


def focus(app):
    w = editor_window(app)
    if w and not w["focused"]:
        p.dock(app)
        w = editor_window(app)
    if w and not w["focused"]:
        p.shot("dock-did-not-raise")
        say("the dock press did not bring", app, "forward; windows:", [(x["box"] or x["app_id"], x["focused"]) for x in p.u["windows"]])
        p.d.click(w["x"] + 60, w["y"] + w["height"] * 0.55)  # a part of it that shows
        time.sleep(2)
        say(app, "focused now:", editor_window(app)["focused"])


def terminal_run(app, tag, words="sh w", new=True):
    """In the editor's own terminal: runs `sh w` in whatever folder it opens in; returns what it wrote."""
    focus(app)
    p.sh("rm -f Alpha/ran.txt Beta/ran.txt", check=False)
    p.d.key("ctrl+shift+grave_accent" if new and app == CODE else "ctrl+grave_accent")
    time.sleep(12)
    if app == CODE and not S.get("trusted"):
        p.shot(f"{tag}-trust")
        p.d.key("ret")  # the editor's own "Trust Folder & Continue"
        S["trusted"] = True
    time.sleep(20)
    p.shot(f"{tag}-terminal")
    p.type(words + "\n")
    end = time.monotonic() + 40
    while time.monotonic() < end:
        time.sleep(3)
        if ran():
            break
    p.shot(f"{tag}-after")
    got = ran()
    say(f"{tag}: terminal ran:", repr(got))
    return got


def quit_app(app):
    focus(app)
    p.d.key("ctrl+q")
    end = time.monotonic() + 30
    while time.monotonic() < end and flatpak_pid(app):
        time.sleep(2)
    if flatpak_pid(app):
        p.shot("would-not-quit")
        say(app, "did not quit by Ctrl+Q; ended by flatpak kill")
        p.sh(f"flatpak kill {app} || true")
        time.sleep(4)


def switch(env, app, tag):
    """Presses APP's switch on ENV's page and returns the question's sentence."""
    p.open_settings()
    p.open_environment(S[env]["id"])
    p.press(f"{ENVS}-{app}")
    p.wait_node(f"{ENVS}-confirm-confirm")
    said = [t for t in p.texts() if len(t) > 45 and ("use" in t or "ommand" in t)]
    p.shot(f"{tag}-question")
    say(f"{tag}: question:", said, [t for t in p.texts() if t.endswith("?")])
    return said


def confirm(env, app, tag):
    p.press(f"{ENVS}-confirm-confirm")
    time.sleep(5)
    p.ui()
    n = p.node(f"{ENVS}-{app}")
    on = bool(n and "checked" in (n[4] or []))
    p.shot(f"{tag}-done")
    record = p.d.call("root", f"cat /home/g38/apps/{app}/rouge-link 2>&1 || true")["out"]
    say(f"{tag}: switch on={on}; record:", record[:900])
    return on


def b1():
    p.open_settings()
    p.developer_mode_on()
    p.area("environments")
    p.wait_node(ENVS + "-new")
    for name in ("Alpha", "Beta"):
        p.add_environment(name, [name])
        p.to_list()
    envs = p.envs()
    S.update(Alpha=envs["Alpha"], Beta=envs["Beta"])
    verdict("2 two environments Alpha and Beta, one folder each, made in Settings",
            S["Alpha"]["folders"] == [f"{U}/Alpha"] and S["Beta"]["folders"] == [f"{U}/Beta"], envs=envs)
    for name in ("Alpha", "Beta"):
        say(p.in_env(S[name]["id"], f"echo {name} > /var/tmp/envname; chmod 644 /var/tmp/envname; head -1 /etc/os-release", timeout=900))
    p.sh("for f in Alpha Beta; do printf '{ cat /var/tmp/envname; pwd; } > ran.txt 2>&1\\n' > $f/w; "
         "printf 'while :; do date +%%s > beat; sleep 1; done\\n' > $f/s; done")
    # Apps installed while the page is open.
    p.open_environment(S["Alpha"]["id"])
    say("apps before the editors:", p.texts())


def b2():
    p.sh("flatpak remotes --user --show-details 2>&1 | cut -c1-200 || true", check=False)
    p.sh("systemd-run --user --quiet --unit=i38-install --property=RemainAfterExit=yes "
         "flatpak install --user -y --noninteractive flathub com.visualstudio.code dev.zed.Zed")
    end = time.monotonic() + 600
    while time.monotonic() < end:
        time.sleep(15)
        state = p.sh("systemctl --user show -P SubState -P Result i38-install.service", check=False).split()
        if "running" not in state and "start" not in state:
            break
    say("install:", state, p.sh("flatpak list --app --columns=application,version", check=False))
    say("install log:", p.sh("journalctl --user -u i38-install -o cat | tail -8", check=False))
    time.sleep(8)
    p.ui()
    p.shot("apps-appeared")
    unasked = bool(p.node(f"{ENVS}-{CODE}") and p.node(f"{ENVS}-{ZED}"))
    say("switches on the open page after an install by command, with nothing done:", unasked)
    w = p.window("com.rougeos.Settings")
    p.d.click(w["x"] + w["width"] + 60, w["y"] + 300)  # the desktop
    time.sleep(1)
    p.d.click(w["x"] + w["width"] / 2, w["y"] + 14)
    time.sleep(8)
    p.ui()
    p.shot("apps-after-refocus")
    verdict("6 editors installed by command while the page was open show their switches (without a reload, or on return to the window)",
            p.node(f"{ENVS}-{CODE}") and p.node(f"{ENVS}-{ZED}"), unasked=unasked, texts=p.texts()[-12:])


def b3():
    S["q1"] = switch("Alpha", CODE, "link-alpha")
    verdict("2 VS Code linked to Alpha by the switch", confirm("Alpha", CODE, "link-alpha"), said=S["q1"])
    S["q2"] = switch("Beta", CODE, "link-beta")
    verdict("2 VS Code linked to Beta too", confirm("Beta", CODE, "link-beta"), said=S["q2"])
    say("Beta page:", p.texts())
    launch(CODE, f"{U}/Alpha")
    p.shot("code-start")
    p.d.key("ret")  # the default of the trust question
    time.sleep(6)
    p.shot("code-trusted")
    seen = app_sees(CODE)
    verdict("2 VS Code has both environments' folders and nothing beside", seen == ["Alpha", "Beta"], sees=seen)
    got = terminal_run(CODE, "code-1", new=False)
    verdict("2 VS Code's own terminal runs in Alpha, the first link", got.startswith("Alpha: Alpha"), got=got)
    out = plain_command(CODE, "both linked")
    verdict("2 a command VS Code sends runs in Alpha", "Alpha" in out and "rc=0" in out, out=out[-300:])


def beating():
    a = p.sh("cat Alpha/beat; sleep 3; cat Alpha/beat", check=False).split()
    return len(a) == 2 and a[0] != a[1]


def b4():
    focus(CODE)
    p.type("sh s\n")
    time.sleep(5)
    verdict("3 a long command runs in VS Code's terminal (Alpha)", beating())
    q = switch("Beta", CODE, "unlink-beta")
    confirm("Beta", CODE, "unlink-beta")
    time.sleep(5)
    verdict("3 unlinking Beta (second): the command in Alpha goes on", beating(), said=q)
    seen = app_sees(CODE)
    verdict("3 VS Code still has Beta's folder while it runs", seen == ["Alpha", "Beta"], sees=seen)
    out = plain_command(CODE, "after unlinking Beta")
    verdict("3 commands still go to Alpha", "Alpha" in out and "rc=0" in out, out=out[-300:])
    switch("Beta", CODE, "relink-beta")
    verdict("3 Beta linked again (second)", confirm("Beta", CODE, "relink-beta"))
    q = switch("Alpha", CODE, "unlink-alpha")
    confirm("Alpha", CODE, "unlink-alpha")
    time.sleep(6)
    verdict("3 unlinking Alpha (first): the running command stops", not beating(), said=q)
    say("Alpha page:", p.texts())
    seen = app_sees(CODE)
    verdict("3 VS Code can still use Alpha's folder until it quits", seen == ["Alpha", "Beta"], sees=seen)
    got = terminal_run(CODE, "code-2")
    verdict("3 a new terminal of the running VS Code runs in Beta", got.startswith("Beta: Beta"), got=got)
    out = plain_command(CODE, "after unlinking Alpha")
    verdict("3 a command VS Code sends now runs in Beta", "Beta" in out and "rc=0" in out, out=out[-300:])
    quit_app(CODE)
    launch(CODE)
    p.shot("code-reopened")
    seen = app_sees(CODE)
    verdict("3 reopened: VS Code has Beta's folder and not Alpha's", seen == ["Beta"], sees=seen)
    got = terminal_run(CODE, "code-3")
    verdict("3 reopened: the terminal runs in Beta", got.startswith("Beta: Beta"), got=got)


def card():
    p.ui()
    return [n for n in p.u["shell"] if (n[0] or "").startswith("link-")]


def b5():
    q = switch("Beta", CODE, "unlink-last")
    confirm("Beta", CODE, "unlink-last")
    seen = app_sees(CODE)
    verdict("3 last link removed: folders stay until it quits", seen == ["Beta"], said=q, sees=seen)
    got = terminal_run(CODE, "code-4")
    verdict("3 last link removed: a new terminal runs nowhere", got == "", got=got)
    out = plain_command(CODE, "no link")
    verdict("3 last link removed: a command is refused", "rc=0" not in out, out=out[-300:])
    link_cards()


def stamp():
    return float(p.d.call("root", "date +%s.%N")["out"].split()[0])


def words(since, tag):
    r = p.d.call("root", f"journalctl -o short-precise --since=@{since - 2:.3f} --until=@{since + 12:.3f} --no-pager | grep -v -E 'systemd-run|probe.py|sshd|sudo' "
                         "| grep -i -E 'compositor|shell|link|judg|press|question' | cut -c1-230 | tail -30")
    say(f"journal around {tag}:", r["out"].strip() or "no line of the compositor or the shell")


def wait_card(tag):
    end = time.monotonic() + 40
    while time.monotonic() < end and not card():
        time.sleep(1)
    at = stamp()
    p.shot(f"card-{tag}")
    say(f"card {tag} seen at {at:.3f}:", [n[2] for n in card() if n[2]])
    if card():
        words(at - 5, f"the coming of card {tag}")
    return bool(card())


def held(nid, tag, rest=1):
    """One press: the pointer comes to rest, then the button is down for 100 ms."""
    x, y, w, h = next(n for n in card() if n[0] == nid)[3]
    p.d.events([p.d.pointer(x + w / 2, y + h / 2)], 0.12)
    time.sleep(rest)
    at = stamp()
    p.d.events([[{"type": "btn", "data": {"down": d, "button": "left"}}] for d in (True, False)], 0.1)
    time.sleep(6)
    p.ui()
    p.shot(f"card-{tag}")
    say(f"{tag}: pressed {nid} at {at:.3f}; card after:", [n[2] for n in card() if n[2]])
    words(at, tag)
    r = p.d.call("root", f"journalctl -o short-precise --since=@{at - 2:.3f} --no-pager | grep -v -E 'systemd-run|probe.py|sshd|sudo' "
                         "| grep -E 'does not count' | cut -c1-260 | head -5")
    unit = p.d.call("root", f"journalctl -o json --since=@{at - 2:.3f} --no-pager | grep -F 'does not count' | grep -v probe.py | head -3 "
                            "| python3 -c 'import sys,json; [print(j.get(\"_SYSTEMD_USER_UNIT\"), j.get(\"SYSLOG_IDENTIFIER\"), j.get(\"PRIORITY\")) for j in map(json.loads, sys.stdin)]'")
    say(f"{tag}: the compositor's 'does not count':", r["out"].strip() or "no such line", unit["out"].strip())


def saved():
    return p.d.call("root", f"cat /home/g38/apps/{CODE}/rouge-link 2>&1 || true")["out"].strip()[-200:]


def link_cards():
    if not verdict("7 the system asks whether to link the editor again", wait_card("A")):
        return
    time.sleep(30)
    held("link-confirm", "A-first-Link-after-30s")
    first = any(n[0] == "link-start-again" for n in card())
    verdict("7 one press on Link, 30 s after the card came, links the app", first, record=saved())
    if not first and card():
        held("link-confirm", "A-second-Link")
    if not verdict("7 it offers Start Again", any(n[0] == "link-start-again" for n in card())):
        if card():
            held("link-close", "A-close")
        quit_app(CODE)
        return
    before = flatpak_pid(CODE)
    held("link-start-again", "A-first-StartAgain")
    time.sleep(25)
    p.shot("started-again")
    w = editor_window(CODE)
    after = flatpak_pid(CODE)
    seen = app_sees(CODE)
    verdict("7 Start Again: VS Code is back, new, in front with the keyboard, with Alpha's folder",
            w and w["focused"] and after and after != before and seen == ["Alpha"], focused=w and w["focused"], sees=seen,
            windows=[(x["box"] or x["app_id"], x["focused"]) for x in p.u["windows"]])
    switch("Alpha", CODE, "unlink-for-cards")
    confirm("Alpha", CODE, "unlink-for-cards")
    for tag, nid in (("B", "link-close"), ("C", None)):
        terminal_run(CODE, f"ask-{tag}")
        if not wait_card(tag):
            say(f"card {tag}: none came")
            continue
        if nid is None:
            found = [n for n in card() if str(n[2]).replace("\u2019", "'") == "Don't Link"]
            nid = found[0][0] if found else "link-later"
        held(nid, f"{tag}-first-{nid}")
        gone = not card()
        verdict(f"7 one press closes card {tag} ({nid})", gone)
        if not gone:
            held(nid, f"{tag}-second-{nid}")
    say("record at the end:", saved())
    quit_app(CODE)


def no_card():
    p.ui()
    if any(n[0] == "link-close" for n in p.u["shell"]):
        x, y, w, h = next(n for n in p.u["shell"] if n[0] == "link-close")[3]
        say("a link question was still open; closed")
        p.d.click(x + w / 2, y + h / 2)
        time.sleep(2)


def b6():
    no_card()
    # Zed: linked to both, then the first taken away while it runs.
    switch("Alpha", ZED, "zed-link-alpha")
    confirm("Alpha", ZED, "zed-link-alpha")
    switch("Beta", ZED, "zed-link-beta")
    verdict("2 Zed linked to both", confirm("Beta", ZED, "zed-link-beta"))
    launch(ZED, f"{U}/Alpha")
    p.shot("zed-start")
    if not editor_window(ZED):
        verdict("2 Zed opens a window on this machine (no graphics card)", False)
        say(p.sh("journalctl --user -u 'i38-Zed*' -o cat | tail -15", check=False))
        return
    seen = app_sees(ZED)
    verdict("2 Zed has both folders", seen == ["Alpha", "Beta"], sees=seen)
    got = terminal_run(ZED, "zed-1")
    verdict("2 Zed's own terminal runs in Alpha", got.startswith("Alpha: Alpha"), got=got)
    q = switch("Alpha", ZED, "zed-unlink-alpha")
    confirm("Alpha", ZED, "zed-unlink-alpha")
    time.sleep(4)
    seen = app_sees(ZED)
    verdict("3 Zed can still use Alpha's folder until it quits", seen == ["Alpha", "Beta"], said=q, sees=seen)
    out = plain_command(ZED, "Zed after unlinking Alpha")
    verdict("3 a command Zed sends now runs in Beta", "Beta" in out and "rc=0" in out, out=out[-300:])
    focus(ZED)
    p.d.key("ctrl+grave_accent")
    time.sleep(2)
    got = terminal_run(ZED, "zed-2")
    say("zed second terminal:", got)
    quit_app(ZED)
    launch(ZED)
    seen = app_sees(ZED)
    verdict("3 reopened: Zed has Beta's folder and not Alpha's", seen == ["Beta"], sees=seen)
    got = terminal_run(ZED, "zed-3")
    verdict("3 reopened: Zed's terminal runs in Beta", got.startswith("Beta: Beta"), got=got)


def engine(tag):
    """What of the environments' engine and containers is there."""
    r = p.d.call("root", "ps -u g38 -o pid=,unit=,args= | grep -E 'conmon|podman|crun|rouge-env|/run/rouge' | grep -v grep | cut -c1-170;"
                         " systemctl --user -M g38@ list-units --all --no-legend --plain 'rouge-env*' | cut -c1-150")["out"]
    say(f"engine {tag}:", r.strip()[-2500:] or "nothing")
    running = [l for l in r.splitlines() if l.split()[:1] and l.split()[0].isdigit() and ("conmon" in l or "podman" in l or "crun" in l or "rouge-env run" in l)]
    return running


def mounts(app):
    """The person's folders mounted in the running app's sandbox."""
    pid = flatpak_pid(app)
    if not pid:
        return None
    r = p.d.call("root", f"grep -E ' /(var/)?home/g38/' /proc/{pid}/mountinfo | awk '{{print $5, $6}}' | cut -d, -f1")["out"]
    return [l for l in r.split("\n") if l and "/.var/" not in l]


def writes(app, name):
    """Whether the running app's sandbox can read and write Alpha: a throwaway file, seen from outside."""
    pid = flatpak_pid(app)
    r = p.d.call("root", f"nsenter -t {pid} -m -S $(id -u g38) -G $(id -g g38) /bin/sh -c 'cat {U}/Alpha/alpha.txt >/dev/null && echo read; echo x > {U}/Alpha/{name} && echo wrote' 2>&1 || true")["out"]
    outside = p.sh(f"test -e Alpha/{name} && echo there || echo absent", check=False).strip()
    return {"inside": r.split()[-6:], "outside": outside}


def long_plain(app):
    pid = flatpak_pid(app)
    p.d.call("root", f"systemd-run --quiet --collect --unit=i38-long nsenter -t {pid} -m -S $(id -u g38) -G $(id -g g38) "
                     f"/usr/bin/env DBUS_SESSION_BUS_ADDRESS=unix:path=/run/flatpak/bus /usr/bin/flatpak-spawn --host "
                     f"sh -c 'cd {U}/Alpha && while :; do date +%s > beat2; sleep 1; done'")
    time.sleep(6)


def beating2():
    a = p.sh("cat Alpha/beat2; sleep 3; cat Alpha/beat2", check=False).split()
    return len(a) == 2 and a[0] != a[1]


def record(app):
    return p.d.call("root", f"cat /home/g38/apps/{app}/rouge-link 2>&1 || true")["out"].strip()[-300:]


def alpha_switch():
    p.open_settings()
    p.area("environments")
    p.open_environment(S["Alpha"]["id"])
    n = p.node(f"{ENVS}-{CODE}")
    p.shot(f"alpha-page-{int(time.time())}")
    return None if not n else ("checked" in (n[4] or []))


def palette(text):
    p.d.key("ctrl+shift+p")
    time.sleep(2)
    p.type(text)
    time.sleep(2)
    p.d.key("ret")
    time.sleep(4)


def b8():
    # T2988: what runs in a linked app's terminal that is gone is hung up on.
    no_card()
    p.open_settings()
    p.open_environment(S["Alpha"]["id"])
    if "checked" not in (p.node(f"{ENVS}-{CODE}")[4] or []):
        switch("Alpha", CODE, "link-hangup")
        confirm("Alpha", CODE, "link-hangup")
    launch(CODE, f"{U}/Alpha")
    got = terminal_run(CODE, "hang-before", new=False)
    focus(CODE)
    p.type("sh s\n")
    long_plain(CODE)
    verdict("control: a command runs in the terminal and one with none", got.startswith("Alpha: Alpha") and beating() and beating2(),
            got=got, terminal=beating(), plain=beating2())
    palette("kill all terminals")
    p.shot("hang-killed")
    time.sleep(5)
    verdict("39 a terminal that is closed hangs up what ran in it; the command with none goes on", not beating() and beating2(),
            terminal=beating(), plain=beating2())
    p.d.key("ctrl+grave_accent")
    time.sleep(15)
    p.type("sh s\n")
    time.sleep(6)
    again = beating()
    quit_app(CODE)
    time.sleep(8)
    verdict("39 an editor that is gone leaves nothing running from its terminal", again and not beating(), ran=again, after=beating(), plain=beating2())
    p.d.call("root", "systemctl stop i38-long 2>/dev/null; true")


def r1():
    # After a switch-off: the environments of b1 are there; only their names are looked up.
    envs = p.envs()
    S.update(Alpha=envs["Alpha"], Beta=envs["Beta"])
    p.open_settings()
    p.open_environment(S["Alpha"]["id"])
    say("resumed: Alpha's page:", p.texts()[-12:], "record:", record(CODE))
    if record(CODE).find("environments=") >= 0 and "environments=\n" not in record(CODE):
        say("a link was left from before the switch-off:", record(CODE))


def b11():
    # T3023: a shell started anew, and the link card as its first question.
    for env in ("Alpha", "Beta"):
        p.open_settings()
        p.open_environment(S[env]["id"])
        if "checked" in (p.node(f"{ENVS}-{CODE}")[4] or []):
            switch(env, CODE, f"anew-{env}")
            confirm(env, CODE, f"anew-{env}")
    if flatpak_pid(CODE):
        quit_app(CODE)
    asked = [n for n in p.ui()["shell"] if (n[0] or "").startswith(("question-", "link-"))]
    say("a question up before the editor is opened:", asked)
    launch(CODE, f"{U}/Alpha")  # prints "first start question" if one comes, and presses it
    plain_command(CODE, "no link, a fresh shell")
    if not verdict("the link card came", wait_card("E"), record=saved()):
        return
    time.sleep(3)
    held("link-confirm", "E-only-press")
    verdict("T3023: after a new sign-in, with no question before it, one press on Link links",
            any(n[0] == "link-start-again" for n in card()), record=saved())
    if card():
        held("link-close", "E-close")
    quit_app(CODE)


def b7():
    # Developer Mode off while a linked editor runs, and on again.
    no_card()
    p.open_settings()
    p.open_environment(S["Alpha"]["id"])
    if "checked" not in (p.node(f"{ENVS}-{CODE}")[4] or []):
        switch("Alpha", CODE, "link-again")
        confirm("Alpha", CODE, "link-again")
    launch(CODE, f"{U}/Alpha")
    say("before: record:", record(CODE), "sandbox folders:", mounts(CODE))
    got = terminal_run(CODE, "off-before", new=False)
    out = plain_command(CODE, "before")
    verdict("control: with Developer Mode on, the editor's terminal and its command get into Alpha",
            got.startswith("Alpha: Alpha") and "Alpha" in out and "rc=0" in out, terminal=got, out=out[-200:])
    focus(CODE)
    p.type("sh s\n")
    long_plain(CODE)
    verdict("control: a command runs in the terminal and one with none", beating() and beating2(), terminal=beating(), plain=beating2())
    engine("before off")
    p.open_settings()
    p.area("account")
    p.press("settings-developer-mode")
    p.wait_node("settings-developer-stop-confirm")
    say("the dialog:", [t for t in p.texts() if "Linked apps" in t])
    p.shot("off-with-editor")
    p.press("settings-developer-stop-confirm")
    time.sleep(20)
    left = engine("after off")
    verdict("1 Developer Mode off: the commands that ran there end", not beating() and not beating2(), terminal=beating(), plain=beating2())
    verdict("1 Developer Mode off: no engine or container process is left", not left, left=left)
    out = plain_command(CODE, "developer mode off")
    got = terminal_run(CODE, "off-terminal")
    time.sleep(10)
    again = engine("after the editor asked")
    inside = "rc=0" in out and "Alpha" in out or got.startswith("Alpha: Alpha")
    verdict("1 Developer Mode off: a new command and a new terminal of the running editor do not get into Alpha or start it",
            not inside and not again, command=out[-200:], terminal=got[-200:], engine=again)
    if inside or again:
        p.shot("got-in")
        return
    say("2 sandbox folders of the running editor:", mounts(CODE), "record:", record(CODE), "read and write:", writes(CODE, "while-off.txt"))
    quit_app(CODE)
    launch(CODE)
    p.shot("off-reopened")
    seen = app_sees(CODE)
    verdict("2 Developer Mode off, editor opened again: the folders are gone", seen == [], sees=seen, mounts=mounts(CODE), record=record(CODE))
    got = terminal_run(CODE, "off-reopened-terminal")
    verdict("1 Developer Mode off, reopened: its terminal is not in an environment", not got.startswith(("Alpha: Alpha", "Beta: Beta")) and not engine("off, reopened"), terminal=got[-200:])
    # On again.
    p.open_settings()
    p.developer_mode_on()
    switched = alpha_switch()
    say("on again: Alpha's switch for VS Code is on:", switched, "record:", record(CODE), "texts:", p.texts()[-14:])
    out = plain_command(CODE, "on again, editor opened while off")
    say("on again, editor opened while it was off: command:", out[-200:], "folders:", app_sees(CODE))
    quit_app(CODE)
    launch(CODE)
    p.shot("on-again")
    seen = app_sees(CODE)
    got = terminal_run(CODE, "on-again-terminal")
    out = plain_command(CODE, "on again, reopened")
    linked = bool(seen) and got.startswith("Alpha: Alpha") and "rc=0" in out
    say("on again, reopened: folders:", seen, "terminal:", got[-200:], "command:", out[-200:], "record:", record(CODE))
    verdict("3 on again: what Settings shows for the link is what the editor gets", switched is not None and switched == linked,
            switch_on=switched, editor_linked=linked, sees=seen)


WANT = os.environ.get("I38_PARTS", "b1 b2 b3 b4 b5 b6 b7").split()


for name, fn in (("r1 resumed", r1), ("b1 environments", b1), ("b2 editors installed", b2), ("b3 link both", b3), ("b4 unlink one", b4),
                 ("b5 unlink the last and Start Again", b5), ("b6 Zed", b6), ("b8 hang up", b8), ("b11 anew", b11), ("b7 Developer Mode off with an editor open", b7)):
    if name.split()[0] in WANT:
        part(p, name, fn)
summary()
