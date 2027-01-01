"""Image 40: environments in the new Home, Developer Mode's first environment, Back."""
import json
import os

os.environ["I38_PARTS"] = ""
H = os.path.dirname(os.path.abspath(__file__))
exec(compile(open(f"{H}/editors.py").read(), f"{H}/editors.py", "exec"))

HOME = "/home/g38"


def root(cmd):
    return p.d.call("root", cmd)["out"].strip()


def moment():
    return int(float(root("date +%s")))


def h1():
    p.open_settings()
    since = moment()
    p.developer_mode_on()
    on = moment()
    pulls = ""
    end = time.monotonic() + 90
    while time.monotonic() < end and "Trying to pull" not in pulls:
        time.sleep(5)
        pulls = root(f"journalctl -o short --since=@{since} --no-pager | grep -a -E 'Trying to pull|Writing manifest' | cut -c1-200 | head -5")
    p.area("environments")
    p.wait_node(ENVS + "-new")
    time.sleep(3)
    p.ui()
    p.shot("list-first")
    envs = p.envs()
    say("environments page:", p.texts()[-6:], "records:", envs)
    first = envs.get("Development", {})
    verdict("4 Developer Mode makes the first environment, its folder ~/files/Projects", first.get("folders") == [f"{U}/Projects"], record=first)
    verdict("4 its download starts by itself, with no Terminal opened", "Trying to pull" in pulls, seconds=moment() - on, journal=pulls[-400:])
    ready = ""
    end = time.monotonic() + 420
    while time.monotonic() < end and not ready:
        time.sleep(5)
        ready = root(f"ls {HOME}/config/environments/{first['id']}/image-ready 2>/dev/null")
    verdict("4 and ends by itself: the image is there", ready, seconds=moment() - on)


def h2():
    p.ui()
    p.dock("com.rougeos.Terminal")
    time.sleep(25)
    p.shot("terminal-open")
    p.ui()
    w = p.window("com.rougeos.Terminal")
    p.d.click(w["x"] + 611, w["y"] + 138)  # New Shell
    time.sleep(15)
    p.shot("terminal-shell")
    p.type("pwd > pwd.txt\n")
    time.sleep(10)
    p.shot("terminal-pwd")
    got = root(f"find {HOME}/files -name pwd.txt -exec sh -c 'echo $1; cat $1' _ {{}} \\;")
    verdict("3 the first environment's shell, in Terminal, opens in ~/files/Projects", got.split() == [f"{U}/Projects/pwd.txt", f"{U}/Projects"], got=got)
    p.sh("rm -f Projects/pwd.txt", check=False)


def back_once(what, fraction=(0.5, 0.5)):
    p.ui()
    n, win = p.node("settings-back"), p.window("com.rougeos.Settings")
    x, y, w, h = n[3]
    p.d.click(win["x"] + x + 1 + (w - 2) * fraction[0], win["y"] + y + 1 + (h - 2) * fraction[1])
    time.sleep(2)
    p.ui()
    return verdict(f"1 one press on Back goes back: {what}", p.node(ENVS + "-new") and not p.node("settings-back"), bounds=n[3], at=fraction)


def h3():
    p.open_settings()
    p.area("environments")
    dev = p.envs()["Development"]["id"]
    for what, at in (("Development's page, centre", (0.5, 0.5)), ("left edge", (0, 0.5)), ("right edge", (1, 0.5)),
                     ("top edge", (0.5, 0)), ("bottom edge", (0.5, 1))):
        p.open_environment(dev)
        back_once(what, at)
        if p.node("settings-back"):
            p.press("settings-area-general")
            p.press("settings-area-environments")
    p.open_environment(dev)
    p.shot("env-page")
    before = p.window("com.rougeos.Settings")
    n = p.node("settings-back")
    x, y = before["x"] + n[3][0] + 260, before["y"] + n[3][1] + n[3][3] / 2
    p.d.events([p.d.pointer(x, y)], 0.2)
    p.d.events([[{"type": "btn", "data": {"down": True, "button": "left"}}]], 0.2)
    for i in range(1, 9):
        p.d.events([p.d.pointer(x + i * 10, y + i * 6)], 0.05)
    p.d.events([[{"type": "btn", "data": {"down": False, "button": "left"}}]], 0.2)
    time.sleep(2)
    p.ui()
    after = p.window("com.rougeos.Settings")
    verdict("1 a drag beside Back still moves the window, and stays on the page",
            (after["x"] - before["x"], after["y"] - before["y"]) != (0, 0) and p.node("settings-back"),
            moved=(after["x"] - before["x"], after["y"] - before["y"]))
    back_once("after the window was moved")
    p.sh(f"{RE} create --name Gone --folder {U}/Beside")
    time.sleep(5)
    gone = p.envs()["Gone"]["id"]
    p.open_environment(gone)
    p.sh(f"{RE} remove {gone}")
    time.sleep(5)
    p.ui()
    say("page of a removed environment:", p.texts()[-4:])
    p.shot("gone-page")
    if p.node("settings-back"):
        back_once("the page of an environment that is gone")


