"""The person's typing methods, and the keys that switch between them (T1922, piece 3; src/typing.rs, `switched`,
and the list in src/shortcut_key.rs): Control-Space and the key 한/영 are the desktop's only for a person who has
a choice. fcitx5 (test/engine-stand-in.py in its place) runs for as long as there is one and the session is in
front, so that nothing of a person who is away runs beside the next one's."""
import fcntl
import json
import os
import shutil
import signal
import socket
import time

SECONDS = (4, 4)  # pixman and gles on a hosted runner, as the check prints them

A, B, SPACE, CTRL, SHIFT, HANGUL = 30, 48, 57, 29, 42, 122
NORMAL = 0


def step(hc, renderer, target, work):
    rt = os.path.join(work, f"{renderer}-switching")
    beside, config, pieces = (os.path.join(rt, name) for name in ("stand-in", "config", "shell.d"))
    for folder in (beside, config, pieces):
        os.makedirs(folder, 0o700)
    os.chmod(rt, 0o700)
    program = os.path.join(beside, "bwrap")
    shutil.copy(os.path.join(os.path.dirname(os.path.dirname(os.path.abspath(__file__))), "engine-stand-in.py"), program)
    os.chmod(program, 0o700)
    say = lambda ok, what: hc.check(ok, f"{renderer}: switching: {what}")
    path = os.path.join(rt, "desk.sock")
    listener = socket.socket(socket.AF_UNIX, socket.SOCK_STREAM)
    listener.bind(path)
    listener.listen(4)
    with open(os.path.join(pieces, "desk.shell"), "w") as f:
        f.write(f"command = {os.path.abspath(os.path.join(target, 'examples', 'probe-client'))} --connect {path}\nfeed = yes\narea = column\nquestions = question\n")
    comp, ctl, cenv, log = hc.start(renderer, target, rt, "wayland-switching", {
        "ROUGE_COMPOSITOR_TEST_INPUT": "1", "ROUGE_COMPOSITOR_TEST_ENGINE": program, "ROUGE_SHORTCUT_KEY_FOLDER": config,
        "XDG_DATA_HOME": os.path.join(rt, "data")}, ("--shell-folders", pieces))
    a = g = None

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

    def heard(app=None):
        """What the app was told, in one row (as in typing.py)."""
        row, finished, unfinished = [], "", ""
        for what in json.loads((app or a)("t heard")):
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

    def types(*codes, app=None):
        for code in codes:
            key(code)
        hc.wait_for(lambda: not method()["is_busy"], 5, 0.005)
        return heard(app)

    def app_with(file):
        """An app of the toolkit that this file is of, as far as anyone can see."""
        path = os.path.join(rt, file)
        with open(path, "wb") as f:
            f.write(b"x" * 4096)
        return hc.Probe(target, dict(cenv, PROBE_MAPS=path))

    states = []

    def told():
        """What the bar was last told of the methods; "none" where its line has nothing of them."""
        states.extend(state for state in map(json.loads, json.loads(desk("feed"))["lines"]) if "area" in state)
        return states[-1].get("typing", "none") if states else None

    def becomes(**what):
        """Whether the bar is told that, beside the list."""
        want = {"methods": [{"layout": "us", "name": "English (US)"}, {"typing": "korean"}], "plain": None, **what}
        return bool(hc.wait_for(lambda: told() == want, 2, 0.01))

    def chooses(**entry):
        """The person's choice in the bar's menu."""
        desk("feed-write " + (json.dumps({"method": entry}) + "\n").encode().hex())

    def in_piece(name):
        """A letter and a space typed in a field of a surface of the desktop's own, and how often the method was asked."""
        desk(f"layer {name} overlay 200 100 993366 keyboard=ondemand")
        heard(desk)
        ask("test_click", x=hc.SIZE[0] // 2, y=hc.SIZE[1] // 2)
        there = []
        hc.wait_for(lambda: there.extend(heard(desk)) or "here" in there, 5, 0.01)
        desk("t 0 enable commit")
        heard(desk)
        before = method()["asked"]
        r = types(A, SPACE, app=desk)
        desk(f"layer-destroy {name}")
        return r, method()["asked"] - before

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
        desk = hc.ShellProbe(listener)
        its_input = desk("t new 1")
        ask("test_typing", added=True)  # (the apps are there before the list, and are offered text input)
        a = app_with("libgdk-3.so.0")
        a("toplevel 300 200 3355aa")
        a("t new 1")
        field()

        # Nobody who has no choice.
        as_today = ["+29", "+57", "-57", "-29", "+122", "-122"]
        for what, said in (("no list", {}), ("an empty one", {"methods": []}), ("what a later version knows", {"shortcutKey": "control", "methods": [{"later": "ru"}]})):
            file_says(**said)
            if "shortcutKey" in said:
                hc.wait_for(lambda: ask("info")["shortcut_key"] == "control", 5)
            else:
                time.sleep(0.3)  # (nothing tells that it was read: longer than between two reads)
            r = control_space() + types(HANGUL)
            now = method()
            say(told() == "none", f"with {what} the bar is told of none: {told()}")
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
        does("after 100")
        key(A)
        key(HANGUL)
        key(B)
        r = types()
        say(r == ["[A]", "A", "+48", "-48"], f"a switch behind a key that waits for its answer comes after it, and before the next one: {r}")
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

        # The item in the bar.
        field()
        rows = [becomes(on=1)]
        chooses(layout="us")
        rows.append(becomes(on=0) and not method()["on"])
        starts = method()["starts"]
        chooses(typing="small")  # (not in their list)
        chooses(typing="korean")
        rows.append(becomes(on=1) and method()["method"] == "korean" and method()["starts"] == starts)
        control_space()
        rows.append(becomes(on=0))
        types(HANGUL)
        rows.append(becomes(on=1))
        say(rows == [True] * 5, f"the bar is told the list and which is on, and what is chosen there holds: {rows}, {told()}")
        a("t 0 enable kind=0,8 commit")
        rows = [becomes(on=1, plain="field")]
        field()
        rows.append(becomes(on=1))
        g = hc.Probe(target, cenv)  # (of no toolkit that is known)
        g("toplevel 300 200 aa5533")
        rows.append(becomes(on=1, plain="app"))
        g.close()
        g = None
        hc.wait_for(lambda: a("kfocus") == "kfocus main", 5)
        field()
        rows.append(becomes(on=1))
        say(rows == [True] * 4, f"it is told why the keys type plain letters all the same, in a password and in an app that takes no text: {rows}, {told()}")
        ask("lock")
        chooses(layout="us")
        kept = method()["on"]
        ask("unlock")
        hc.wait_for(lambda: a("kfocus") == "kfocus main", 5)
        field()
        say(kept and becomes(on=1), f"behind the lock nothing is chosen there: {told()}")

        # A layout beside it (T2485; more of layouts alone in step `layouts`).
        file_says(shortcutKey="control", methods=[{"layout": "fr"}, *korean])
        three = {"methods": [{"layout": "us", "name": "English (US)"}, {"layout": "fr", "name": "French"}, {"typing": "korean"}]}
        kept = [becomes(on=2, **three)]
        starts = method()["starts"]
        name = lambda: a("typed").split(" ", 7)[7]
        chooses(layout="fr")
        kept.append(becomes(on=1, **three) and hc.wait_for(lambda: name() == "French", 2) and not method()["on"] and method()["runs"])
        chooses(typing="korean")
        kept.append(becomes(on=2, **three) and hc.wait_for(lambda: name() == "English (US)", 2) and method()["on"] and method()["starts"] == starts)
        file_says(shortcutKey="control", methods=korean)
        kept.append(becomes(on=1))
        say(all(kept), f"a layout beside a method: the method is on over the account's own layout, and goes on running under another: {[bool(k) for k in kept]}, {name()}")
        field()

        # The desktop's own surfaces, whose program started before the list was read.
        own, question = in_piece("own"), in_piece("question")
        say(its_input == "inputs 1" and own == (["[A]", "A "], 2) and question == (["+30", "-30", "+57", "-57"], 0),
            f"it types in a field of the desktop's own too, but is asked nothing in the system's question, which may want a password: {its_input}, {own}, {question}")
        hc.wait_for(lambda: a("kfocus") == "kfocus main", 5)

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

        # And as one ends too often under a layout (T2485).
        file_says(shortcutKey="control", methods=[{"layout": "fr"}, *korean])
        becomes(on=2, **three)
        chooses(layout="fr")
        kept = becomes(on=1, **three)
        for _ in range(3):
            many = len(started())
            hc.wait_for(is_ready, 5, 0.01)
            os.kill(started()[-1], signal.SIGKILL)
            hc.wait_for(lambda: len(started()) > many or not method()["runs"], 5, 0.01)
        now = [method()["runs"], len(started()) - many, name()]
        say(kept and now == [False, 0, "French"] and becomes(on=1, **three), f"three ends in a minute leave a layout that is on as it is: {kept}, {now}")
        chooses(typing="korean")
        file_says(shortcutKey="control", methods=korean)
        becomes(on=1)
        hc.wait_for(is_ready, 5, 0.01)

        # An app that leaves its accents to us gets text with the method off too.
        control_space()
        g = app_with("libgtk-4.so.1")
        g("toplevel 300 200 aa5533")
        g("t new 1")
        g("t 0 enable commit")
        heard(g)
        before = method()
        r = types(A, B, app=g)
        say(before["runs"] and not before["on"] and r == ["a", "b"] and method()["asked"] == before["asked"], f"and in a GTK 4 app nothing is asked with the method off: {r}")
        g.close()
        g = None
        hc.wait_for(lambda: a("kfocus") == "kfocus main", 5)
        control_space()
        field()

        # Two of them. (The checks' own is in no person's list.)
        ask("test_typing", list=["korean", "small"])
        if method()["on"]:
            control_space()
        ask("test_typing", list=["korean"])
        ask("test_typing", list=["korean", "small"])
        went = []
        for times in (1, 1, 2, 1, 1, 3):
            control_space(times)
            went.append(method()["method"])
        field()
        r, its = types(A, SPACE), started()
        gone = hc.wait_for(lambda: all(is_gone(pid) for pid in its), 2, 0.01)
        say(went == ["korean", None, "small", None, "small", "small"] and r == ["[A]", "A "], f"with two methods a press goes back to the one before, and with Control held on through the list: {went}, then {r}")
        say(bool(gone), "the one switched to is the one that is asked: what ran for the other is gone")
        file_says(methods=korean, shortcutKey="command")
        hc.wait_for(lambda: ask("info")["shortcut_key"] == "command", 5)
        if not method()["on"]:
            control_space()
        hc.wait_for(is_ready, 5, 0.01)
        field()

        # What it learned is forgotten.
        def learned():
            for folder in (os.path.join(words, "pinyin"), aside):
                os.makedirs(folder, exist_ok=True)
                with open(os.path.join(folder, "user.dict"), "w") as f:
                    f.write("quokka")
            os.symlink(aside, os.path.join(words, "link"))

        is_there = lambda: os.path.isfile(os.path.join(aside, "user.dict"))

        def file_has():
            with open(os.path.join(config, "keyboard.json")) as f:
                return json.load(f)

        words, aside = os.path.join(rt, "data", "fcitx5"), os.path.join(rt, "data", "of-another")
        said = {"later": [1], "methods": korean, "shortcutKey": "command"}
        for what, keys in (("", "answers"), ("one that does not end by itself is ended: ", "stays")):
            field()
            types(A)
            learned()
            does(keys)
            pid, starts, since = started()[-1], method()["starts"], time.monotonic()
            file_says(**said, isForgettingWords=True)
            stops = hc.wait_for(lambda: not method()["runs"], 5, 0.005)
            r, runs_meanwhile = [heard()], False
            if keys == "stays":
                r.append(types(B))
                control_space(2)  # (off and on again, which starts none now)
                runs_meanwhile = method()["runs"]
            done = hc.wait_for(lambda: file_has() == said and is_ready(), 5, 0.01)
            took, left = time.monotonic() - since, sorted(os.listdir(words)) if os.path.exists(words) else None
            now = method()
            ended = [bool(stops), bool(done), is_gone(pid), is_there(), now["starts"] - starts]
            say(ended == [True, True, True, True, 1] and left == [],
                f"{what}asked to forget, it ends, its folder is emptied and no other, and the file asks no more: {left}, {took:.1f} s, {file_has()}, {ended}")
            does()
            field()
            word = types(A)
            say("A" in r[0] and r[1:] in ([], [["b"]]) and not runs_meanwhile and now["on"] and word == ["[A]"],
                f"{what}the word is finished, what is typed is written as it is until it runs again, with the same method: {r}, then {word}")

        # The file is read again before it is written anew: that is no second request.
        starts, folder = method()["starts"], os.open(config, os.O_RDONLY)
        fcntl.flock(folder, fcntl.LOCK_EX)  # (Nobody writes the file meanwhile.)
        file_says(**said, isForgettingWords=True)
        runs = hc.wait_for(lambda: method()["starts"] == starts + 1 and is_ready(), 5, 0.01)
        with open(os.path.join(config, "another"), "w"):
            pass
        is_twice, asks = hc.wait_for(lambda: method()["starts"] != starts + 1, 1, 0.01), "isForgettingWords" in file_has()
        os.close(folder)
        done = hc.wait_for(lambda: file_has() == said, 5, 0.01)
        say(bool(runs and asks and done) and not is_twice and method()["starts"] == starts + 1,
            f"a file that asks to forget is read again before that is taken out of it, and is no second request: {[bool(runs), asks, bool(done)]}, {method()['starts'] - starts} start")

        # What is no list changes none.
        file_says(methods={"typing": "korean"}, shortcutKey="control")
        hc.wait_for(lambda: ask("info")["shortcut_key"] == "control", 5)
        now = method()
        say(now["on"] and now["runs"] and told()["on"] == 1, f"a list that can't be read leaves the last one in force: {told()}")

        # No list any more.
        field()
        types(A)
        file_says(methods=[])
        off = hc.wait_for(lambda: not method()["runs"], 5, 0.01)
        say(bool(hc.wait_for(lambda: told() == "none", 2, 0.01)), f"and the bar is told of none any more: {told()}")
        r = heard()
        plain = control_space()
        say(off and not method()["on"] and "A" in r and plain == ["+29", "+57", "-57", "-29"], f"with the method taken out of the list the word is finished, it is ended, and Control-Space is the app's again: {r}, {plain}")
        learned()
        n = len(started())
        file_says(isForgettingWords=True)
        done = hc.wait_for(lambda: file_has() == {}, 5, 0.01)
        say(bool(done) and not os.path.exists(words) and is_there() and len(started()) == n, "with no method in the list what was learned is forgotten too, and nothing is started for it")
        say(comp.poll() is None, "the compositor has run through all of it")
    finally:
        for app in (a, g):
            if app:
                app.close()
        hc.stop(comp, log)
