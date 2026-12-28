"""Command in apps of other makers (T1796): a Flatpak app that does not follow the choice is told
Control where Command is held, a terminal for copy and paste only, and nobody else anything."""
import json
import os

SECONDS = (6, 6)  # pixman and gles on a hosted runner, as the check prints them

# The kernel's numbers, and the modifiers' places in a mask.
A, C, V, LEFT, SHIFT_KEY, CONTROL_KEY, META = 30, 46, 47, 105, 42, 29, 125
ALT_KEY, F4 = 56, 62
SHIFT, CONTROL, ALT, COMMAND = 1, 4, 8, 64


def step(hc, renderer, target, work):
    say = lambda ok, what: hc.check(ok, f"{renderer}: {what} (T1796)")
    rt = os.path.join(work, f"{renderer}-command-for-others")
    config, flatpak = os.path.join(rt, "config"), os.path.join(rt, "flatpak")
    os.makedirs(config, 0o700)

    def chosen(key):
        with open(os.path.join(config, "keyboard.json.new"), "w") as f:
            json.dump({"shortcutKey": key}, f)
        os.rename(os.path.join(config, "keyboard.json.new"), os.path.join(config, "keyboard.json"))
        hc.wait_for(lambda: hc.ask(ctl, {"cmd": "info"}).get("shortcut_key") == key)

    def install(app, metadata="", categories="Utility;"):
        active = os.path.join(flatpak, "app", app, "current", "active")
        entries = os.path.join(active, "export", "share", "applications")
        os.makedirs(entries)
        with open(os.path.join(active, "metadata"), "w") as f:
            f.write(f"[Application]\nname={app}\n{metadata}")
        with open(os.path.join(entries, f"{app}.desktop"), "w") as f:
            f.write(f"[Desktop Entry]\nType=Application\nCategories={categories}\n")

    install("org.test.Plain")
    install("org.test.Follows", "[X-Rouge]\nfollows-shortcut-key=true\n")
    install("org.test.Terminal", categories="System;TerminalEmulator;")
    name = "wayland-command-for-others"
    comp, ctl, cenv, log = hc.start(renderer, target, rt, name, {
        "ROUGE_COMPOSITOR_TEST_INPUT": "1", "ROUGE_SHORTCUT_KEY_FOLDER": config,
        "FLATPAK_USER_DIR": flatpak, "FLATPAK_SYSTEM_DIR": os.path.join(rt, "none")})
    probes, boxes = [], []

    def key(code, state):
        hc.told_to(ctl, {"cmd": "test_key", "code": code, "state": state})

    def tap(*codes):
        for code in codes:
            key(code, "press")
        for code in reversed(codes):
            key(code, "release")

    def window(app=None, engine="org.flatpak", instance=None):
        """A window that has the keyboard, of the sandboxed app `app`, or of no sandbox."""
        env = cenv
        if app:
            box = hc.Sandbox(rt, f"box-{len(boxes)}", os.path.join(rt, name), engine=engine, app=app, instance=instance or str(len(boxes)))
            boxes.append(box)
            env = dict(cenv, WAYLAND_DISPLAY=box.path)
        p = hc.Probe(target, env)
        probes.append(p)
        width = 200 + len(probes)
        p(f"toplevel {width} 120 3355aa")
        hc.wait_for(lambda: any(w["width"] == width and w["focused"] for w in hc.ask(ctl, {"cmd": "windows"})["windows"]), 5)
        return p

    def held(p, want):
        """The modifiers the window is told while Command is down, waited for until `want`."""
        key(META, "press")
        hc.wait_for(lambda: p("mods") == f"mods {want}", 5)
        got = p("mods")
        key(META, "release")
        hc.wait_for(lambda: p("mods") == "mods 0", 5)
        return int(got.split()[1])

    def sent(p, code, *with_):
        """What the window was told with Command held: the modifiers at the press of `code`."""
        p("keylog")
        tap(META, *with_, code)
        hc.wait_for(lambda: p("mods") == "mods 0", 5)
        log_ = p("keylog").split()[1:]
        press = next((e for e in log_ if e.startswith(f"{code}+")), None)
        return int(press.split("+")[1]) if press else None

    try:
        hc.wait_for(lambda: hc.ask(ctl, {"cmd": "info"}).get("shortcut_key") == "command")
        plain = window("org.test.Plain")
        got = held(plain, CONTROL)
        say(got == CONTROL, f"an app without the flag is told Control where Command is held: {got}")
        got = [sent(plain, A), sent(plain, C), sent(plain, V), sent(plain, A, SHIFT_KEY)]
        say(got == [CONTROL, CONTROL, CONTROL, CONTROL | SHIFT], f"its letters come with Control, and Shift with it: {got}")
        plain("keylog")
        key(META, "press")
        tap(LEFT)
        tap(A)
        key(META, "release")
        hc.wait_for(lambda: plain("mods") == "mods 0", 5)
        log_ = plain("keylog").split()[1:]
        got = [e for e in log_ if e.split("+")[0] in (str(LEFT), str(A))]
        say(got == [f"{LEFT}+{COMMAND}", f"{A}+{CONTROL}"], f"an arrow comes with Command as typed, the next letter with Control: {got}")
        got = sent(plain, A, CONTROL_KEY)
        say(got == CONTROL | COMMAND, f"with Control held too, nothing is changed: {got}")

        chosen("control")
        got = held(plain, COMMAND)
        say(got == COMMAND, f"with Control chosen the app is told what is held: {got}")
        # Alt-F4 is the desktop's with Control chosen, and the app's with Command.
        def alt_f4():
            plain("keylog")
            tap(ALT_KEY, F4)
            hc.wait_for(lambda: plain("mods") == "mods 0", 5)
            return [e for e in plain("keylog").split()[1:] if e.startswith(f"{F4}+")]

        def closes():
            return int(plain("pings").split()[-1])

        got = alt_f4()
        hc.wait_for(lambda: closes() == 1, 5)
        say((got, closes()) == ([], 1), f"with Control chosen Alt-F4 asks the window to close, and the app gets no F4: {got}, {closes()}")
        chosen("command")
        got = alt_f4()
        say((got, closes()) == ([f"{F4}+{ALT}"], 1), f"with Command chosen Alt-F4 is the app's: {got}, {closes()}")
        key(META, "press")
        chosen("control")
        hc.wait_for(lambda: plain("mods") == f"mods {COMMAND}", 5)
        now = plain("mods")
        chosen("command")
        hc.wait_for(lambda: plain("mods") == f"mods {CONTROL}", 5)
        back = plain("mods")
        key(META, "release")
        say((now, back) == (f"mods {COMMAND}", f"mods {CONTROL}"), f"a change of the choice with Command held is told at once: {now}, {back}")

        follows = window("org.test.Follows")
        got = held(follows, COMMAND), sent(follows, C)
        say(got == (COMMAND, COMMAND), f"an app with the flag is told Command: {got}")
        person = window()
        got = held(person, COMMAND), sent(person, C)
        say(got == (COMMAND, COMMAND), f"a program in no sandbox is told Command: {got}")
        # The id and the instance of the first window: what was read of that one is not this one's.
        other = window("org.test.Plain", engine="org.example.Sandbox", instance="0")
        got = held(other, COMMAND), sent(other, C)
        say(got == (COMMAND, COMMAND), f"an app of another sandbox is told Command, whatever id it has: {got}")
        unknown = window("org.test.Absent")
        got = held(unknown, COMMAND), sent(unknown, C)
        say(got == (COMMAND, COMMAND), f"an app whose metadata is not there is told Command: {got}")

        terminal = window("org.test.Terminal")
        got = held(terminal, COMMAND), sent(terminal, A), sent(terminal, C), sent(terminal, V)
        say(got == (COMMAND, COMMAND, CONTROL | SHIFT, CONTROL | SHIFT), f"a terminal is told Command, but Control and Shift for C and V: {got}")

        # The focus moves with Command held: each window is told by its own rule.
        last = window("org.test.Plain")
        key(META, "press")
        hc.wait_for(lambda: last("mods") == f"mods {CONTROL}", 5)
        said = window()
        hc.wait_for(lambda: said("mods") == f"mods {COMMAND}", 5)
        mine = said("mods")
        said.close()
        hc.wait_for(lambda: last("mods") == f"mods {CONTROL}", 5)
        back = last("mods")
        key(META, "release")
        say((mine, back) == (f"mods {COMMAND}", f"mods {CONTROL}"), f"the keyboard moves with Command held, and each window is told its own: {mine}, {back}")
    finally:
        for p in probes:
            p.close()
        for box in boxes:
            box.close()
        hc.stop(comp, log)
    new_account(hc, renderer, target, rt, say)


def new_account(hc, renderer, target, rt, say):
    """An account with no file is given one by its keyboards (shortcut_key.rs): here none of a
    Mac's, so Control."""
    config, devices = os.path.join(rt, "new-config"), os.path.join(rt, "devices")
    os.makedirs(devices)
    comp, ctl, _, log = hc.start(renderer, target, rt, "wayland-command-new-account", {
        "ROUGE_SHORTCUT_KEY_FOLDER": config, "ROUGE_COMPOSITOR_TEST_INPUT_DEVICES": devices})
    try:
        hc.wait_for(lambda: hc.ask(ctl, {"cmd": "info"}).get("shortcut_key") == "control", 5)
        got = hc.ask(ctl, {"cmd": "info"}).get("shortcut_key")
        try:
            with open(os.path.join(config, "keyboard.json")) as f:
                kept = f.read()
        except OSError as e:
            kept = str(e)
        say((got, kept) == ("control", '{"shortcutKey":"control"}\n'), f"a new account is given its key, and it is kept: {got}, {kept!r}")
    finally:
        hc.stop(comp, log)