def chooser(tag):
    p.ui()
    p.shot(f"chooser-{tag}")
    say(f"chooser {tag}: texts:", p.texts("Files")[:60])
    say(f"chooser {tag}: ids:", [(n[0], n[2], n[4]) for n in p.nodes("Files") if n[0] and n[4] != []][:50])


def h4():
    p.sh("mkdir -p ~/config/canary40 ~/apps/canary40 && echo c > ~/config/canary40/c.txt && echo a > ~/apps/canary40/a.txt")
    p.open_settings()
    p.area("environments")
    p.open_environment(p.envs()["Development"]["id"])
    p.to_list()
    p.press(ENVS + "-new")
    p.wait_node(ENVS + "-name")
    p.shot("add-dialog-first")
    rows = p.remove_buttons(ENVS + "-draft")
    verdict("3 the Add dialog starts with Projects, shown as ~/files/Projects",
            len(rows) == 1 and any("~/files/Projects" in t for t in p.texts()), rows=rows, texts=p.texts()[-9:])
    before = len(p.u["windows"])
    p.press(ENVS + "-draft-add")
    p.until("the folder dialog", lambda u: len(u["windows"]) > before and p.node("file-dialog-open", "Files"), 60)
    time.sleep(3)
    chooser("start")
    listed = p.texts("Files")
    verdict("3 the folder dialog starts in the Files folder, with the person's folders", all(any(f == t.strip("\u2068\u2069") for t in listed) for f in ("Alpha", "Beta")), )
    verdict("3 config and apps are not offered where it starts", not any("canary40" in t or t.strip("\u2068\u2069") in ("config", "apps") for t in listed))
    for chord, tag in (("alt+up", "up-alt"), ("meta_l+up", "up-super"), ("ctrl+up", "up-ctrl"), ("ctrl+l", "path")):
        p.d.key(chord)
        time.sleep(1.5)
        p.ui()
        now = p.texts("Files")
        if now != listed:
            chooser(tag)
            say(f"after {chord}: config or apps offered:", [t for t in now if "canary40" in t or t.strip("\u2068\u2069") in ("config", "apps")])
    p.d.key("esc")
    time.sleep(2)
    p.ui()
    if len(p.u["windows"]) > before:
        p.d.key("esc")
        time.sleep(2)
        p.ui()
    p.d.key("esc")
    time.sleep(1)
    p.ui()
    for bad in ("config", "apps", "trash", "config/canary40", "."):
        out = p.sh(f"{RE} create --name Bad --folder {HOME}/{bad} 2>&1; echo rc=$?", check=False)
        say(f"command: create with ~/{bad}:", out[-300:])
    say("records:", list(p.envs()))


def h5():
    p.sh("mkdir -p ~/config/canary40 ~/apps/canary40")
    p.open_settings()
    p.area("environments")
    p.to_list()
    p.add_environment("Alpha", ["Alpha"])
    p.to_list()
    S["Alpha"] = p.envs()["Alpha"]
    verdict("3 an environment made with a folder chosen in the dialog", S["Alpha"]["folders"] == [f"{U}/Alpha"], record=S["Alpha"])
    out = p.in_env(S["Alpha"]["id"], "echo Alpha > /var/tmp/envname; chmod 644 /var/tmp/envname; pwd; echo --; ls -A /home/g38; echo --; ls -A /home/g38/files; "
                   "echo --; ls -A /home/g38/config /home/g38/apps 2>&1", timeout=900)
    say("inside Alpha:", out[-700:])
    parts = out.split("--")
    verdict("3 the new environment's shell opens in the chosen folder", parts[0].split()[-1] == f"{U}/Alpha", got=parts[0][-200:])
    verdict("3 it holds the chosen folder and nothing else of the person's",
            parts[1].split() == ["files"] and parts[2].split() == ["Alpha"] and "canary40" not in out, out=out[-500:])
    p.sh("printf '{ cat /var/tmp/envname; pwd; } > ran.txt 2>&1\\n' > Alpha/w")


