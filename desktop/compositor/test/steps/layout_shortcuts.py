"""Shortcuts after a switch between the layouts of one list (T2485; D257, D277): each goes by the layout that is on
now, by the letter, and in a Russian one by the key's place. A shortcut of the desktop's own (Command-M), one to a
window of ours (the keymap it was given says the letter) and one to an app of another maker (told Control).

Nothing is drawn that is looked at, so with gles it returns at once."""
import json
import os
import socket

SECONDS = (9, 0)  # pixman and gles

SPACE, CTRL, META, SEMICOLON, SHIFT_KEY = 57, 29, 125, 39, 42
SHIFT, CONTROL, COMMAND = 1, 4, 64
US, FRENCH, RUSSIAN = "English (US)", "French", "Russian"
# The kernel's numbers of the keys that are M, Q and A there, and what Q types.
M = {US: 50, FRENCH: 39, RUSSIAN: 50}
Q = {US: 16, FRENCH: 30, RUSSIAN: 16}
A = {US: 30, FRENCH: 16, RUSSIAN: 30}
TYPES = {US: "q", FRENCH: "q", RUSSIAN: "й"}


def step(hc, renderer, target, work):
    if renderer == "gles":
        return
    say = lambda ok, what: hc.check(ok, f"{renderer}: {what} (T2485)")
    rt = os.path.join(work, renderer + "-layout-shortcuts")
    config, flatpak, pieces = (os.path.join(rt, n) for n in ("config", "flatpak", "shell.d"))
    for folder in (rt, config, pieces):
        os.mkdir(folder, 0o700)
    active = os.path.join(flatpak, "app", "org.test.Plain", "current", "active")
    os.makedirs(active)
    with open(os.path.join(active, "metadata"), "w") as f:
        f.write("[Application]\nname=org.test.Plain\n")
    entries = os.path.join(active, "export", "share", "applications")
    os.makedirs(entries)
    with open(os.path.join(entries, "org.test.Plain.desktop"), "w") as f:
        f.write("[Desktop Entry]\nType=Application\nCategories=Utility;\n")
    with open(os.path.join(config, "keyboard.json"), "w") as f:
        json.dump({"shortcutKey": "command", "methods": [{"layout": "fr"}, {"layout": "ru"}]}, f)
    probe = os.path.abspath(os.path.join(target, "examples", "probe-client"))
    listeners = []
    for piece, keys in (("dock", "dock = org.rouge.Shell.dock"), ("bar", "area = column")):
        path = os.path.join(rt, piece + ".sock")
        listeners.append(socket.socket(socket.AF_UNIX, socket.SOCK_STREAM))
        listeners[-1].bind(path)
        listeners[-1].listen(4)
        with open(os.path.join(pieces, piece + ".shell"), "w") as f:
            f.write(f"command = {probe} --connect {path}\nfeed = yes\n{keys}\n")
    name = "wayland-layout-shortcuts"
    comp, ctl, cenv, log = hc.start(renderer, target, rt, name, {
        "ROUGE_COMPOSITOR_TEST_INPUT": "1", "ROUGE_SHORTCUT_KEY_FOLDER": config, "XDG_DATA_HOME": os.path.join(rt, "data"),
        "FLATPAK_USER_DIR": flatpak, "FLATPAK_SYSTEM_DIR": os.path.join(rt, "none")}, ("--shell-folders", pieces))
    probes, boxes, dock, bar = [], [], None, None

    def key(code, state):
        hc.told_to(ctl, {"cmd": "test_key", "code": code, "state": state})

    def tap(code):
        key(code, "press")
        key(code, "release")

    def command(code):
        key(META, "press")
        tap(code)
        key(META, "release")

    def windows():
        return hc.told_to(ctl, {"cmd": "windows"})["windows"]

    def window(is_other=False):
        """A new window with the keyboard: of no sandbox, or of an app of another maker."""
        env = cenv
        if is_other:
            box = hc.Sandbox(rt, f"box-{len(boxes)}", os.path.join(rt, name), engine="org.flatpak", app="org.test.Plain", instance=str(len(boxes)))
            boxes.append(box)
            env = dict(cenv, WAYLAND_DISPLAY=box.path)
        p = hc.Probe(target, env)
        probes.append(p)
        p.width = 200 + len(probes)
        p(f"toplevel {p.width} 120 3355aa")
        assert hc.wait_for(lambda: any(w["width"] == p.width and w["focused"] for w in windows()), 5), windows()
        if is_other:
            # (Its metadata has been read.)
            key(META, "press")
            assert hc.wait_for(lambda: p("mods") == f"mods {CONTROL}", 5), p("mods")
            key(META, "release")
            assert hc.wait_for(lambda: p("mods") == "mods 0", 5), p("mods")
        return p

    def layout(p):
        return p("typed").split(" ", 7)[7]

    def switch():
        """Control-Space, once."""
        key(CTRL, "press")
        tap(SPACE)
        key(CTRL, "release")

    def to(want, p):
        """With the key that switches, Control held for as many taps as it takes."""
        key(CTRL, "press")
        for _ in range(4):
            before = layout(p)
            if before == want:
                break
            tap(SPACE)
            hc.wait_for(lambda: layout(p) != before, 3, 0.02)
        key(CTRL, "release")
        assert layout(p) == want, (want, layout(p))

    def chooses(code, p, want):
        """With the bar's item."""
        bar("feed-write " + (json.dumps({"method": {"layout": code}}) + "\n").encode().hex())
        assert hc.wait_for(lambda: layout(p) == want, 3, 0.02), (want, layout(p))

    def minimizes(p, code, wait=3):
        """Command and `code`, and whether `p`'s window goes to the dock for it."""
        command(code)
        gone = lambda: any(w["width"] == p.width and w["minimized"] for w in windows())
        return bool(hc.wait_for(gone, wait, 0.02))

    def sent(p, code, is_shifted=False):
        """The modifiers `p` was told at the press of `code` with Command held, and what it typed."""
        p("keylog")
        p("typed")
        if is_shifted:
            key(SHIFT_KEY, "press")
        command(code)
        if is_shifted:
            key(SHIFT_KEY, "release")
        hc.wait_for(lambda: p("mods") == "mods 0", 5)
        press = next((e for e in p("keylog").split()[1:] if e.startswith(f"{code}+")), None)
        return (int(press.split("+")[1]) if press else None), p("typed").split(" ", 7)[5]

    def told_other(p, code):
        """The modifiers at Command and `code`, and what the key alone types in that app."""
        mods = sent(p, code)[0]
        tap(code)
        return mods, p("typed").split(" ", 7)[5]

    def keys_of(p):
        """The presses and releases it was sent, without the modifiers told."""
        return [e[:e.index("+") + 1] if "+" in e else e[:e.index("-") + 1] for e in p("keylog").split()[1:]]

    def nothing_held():
        """A window that gets the keyboard is told of no key that is held."""
        said = window()("enter-keys").split()[1:]
        return said == []

    try:
        hc.wait_for(lambda: hc.ask(ctl, {"cmd": "info"}).get("shortcut_key") == "command")
        dock, bar = (hc.ShellProbe(listener) for listener in listeners)
        # (Windows are minimized only while the dock is on the screen.)
        dock("layer org.rouge.Shell.dock top 400 50 222222 anchor=b exclusive=50 keyboard=none")

        for on in (FRENCH, RUSSIAN, US):
            p = window()
            to(on, p)
            if on == FRENCH:
                p("keylog")
                kept = not minimizes(p, M[US], 0.5)
                say(kept and f"{M[US]}+" in keys_of(p), f"{on}: the key that was M in the American one is the comma's, and is the app's: {kept}")
            got = minimizes(p, M[on])
            say(got, f"{on}: Command-M of this layout minimizes the window: {got}")
            got = sent(window(), Q[on])
            say(got == (COMMAND, TYPES[on]), f"{on}: a window of ours is sent Command with the key that is Q there: {got}")
            other = window(is_other=True)
            got = told_other(other, Q[on])
            say(got == (CONTROL, TYPES[on]), f"{on}: an app of another maker is told Control with the key that is Q there: {got}")
            if on != RUSSIAN:
                # (With Shift, so that it is not the desktop's Command-M.)
                got = sent(other, SEMICOLON, is_shifted=True)[0]
                want = (CONTROL if on == FRENCH else COMMAND) | SHIFT
                say(got == want, f"{on}: the key right of L is M in French alone, and is told so: {got}, wanted {want}")

        # At once: the shortcut right behind the key that switches, with no wait. (One tap goes to the one before.)
        for on, before in ((US, FRENCH), (FRENCH, US)):
            p, o = window(), window(is_other=True)
            to(on, o)
            to(before, o)
            switch()
            told = told_other(o, Q[on])
            switch()
            switch()
            say(told == (CONTROL, TYPES[on]) and layout(o) == on, f"at once after the key, the app of another maker is sent {on}'s Q with Control: {told}, {layout(o)}")
            p = window()
            to(before, p)
            switch()
            got = minimizes(p, M[on])
            say(got, f"at once after the key, {on}'s Command-M minimizes: {got}")

        # A switch with Command held, which the key cannot do: the bar's item.
        other = window(is_other=True)
        to(US, other)
        key(META, "press")
        hc.wait_for(lambda: other("mods") == f"mods {CONTROL}", 3)
        chooses("fr", other, FRENCH)
        now = other("mods")
        say(now == f"mods {CONTROL}", f"with Command held over a switch, the app of another maker is still told Control: {now}")
        other("keylog")
        key(SHIFT_KEY, "press")
        tap(SEMICOLON)
        key(SHIFT_KEY, "release")
        key(META, "release")
        hc.wait_for(lambda: other("mods") == "mods 0", 5)
        got = [e for e in other("keylog").split()[1:] if e.startswith(f"{SEMICOLON}+")]
        say(got == [f"{SEMICOLON}+{CONTROL | SHIFT}"], f"and French's M, pressed with it still held, goes with Control: {got}")
        p = window()
        key(META, "press")
        chooses("ru", p, RUSSIAN)
        tap(M[RUSSIAN])
        got = bool(hc.wait_for(lambda: any(w["width"] == p.width and w["minimized"] for w in windows()), 3, 0.02))
        key(META, "release")
        say(got, f"with Command held over a switch, the desktop's own goes by the new layout: {got}")

        # A key that is held over the switch.
        other = window(is_other=True)
        chooses("us", other, US)
        other("keylog")
        key(META, "press")
        key(A[US], "press")
        chooses("fr", other, FRENCH)
        key(A[US], "release")
        key(META, "release")
        hc.wait_for(lambda: other("mods") == "mods 0", 5)
        got, mods = [e for e in keys_of(other) if e.startswith(f"{A[US]}")], other("mods")
        free = nothing_held()
        say(got == [f"{A[US]}+", f"{A[US]}-"] and mods == "mods 0" and free, f"a shortcut's key held over a switch is let go in the app, and nothing stays pressed: {got}, {mods}, {free}")
        p = window()
        to(US, p)
        p("keylog")
        key(A[US], "press")
        key(CTRL, "press")
        tap(SPACE)
        key(CTRL, "release")
        switched = bool(hc.wait_for(lambda: layout(p) != US, 3, 0.02))
        key(A[US], "release")
        seen = []
        hc.wait_for(lambda: seen.extend(keys_of(p)) or f"{A[US]}-" in seen, 3)
        got, mods = [e for e in seen if e.startswith(f"{A[US]}")], p("mods")
        free = nothing_held()
        say(switched and got == [f"{A[US]}+", f"{A[US]}-"] and mods == "mods 0" and free, f"a key held over Control-Space is let go in the app, and nothing stays pressed: {switched}, {got}, {mods}, {free}")
        p = window()
        to(US, p)
        p("keylog")
        key(META, "press")
        key(M[US], "press")
        gone = bool(hc.wait_for(lambda: any(w["width"] == p.width and w["minimized"] for w in windows()), 3, 0.02))
        after = window()
        chooses("fr", after, FRENCH)
        after("keylog")
        key(M[US], "release")
        key(META, "release")
        hc.wait_for(lambda: after("mods") == "mods 0", 5)
        stray = [e for e in keys_of(after) if e.startswith(f"{M[US]}")]
        free = nothing_held()
        say(gone and stray == [] and free, f"a desktop's shortcut held over a switch: its release goes to no app, and nothing stays pressed: {gone}, {stray}, {free}")
    finally:
        for p in probes:
            p.close()
        for piece in (dock, bar):
            if piece:
                piece.close()
        for box in boxes:
            box.close()
        hc.stop(comp, log)
        for listener in listeners:
            listener.close()
