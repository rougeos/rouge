"""T2980: Flatport's Visual Studio Code, installed from Software, linked and used as a person does."""


def h10():
    import json
    import time

    def windows():
        p.ui()
        return [(w["box"] or w["app_id"], w["title"], w["focused"]) for w in p.u["windows"]]

    def host(code, timeout=200):
        return p.sh(code, timeout=timeout, check=False)

    def read(name):
        return host(f"cat /home/g38/files/Alpha/{name} 2>&1")

    def store(nid=None, text=None, role=None):
        return next((n for n in p.nodes("Software") if (nid is None or n[0] == nid) and (text is None or (n[2] or "").strip("\u2068\u2069") == text)
                     and (role is None or n[1] == role)), None)

    def hit(n, app="com.rougeos.Store"):
        p.d.click(*p.point(p.window(app), n))
        time.sleep(1.5)
        p.ui()

    def from_launcher(words, tag):
        p.dock("launcher")
        time.sleep(3)
        p.type(words)
        time.sleep(2)
        p.shot(f"fp-launcher-{tag}")
        p.d.key("ret")

    def open_code(tag):
        from_launcher("visual studio code", tag)
        end = time.monotonic() + 120
        while time.monotonic() < end:
            u = p.ui()
            if any(w["box"] == CODE for w in u["windows"]):
                break
            card = [n for n in u["shell"] if (n[0] or "").startswith("question-")]
            if card:
                button = next((n for n in card if n[1] == "button" and n[2] and n[2].strip("\u2068\u2069") == "Open"), None)
                say(f"{tag}: first start question:", [n[2] for n in card if n[2]])
                p.shot(f"fp-question-{tag}")
                if button:
                    time.sleep(2)
                    x, y, w, h = button[3]
                    p.d.click(x + w / 2, y + h / 2)
            time.sleep(3)
        time.sleep(15)
        p.shot(f"fp-code-{tag}")
        say(f"{tag}: windows:", windows())

    def terminal(tag, key="ctrl+grave_accent"):
        focus(CODE)
        p.d.key(key)
        time.sleep(25)
        p.shot(f"fp-term-{tag}")
        p.d.key("ret")  # an empty line first: the shell may still be starting
        time.sleep(4)
        p.type(f"sh /home/g38/files/Alpha/w {tag}\n")
        time.sleep(15)
        p.shot(f"fp-term-{tag}-after")
        got = read(f"{tag}.txt").strip()
        say(f"{tag}: the terminal wrote:", got)
        return got

    # The files the person has in the environment's folder before the editor comes.
    host("cd /home/g38/files/Alpha && mkdir -p .vscode && echo first > note.txt && "
         "printf '%s\\n' '. /etc/os-release' '{ echo host=$(cat /etc/hostname); echo os=$PRETTY_NAME; echo user=$(whoami); echo pwd=$PWD; echo shell=$SHELL; } | tee /home/g38/files/Alpha/$1.txt' > w && "
         """printf '%s' '{"version":"2.0.0","tasks":[{"label":"b","type":"shell","command":"sh /home/g38/files/Alpha/w task","group":{"kind":"build","isDefault":true}}]}' > .vscode/tasks.json""")
    say("the computer itself:", host("cat /etc/hostname; grep PRETTY /etc/os-release; whoami"))

    # 1. From Software.
    host("mkdir -p ~/apps/com.rougeos.Store/data && flatpak override --user "
         "--env=KIT_INSPECT=/home/g38/apps/com.rougeos.Store/data/observe.sock com.rougeos.Store")
    from_launcher("software", "software")
    p.until("Software's window", lambda u: p.window("com.rougeos.Store") and store("software-search"), 90)
    time.sleep(5)
    p.ui()
    hit(store("software-search"))
    p.type("visual studio code")
    end = time.monotonic() + 180
    while time.monotonic() < end and not store(text="Visual Studio Code"):
        time.sleep(5)
        p.ui()
    hit(store(text="Visual Studio Code"))
    time.sleep(5)
    p.ui()
    p.shot("fp-sw-page")
    say("Software, before the install:", [t for t in p.texts("Software") if t])
    details = store(text="Show Permission Details")
    if details:
        hit(details)
        time.sleep(3)
        p.ui()
        p.shot("fp-sw-details")
        say("Software, the details:", [t for t in p.texts("Software") if t])
        p.d.key("esc")
        time.sleep(2)
        p.ui()
        if not store(text="Install", role="button"):
            back = store(text="Hide Permission Details")
            if back:
                hit(back)
    end = time.monotonic() + 60
    while time.monotonic() < end and not store(text="Install", role="button"):
        time.sleep(4)
        p.ui()
    button = store(text="Install", role="button")
    if not button:
        p.shot("fp-sw-no-button")
        say("no Install button:", [t for t in p.texts("Software") if t][:40])
        back = store(text="Visual Studio Code")
        if back:
            hit(back)
            time.sleep(6)
            p.ui()
        button = store(text="Install", role="button")
    hit(button)
    end = time.monotonic() + 900
    while time.monotonic() < end and "com.visualstudio.code" not in host("flatpak list --app --columns=application"):
        time.sleep(10)
    time.sleep(10)
    p.ui()
    p.shot("fp-sw-installed")
    say("installed:", host("flatpak list --app --columns=application,version,origin,runtime | grep -i visual; "
                           "flatpak info com.visualstudio.code | grep -E 'Origin|Commit|Runtime|Version|Installation'"))
    say("its metadata:", host("flatpak info -m com.visualstudio.code"))
    say("the person's override:", repr(host("flatpak override --user --show com.visualstudio.code")))
    verdict("1 Software installed it, from Flatport", "flatport" in host("flatpak list --app --columns=application,origin | grep visual").lower())

    # 2. Linked on the environment's page.
    said = switch("Alpha", CODE, "fp-link")
    verdict("2 linked by its switch", confirm("Alpha", CODE, "fp-link"), said=said)
    open_code("first")
    p.d.key("esc")
    time.sleep(4)
    p.shot("fp-code-welcome-closed")

    # 3. Its terminal, with no folder opened yet.
    got = terminal("nofolder")
    verdict("3 its terminal is the environment's shell", "Debian" in got, got=got)
    p.d.key("ctrl+grave_accent")
    time.sleep(3)

    # 4. Open Folder, as its own dialog.
    focus(CODE)
    count = len(p.u["windows"])
    p.d.key("ctrl+k")
    p.d.key("ctrl+o")
    time.sleep(10)
    p.ui()
    p.shot("fp-dialog")
    say("dialog: windows:", windows(), "nodes:", p.texts("Files")[:50])
    row = next((n for n in p.nodes("Files") if (n[0] or "").startswith("file-dialog") and n[1] != "group"
                and (n[2] == "Alpha" or (n[0] or "").endswith("-Alpha"))), None)
    say("dialog row:", row)
    if row and p.node("file-dialog-open", "Files"):
        hit(row, "com.rougeos.Files")
        p.shot("fp-dialog-chosen")
        p.press("file-dialog-open", "Files", "com.rougeos.Files")
    time.sleep(15)
    p.shot("fp-opened")
    p.d.key("ret")  # its own "Trust Folder & Continue"
    time.sleep(8)
    p.shot("fp-opened-trusted")
    say("after the folder: windows:", windows())
    got = terminal("folder")
    verdict("4 the folder opens from its dialog and the terminal is there, in the environment",
            "Debian" in got and "pwd=/home/g38/files/Alpha" in got, got=got)
    say("the same file on the computer, in ~/files:", host("ls -la /home/g38/files/Alpha"))
    p.d.key("ctrl+grave_accent")
    time.sleep(3)
    p.d.key("ctrl+p")
    time.sleep(3)
    p.type("note")
    time.sleep(3)
    p.d.key("ret")
    time.sleep(4)
    p.d.key("ctrl+end")
    p.type("edited here")
    p.d.key("ctrl+s")
    time.sleep(5)
    p.shot("fp-edited")
    note = read("note.txt")
    verdict("4 a file edited and saved", "edited here" in note, note=note)
    p.d.key("ctrl+shift+b")
    time.sleep(25)
    p.shot("fp-task")
    got = read("task.txt").strip()
    verdict("4 a shell task of tasks.json runs in the environment", "Debian" in got, got=got)

    # 3, the rest: Files.
    p.dock("com.rougeos.Files")
    time.sleep(8)
    p.ui()
    w = p.window("com.rougeos.Files")
    row = next((n for n in p.nodes("Files") if n[2] == "Alpha"), None)
    if row and w:
        p.d.click(*p.point(w, row), count=2)
        time.sleep(4)
        p.ui()
    p.shot("fp-files")
    shown = p.texts("Files")
    verdict("3 the file written by the terminal is seen in Files", any(t == "folder" or (t or "").startswith("folder ") for t in shown), shown=shown[:60])

    # 5. Unlink, with the app open.
    said = switch("Alpha", CODE, "fp-unlink")
    confirm("Alpha", CODE, "fp-unlink")
    time.sleep(8)
    focus(CODE)
    def sees(when):
        pid = flatpak_pid(CODE)
        say(f"{when}: of the folders' files the app's sandbox has:", app_sees(CODE), "pid", pid)
        say(f"{when}: in its mount table:", root(f"grep -E 'files|/doc' /proc/{pid}/mountinfo | awk '{{print $4, $5, $6}}' | cut -c1-200"))
        say(f"{when}: granted documents:", host("flatpak documents --columns=path,application,permissions 2>&1"))

    def close_card():
        n = next((n for n in card() if n[1] == "button" and n[2] and n[2].strip("\u2068\u2069") == "Close"), None)
        if n:
            x, y, w, h = n[3]
            p.d.click(x + w / 2, y + h / 2)
            time.sleep(3)
        say("card after Close:", [n[2] for n in card() if n[2]])

    # A new terminal in the open app: looked at, nothing typed (there may be none to take it).
    focus(CODE)
    p.d.key("ctrl+shift+grave_accent")
    time.sleep(4)
    p.shot("fp-unlinked-new-terminal")
    time.sleep(12)
    p.shot("fp-unlinked-after")
    say("unlinked, a command with no terminal:", plain_command(CODE, "after unlink"))
    say("unlinked: the system says:", [n[2] for n in card() if n[2]])
    sees("unlinked, still open")
    close_card()
    quit_app(CODE)
    say("after quit, pid:", flatpak_pid(CODE))
    open_code("reopened")
    p.d.key("esc")
    time.sleep(3)
    sees("reopened")
    p.shot("fp-code-reopened-before-terminal")
    focus(CODE)
    p.d.key("ctrl+shift+grave_accent")
    time.sleep(20)
    p.d.key("ret")
    time.sleep(3)
    p.type("ls /home/g38/files /home/g38/files/Alpha\n")
    time.sleep(8)
    p.shot("fp-reopened-terminal")
    say("reopened unlinked: the system says:", [n[2] for n in card() if n[2]])