def h6():
    p.sh("systemd-run --user --quiet --unit=i40-install --property=RemainAfterExit=yes flatpak install --user -y --noninteractive flathub com.visualstudio.code")
    end = time.monotonic() + 600
    while time.monotonic() < end:
        time.sleep(15)
        state = p.sh("systemctl --user show -P SubState -P Result i40-install.service", check=False).split()
        if "running" not in state and "start" not in state:
            break
    say("install:", state, p.sh("flatpak list --app --columns=application,version", check=False))
    def look(when):
        p.open_settings()
        p.open_environment(S["Alpha"]["id"])
        time.sleep(5)
        p.ui()
        p.shot(f"apps-{when}")
        there = bool(p.node(f"{ENVS}-{CODE}"))
        say(f"{when}: VS Code has a switch:", there)
        call = "varlinkctl call $XDG_RUNTIME_DIR/rouge-environments/sessions.sock com.rougeos.Environments.Apps '{}'"
        say(f"{when}: Apps call:", p.sh(call + " 2>&1", check=False)[-400:])
        say(f"{when}: flatpak --user:", p.sh("flatpak list --user --app --columns=application 2>&1; echo dir=$FLATPAK_USER_DIR", check=False))
        say(f"{when}: service's environment:", root("for i in $(pgrep -f 'rouge-env serve'); do tr '\\0' '\\n' < /proc/$i/environ | grep ^FLATPAK; done"))
        say(f"{when}: apps service:", p.sh("varlinkctl call $XDG_RUNTIME_DIR/rouge-apps/apps com.rougeos.Apps.List '{}' 2>&1 | grep -o 'com\\.visualstudio[^}]\\{0,300\\}' | head -3", check=False))
        return there

    now = look("at-once")
    if not now:
        time.sleep(90)
        now = look("after-90s")
    if not now:
        p.sh("pkill -f '[a]pps/settings' || pkill -f '[c]om.rougeos.Settings'", check=False)
        time.sleep(5)
        now = look("after-reopening-settings")
    verdict("3 VS Code, installed by command, is offered on the environment's page", now)
    p.open_environment(S["Alpha"]["id"])
    said = switch("Alpha", CODE, "link")
    verdict("3 VS Code linked to Alpha by the switch", confirm("Alpha", CODE, "link"), said=said)
    launch(CODE, f"{U}/Alpha")
    p.shot("code-start")
    p.d.key("ret")
    time.sleep(6)
    pid = flatpak_pid(CODE)
    seen = root(f"nsenter -t {pid} -m sh -c 'echo files:; ls -A {HOME}/files; echo config:; ls -A {HOME}/config; echo apps:; ls -A {HOME}/apps; echo home:; ls -A {HOME}' 2>&1")
    say("in VS Code's sandbox:", seen)
    files = seen.split("config:")[0].split()[1:]
    verdict("3 VS Code sees in Files only the chosen folder", files == ["Alpha"], files=files)
    verdict("3 and neither ~/config nor another app's folder of the person's", "canary40" not in seen)
    got = terminal_run(CODE, "code", new=False)
    verdict("3 VS Code's terminal runs in the environment, in the chosen folder", got == f"Alpha: Alpha {U}/Alpha", got=got)
    quit_app(CODE)


