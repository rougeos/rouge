"""The person's typing methods, and the keys that switch between them (T1922, piece 3; src/typing.rs, `switched`,
and the list in src/shortcut_key.rs): Control-Space and the key 한/영 are the desktop's only for a person who has
a choice. fcitx5 (test/engine-stand-in.py in its place) runs for as long as there is one and the session is in
front, so that nothing of a person who is away runs beside the next one's."""
import json
import os
import shutil
import time

SECONDS = (9, 9)  # pixman and gles on a hosted runner, as the check prints them

A, B, SPACE, CTRL, SHIFT, HANGUL = 30, 48, 57, 29, 42, 122
NORMAL = 0


def step(hc, renderer, target, work):
    rt = os.path.join(work, f"{renderer}-switching")
    beside, config = os.path.join(rt, "stand-in"), os.path.join(rt, "config")
    for folder in (beside, config):
        os.makedirs(folder, 0o700)
    os.chmod(rt, 0o700)
    program = os.path.join(beside, "bwrap")
    shutil.copy(os.path.join(os.path.dirname(os.path.dirname(os.path.abspath(__file__))), "engine-stand-in.py"), program)
    os.chmod(program, 0o700)
    say = lambda ok, what: hc.check(ok, f"{renderer}: switching: {what}")
    comp, ctl, cenv, log = hc.start(renderer, target, rt, "wayland-switching", {
        "ROUGE_COMPOSITOR_TEST_INPUT": "1", "ROUGE_COMPOSITOR_TEST_ENGINE": program, "ROUGE_SHORTCUT_KEY_FOLDER": config,
        "XDG_DATA_HOME": os.path.join(rt, "data")})
    a = None

    def ask(cmd, **q):
        r = hc.ask(ctl, {"cmd": cmd, **q})
        assert r.get("ok"), (cmd, q, r)
        return r

    method = lambda: ask("test_typing")
    key = lambda code, *state: ask("test_key", code=code, **({"state": state[0]} if state else {}))

    def does(keys="answers", start="at once"):
        with open(os.path.join(beside, "how.new"), "w") as f:
            json.dump({"start": start, "keys": keys}, f)
        os.rename(os.path.join(beside, "how.new"), os.path.join(beside, "how"))

    def started():
        path = os.path.join(beside, "starts")
        if not os.path.exists(path):
            return []
        with open(path) as f:
            return [row["pid"] for row in map(json.loads, f) if "pid" in row]

    def is_gone(pid):
        try:
            with open(f"/proc/{pid}/stat") as f:
                return f.read().rsplit(")", 1)[1].split()[0] == "Z"
        except OSError:
            return True

    def file_says(**said):
        with open(os.path.join(config, "keyboard.json.new"), "w") as f:
            json.dump(said, f)
        os.rename(os.path.join(config, "keyboard.json.new"), os.path.join(config, "keyboard.json"))

    korean = [{"typing": "korean"}]
    is_ready = lambda: method()["runs"] and method()["is_ready"]

    def heard():
        """What the app was told, in one row (as in typing.py)."""
        row, finished, unfinished = [], "", ""
        for what in json.loads(a("t heard")):
            part = what.split(":")
            if part[0] != "0":
                row.append(what)
            elif part[1] == "finished":
                finished = part[2]
            elif part[1] == "unfinished":
                unfinished = part[2]
            elif part[1] == "done":
                row.append(finished + (f"[{unfinished}]" if unfinished or not finished else ""))
                finished = unfinished = ""
        return row

    def types(*codes):
        for code in codes:
            key(code)
        hc.wait_for(lambda: not method()["is_busy"], 5, 0.005)
        return heard()

    def control_space(times=1):
        key(CTRL, "press")
        for _ in range(times):
            key(SPACE)
        key(CTRL, "release")
        return types()

    def field():
        """The app's field is one that is asked for text, as an app does once it is told that somebody asks."""
        a("t 0 enable commit")
        heard()

    try:
        does()
        ask("test_typing", added=True)  # (the app is there before the list, and is offered text input)
        path = os.path.join(rt, "libgdk-3.so.0")
        with open(path, "wb") as f:
            f.write(b"x" * 4096)
        a = hc.Probe(target, dict(cenv, PROBE_MAPS=path))
        a("toplevel 300 200 3355aa")
        a("t new 1")
        field()

        # Nobody who has no choice.
        as_today = ["+29", "+57", "-57", "-29", "+122", "-122"]
        for what, said in (("no list", {}), ("an empty one", {"methods": []}), ("a layout alone", {"shortcutKey": "control", "methods": [{"layout": "ru"}]})):
            file_says(**said)
            if "shortcutKey" in said:
                hc.wait_for(lambda: ask("info")["shortcut_key"] == "control", 5)
            else:
                time.sleep(0.3)  # (nothing tells that it was read: longer than between two reads)
            r = control_space() + types(HANGUL)
            now = method()
            say(r == as_today and not now["on"] and not now["runs"] and started() == [], f"with {what} Control-Space and the key 한/영 are the app's, and nothing runs: {r}")

        # A method in the list.
        file_says(methods=korean)
        ready = hc.wait_for(is_ready, 5, 0.01)
        heard()
        r, now = types(A), method()
        say(ready and len(started()) == 1 and r == ["+30", "-30"] and not now["on"] and now["asked"] == 0,
            f"with a method in the list it runs, and is asked nothing before a switch to it: {r}, {now['asked']} asked")
        starts = method()["starts"]
        r = control_space()
        on = method()["on"]
        field()
        word = types(A)
        say(on and "+57" not in r and "-57" not in r and word == ["[A]"], f"Control-Space switches to it, and the app gets no space: {r}, then {word}")
        r = control_space()
        off = not method()["on"]
        plain = types(A)
        say(off and r[:1] == ["+29"] and "A" in r and "+57" not in r and plain == ["+30", "-30"], f"and back, with the word finished as it is shown: {r}, then {plain}")
        r = types(HANGUL)
        on = method()["on"]
        field()
        word = types(A)
        r += types(HANGUL)
        plain = types(B)
        say(on and not method()["on"] and not any("122" in w for w in r) and "A" in r and word == ["[A]"] and plain == ["+48", "-48"],
            f"so does the key 한/영, of which the app hears nothing: {word}, {r}, then {plain}")
        twice = [control_space(2) and method()["on"], control_space(3) and method()["on"]]
        say(twice == [False, True] and method()["starts"] == starts and len(started()) == 1, f"with Control held each press goes on, and no switch starts it anew: {twice}, {method()['starts'] - starts} new")

        # With keys that wait.
        field()
        does({"answers_after": 100})
        key(A)
        key(HANGUL)
        key(B)
        r = types()
        say(r == ["[A]", "A", "leave", "+48", "-48"] or r == ["[A]", "A", "+48", "-48"], f"a switch behind a key that waits for its answer comes after it, and before the next one: {r}")
        does()

        # With Control as the key for shortcuts, and with others held.
        file_says(shortcutKey="control", methods=korean)
        hc.wait_for(lambda: ask("info")["shortcut_key"] == "control", 5)
        control_space()
        on = method()["on"]
        key(SHIFT, "press")
        r = control_space()
        key(SHIFT, "release")
        say(on and method()["on"] and "+57" in r, f"it switches with Control as the key for shortcuts too, and with Shift held it is the app's: {r}")
        heard()

        # The person goes away.
        [pid] = started()
        field()
        types(A)
        ask("test_lock", event="away")
        gone = hc.wait_for(lambda: is_gone(pid), 2, 0.002)
        now = method()
        say(bool(gone) and now["on"] and not now["runs"] and len(started()) == 1, f"as another session comes to the front it is ended, and nothing runs meanwhile: {now['runs']}")
        r = heard()
        say("A" in r, f"the word was finished first: {r}")
        ask("test_lock", event="front")
        ready = hc.wait_for(is_ready, 5, 0.01)
        if ask("lock_state")["lock"]["stage"] != "open":
            ask("unlock")
        hc.wait_for(lambda: a("kfocus") == "kfocus main", 5)
        field()
        r = types(A, SPACE)
        say(ready and method()["on"] and len(started()) == 2 and r == ["[A]", "A "], f"a new one is there as it comes back, and the method is still on: {r}")

        # One that ends too often.
        does("ends")
        for _ in range(3):
            hc.wait_for(is_ready, 5, 0.01)
            types(A)
        hc.wait_for(lambda: not method()["runs"], 5, 0.01)
        now, many = method(), len(started())
        r = types(B)
        does()
        control_space()
        ready = hc.wait_for(is_ready, 5, 0.01)
        field()
        word = types(A, SPACE)
        say(not now["on"] and r == ["+48", "-48"] and ready and len(started()) == many + 1 and word == ["[A]", "A "],
            f"after three ends in a minute the keys are the app's, and a switch tries again: {r}, {word}")

        # No list any more.
        types(A)
        file_says(methods=[])
        off = hc.wait_for(lambda: not method()["runs"], 5, 0.01)
        r = heard()
        plain = control_space()
        say(off and not method()["on"] and "A" in r and plain == ["+29", "+57", "-57", "-29"], f"with the method taken out of the list the word is finished, it is ended, and Control-Space is the app's again: {r}, {plain}")
        say(comp.poll() is None, "the compositor has run through all of it")
    finally:
        if a:
            a.close()
        hc.stop(comp, log)