def h8():
    """T3064: why a switch did not come. The window is looked at without losing the focus, then after
    the focus left and came back; and with the focus kept, jobs of the apps service take it and bring it."""
    def here():
        p.ui()
        return bool(p.node(f"{ENVS}-{CODE}"))

    def comes(want, seconds):
        end = time.monotonic() + seconds
        while time.monotonic() < end:
            if here() == want:
                return True
            time.sleep(3)
        return False

    def focus():
        p.ui()
        return [w["app_id"] for w in p.u["windows"] if w.get("focused")]

    def entry():
        out = p.sh("varlinkctl call --json=short $XDG_RUNTIME_DIR/rouge-apps/apps com.rougeos.Apps.List '{}' "
                   "| python3 -c 'import json,sys; print(json.dumps([a for a in json.load(sys.stdin)[\"apps\"] if a[\"id\"]==\"com.visualstudio.code\"]))'")
        return json.loads(out.strip().splitlines()[-1])

    p.open_settings()
    p.open_environment(S["Alpha"]["id"])
    verdict("T3064 before the install there is no switch", not here(), focus=focus())
    p.sh("systemd-run --user --quiet --unit=i40-install --property=RemainAfterExit=yes flatpak install --user -y --noninteractive flathub com.visualstudio.code")
    end = time.monotonic() + 600
    while time.monotonic() < end:
        time.sleep(15)
        state = p.sh("systemctl --user show -P SubState -P Result i40-install.service", check=False).split()
        if "running" not in state and "start" not in state:
            break
    got = entry()
    say("the apps service lists it:", got)
    came = comes(True, 90)
    p.shot("t3064-focus-kept")
    verdict("T3064 installed by command, focus never left: no switch in 90 s", bool(got) and not came, focus=focus())
    p.dock("com.rougeos.Terminal")
    time.sleep(6)
    away = focus()
    w = p.window("com.rougeos.Settings")
    p.d.click(w["x"] + w["width"] / 2, w["y"] + 14)
    came = comes(True, 30)
    p.shot("t3064-returned")
    verdict("T3064 the focus left and came back, Settings not restarted: the switch is there",
            came and "com.rougeos.Settings" not in away and focus() == ["com.rougeos.Settings"], away=away, back=focus())
    one = entry()[0]
    call = "varlinkctl call $XDG_RUNTIME_DIR/rouge-apps/apps com.rougeos.Apps."
    said = p.sh(call + "Remove '" + json.dumps({"id": CODE, "installations": [one["installation"]]}) + "' 2>&1", check=False)
    gone = comes(False, 60)
    verdict("T3064 removed by a job of the apps service, focus kept: the switch goes", gone, said=said[-200:], focus=focus())
    said = p.sh(call + "Install '" + json.dumps({"id": CODE, "source": one["source"], "commit": one["commit"]}) + "' 2>&1", check=False)
    back = comes(True, 300)
    p.shot("t3064-job")
    verdict("T3064 installed by a job of the apps service, focus kept: the switch comes", back, said=said[-200:], focus=focus())


def h9():
    """T3064, as a person does it: Software's Install, with Settings on an environment's page."""
    ZED_ID = "dev.zed.Zed"

    def there(app=CODE):
        p.ui()
        return bool(p.node(f"{ENVS}-{app}"))

    def windows():
        return [(w["app_id"], w["focused"]) for w in p.u["windows"]]

    def listed(app):
        out = p.sh("varlinkctl call --json=short $XDG_RUNTIME_DIR/rouge-apps/apps com.rougeos.Apps.List '{}' | grep -c '\"id\":\"%s\"'" % app, check=False)
        return out.strip().splitlines()[-1:] not in ([], ["0"])

    def store(nid=None, text=None, role=None):
        return next((n for n in p.nodes("Software") if (nid is None or n[0] == nid) and (text is None or (n[2] or "").strip("\u2068\u2069") == text)
                     and (role is None or n[1] == role)), None)

    def hit(n):
        w = p.window("com.rougeos.Store")
        p.d.click(*p.point(w, n))
        time.sleep(1.5)
        p.ui()

    p.open_settings()
    p.open_environment(S["Alpha"]["id"])
    verdict("a) before: Settings is on the environment's page with no switch", not there(), windows=windows())
    # Software is sandboxed: what the trial reads of it is asked for through Flatpak, on a path both see.
    p.sh("mkdir -p ~/apps/com.rougeos.Store/data && flatpak override --user "
         "--env=KIT_INSPECT=/home/g38/apps/com.rougeos.Store/data/observe.sock com.rougeos.Store")
    p.dock("launcher")
    time.sleep(4)
    p.shot("sw-launcher")
    p.type("software")
    time.sleep(2)
    p.d.key("ret")
    try:
        p.until("Software's window", lambda u: p.window("com.rougeos.Store") and store("software-search"), 90)
    except Exception:
        p.shot("sw-not-open")
        say("windows:", windows(), "errors:", p.u.get("errors"))
        say("units:", p.sh("systemctl --user list-units 'app-*' --no-legend --plain | cut -c1-120", check=False))
        raise
    time.sleep(5)
    p.ui()
    if not p.window("com.rougeos.Store")["focused"]:
        p.dock("com.rougeos.Store")
    say("Software in front:", windows())
    hit(store("software-search"))
    p.type("visual studio code")
    end = time.monotonic() + 180
    while time.monotonic() < end and not store(text="Visual Studio Code"):
        time.sleep(5)
        p.ui()
    p.shot("sw-search")
    for _ in range(3):
        if store(text="Install", role="button"):
            break
        n = store(text="Visual Studio Code")
        say("the result pressed:", n)
        hit(n)
        time.sleep(5)
        p.ui()
    p.shot("sw-page")
    button = store(text="Install", role="button")
    say("Software's Install button:", button)
    hit(button)
    time.sleep(3)
    p.ui()
    p.shot("sw-pressed")
    say("after the press:", p.texts("Software")[-25:], windows())
    end = time.monotonic() + 900
    asked = 0
    while time.monotonic() < end and not listed(CODE):
        time.sleep(5)
        p.ui()
        again = store(text="Install", role="button")
        if again and asked < 2 and any(n[1] == "dialog" for n in p.nodes("Software")):
            asked += 1
            say("Software asks once more; pressed Install")
            hit(again)
    installed = listed(CODE)
    time.sleep(10)
    p.ui()
    p.shot("sw-installed")
    front = windows()
    early = there()
    verdict("a) installed from Software, with Software in front", installed and ("com.rougeos.Store", True) in front, windows=front)
    say("a) the switch is on Settings' page while Software is still in front:", early)
    start = time.monotonic()
    p.dock("com.rougeos.Settings")
    seconds = None
    while time.monotonic() - start < 60:
        if there():
            seconds = round(time.monotonic() - start, 1)
            break
        time.sleep(1)
    p.shot("sw-returned")
    verdict("a) Settings brought forward: the switch is there", seconds is not None and ("com.rougeos.Settings", True) in windows(), seconds=seconds, windows=windows())

    # b) Another app that asks, installed by the same service with Settings in front: nothing is removed first.
    commit = p.sh(f"flatpak remote-info --user -c flathub {ZED_ID}", check=False).strip().splitlines()[-1]
    say("b) Zed's commit:", commit)
    verdict("b) before: no switch for Zed, Settings in front", not there(ZED_ID) and ("com.rougeos.Settings", True) in windows(), windows=windows())
    call = "varlinkctl call $XDG_RUNTIME_DIR/rouge-apps/apps com.rougeos.Apps.Install '" + json.dumps({"id": ZED_ID, "source": "flathub", "commit": commit}) + "' 2>&1"
    said = ""
    for _ in range(30):
        said = p.sh(call, check=False)
        if "Busy" not in said:
            break
        time.sleep(5)
    say("b) Install answered:", said[-300:])
    end = time.monotonic() + 900
    while time.monotonic() < end and not listed(ZED_ID):
        time.sleep(5)
    done = listed(ZED_ID)
    start = time.monotonic()
    seconds = None
    while time.monotonic() - start < 90:
        if there(ZED_ID):
            seconds = round(time.monotonic() - start, 1)
            break
        time.sleep(3)
    p.shot("b-page")
    verdict("b) installed by a job of the apps service, Settings in front all the time: the page changes by itself",
            done and seconds is not None and ("com.rougeos.Settings", True) in windows(), installed=done, seconds=seconds, windows=windows())


exec(compile(open(f"{H}/flatport.py").read(), f"{H}/flatport.py", "exec"))

for name, fn in (("h1 Developer Mode", h1), ("h2 Terminal", h2), ("h3 Back", h3), ("h4 folder dialog", h4), ("h5 a new environment", h5), ("h6 editor", h6),
                 ("h8 why no switch", h8),
                 ("h9 from Software", h9), ("h10 flatport editor", h10)):
    if name.split()[0] in os.environ.get("I40_ONLY", "h1 h2 h3 h4 h5 h6 h7").split():
        part(p, name, fn)
summary()
