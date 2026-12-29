"""What becomes of the keys while a typing method is on (T1922, piece 1b; src/typing.rs), with a method
small enough to foretell (src/small_method.rs): it shows letters as unfinished capitals, a third one
finishes the two before it, and any key that is no letter finishes the word and is not taken. And the
accents that are made here (T1922, piece 1d; src/accents.rs)."""
import json
import os
import time

SECONDS = (21, 21)  # pixman and gles on a hosted runner, as the check prints them

A, B, C, D, ONE, SPACE, RETURN, BACKSPACE, CTRL, SHIFT, OPTION, COMMAND = 30, 48, 46, 32, 2, 57, 28, 14, 29, 42, 56, 125
E, O, T, ESCAPE, ACUTE, GRAVE, CIRCUMFLEX, COMPOSE = 18, 24, 20, 1, 40, 41, 7, 127  # the last four by the layout below
NORMAL, PASSWORD = 0, 8


def step(hc, renderer, target, work):
    rt = os.path.join(work, f"{renderer}-typing")
    os.mkdir(rt, 0o700)
    say = lambda ok, what: hc.check(ok, f"{renderer}: typing: {what}")
    comp, ctl, cenv, log = hc.start(renderer, target, rt, "wayland-typing", {"ROUGE_COMPOSITOR_TEST_INPUT": "1", "XKB_DEFAULT_LAYOUT": "us", "XKB_DEFAULT_VARIANT": "intl", "XKB_DEFAULT_OPTIONS": "compose:menu"})
    hc.ask(ctl, {"cmd": "test_typing", "added": True})

    def app_with(*files, cenv=cenv):
        """An app of the toolkit that these files are of, as far as anyone can see."""
        paths = [os.path.join(rt, file) for file in files]
        for path in paths:
            with open(path, "wb") as f:
                f.write(b"x" * 4096)
        return hc.Probe(target, dict(cenv, PROBE_MAPS=":".join(paths)))
    a = app_with("libgdk-3.so.0")

    def ask(cmd, **q):
        r = hc.ask(ctl, {"cmd": cmd, **q})
        assert r.get("ok"), (cmd, q, r)
        return r

    method = lambda **q: ask("test_typing", **q)
    key = lambda code, *state: ask("test_key", code=code, **({"state": state[0]} if state else {}))
    pointer = lambda: ask("scale")["outputs"][0]["pointer"]

    def heard(app=a):
        """What the app was told, in one row: "[A]" is unfinished text, "AB[C]" finished and unfinished
        in one change, "[]" neither; "+30 -30" a key, "press release" a button, "gone here" the keyboard."""
        row, finished, unfinished = [], "", ""
        for what in json.loads(app("t heard")):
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

    def wrote(row):
        """The finished text in it."""
        return "".join(x.split("[")[0] for x in row if x[0] not in "+-" and x not in ("press", "release", "gone", "here"))

    def settled(app=a):
        """`heard` once every question so far has its answer and nothing waits."""
        hc.wait_for(lambda: not method()["is_busy"], 5, 0.005)
        return heard(app)

    def types(*codes, app=a):
        for code in codes:
            key(code)
        return settled(app)

    try:
        a("toplevel 300 200 3355aa")
        win = hc.window(ctl)
        a("t new 1")
        inside = dict(x=win["x"] + 50, y=win["y"] + 50)
        ask("test_motion", **inside)

        a("t 0 enable commit")
        heard()
        r = types(A)
        say(r == ["+30", "-30"] and method()["asked"] == 0, f"no method is on: a letter is the app's: {r}")
        r = method(on=True)
        a("t 0 enable commit")
        heard()
        say(r["on"] and r["starts"] == 1, f"one is turned on: {r}")

        # The method's keys, and those it leaves.
        r = types(A, B, C)
        say(r == ["[A]", "[AB]", "AB[C]"], f"letters it takes are unfinished text, then finished, and no keys: {r}")
        r = types(SPACE, A, ONE)
        say(r == ["C ", "[A]", "A1"], f"a character that it does not take is text too, in one change with the word: {r}")
        r = types(A, RETURN)
        say(r == ["[A]", "A", "+28", "-28"], f"Return is a key, after the word: {r}")
        r = types(A, BACKSPACE, BACKSPACE)
        say(r == ["[A]", "[]", "+14", "-14"], f"Backspace is the method's in a word, and the app's else: {r}")

        # What waits, waits in order.
        method(how={"answers_after": 150})
        t = time.monotonic()
        key(A)
        method(how="answers")
        for code in (B, SPACE, C, RETURN):
            key(code)
        ask("test_button", state="press", **inside)
        ask("test_button", state="release", **inside)
        ask("test_motion", x=win["x"] - 20, y=win["y"] - 40)
        key(D)
        waits, took = method()["waiting"], time.monotonic() - t
        r = settled()
        say(waits == 15 and pointer() == [win["x"] - 20, win["y"] - 40] and r == ["[A]", "[AB]", "AB ", "[C]", "C", "+28", "-28", "press", "release", "[D]"],
            f"keys and a click that come while a question is open ({waits} of them within {took * 1000:.0f} ms) are done after it, in order, and the click where the pointer was: {r}")

        # What finishes the word.
        key(CTRL, "press")
        r = types(C)
        key(CTRL, "release")
        r += heard()
        say(r == ["+29", "D", "+46", "-46", "-29"], f"a shortcut finishes the word, then goes to the app: {r}")
        r = types(A)
        ask("test_button", state="press", **inside)
        ask("test_button", state="release", **inside)
        r += settled()
        say(r == ["[A]", "A", "press", "release"], f"so does a press of the pointer: {r}")
        r = types(A)
        a("d open two 200 100 aa5533")
        r += heard()
        say(r == ["[A]", "A", "gone", "here"], f"and another window, while the first still has the keyboard: {r}")
        a("d close two")
        hc.wait_for(lambda: a("kfocus") == "kfocus main", 5)
        a("t 0 enable commit")
        heard()
        types(SPACE)
        method(how={"answers_after": 240})
        key(A)
        key(B)
        a("d open two 200 100 aa5533")
        r = settled()
        say(r == ["a", "gone", "here", "+48", "-48"], f"a window that opens while a question is open does not wait: its key stays in the first, the next goes to the new one: {r}")
        hc.wait_for(lambda: not method()["is_late"], 5, 0.01)
        method(how="answers")
        a("d close two")
        hc.wait_for(lambda: a("kfocus") == "kfocus main", 5)
        a("t 0 enable commit")
        heard()
        r, before = types(A), method()["asked"]
        ask("lock")
        key(B)
        r += heard()
        now = method()["asked"]
        say(r == ["[A]", "A", "gone"] and now == before, f"and the lock, under which nothing is asked: {r}, {now - before} asked")
        ask("unlock")
        hc.wait_for(lambda: a("kfocus") == "kfocus main", 5)
        a("t 0 enable commit")
        heard()
        stage = lambda: ask("lock_state")["lock"]["stage"]
        r, was = types(A), stage()
        hc.wait_for(lambda: stage() == "open", 5, 0.02)
        r += types(B)
        say(was == "opening" and stage() == "open" and r == ["[A]", "[AB]"], f"a word begun while the lock still goes away ({was}) goes on after it: {r}")
        a("t 0 disable commit")

        # Where nothing is asked.
        heard()
        before = method()["asked"]
        r = types(A)
        a(f"t 0 enable kind=0,{PASSWORD} commit")
        r += types(B)
        say(r == ["+30", "-30", "+48", "-48"] and method()["asked"] == before, f"with no field, and in a password's, the keys are the app's and nothing is asked: {r}")
        a("t 0 enable commit")
        heard()
        r = types(A)
        a(f"t 0 kind=0,{PASSWORD} commit")
        r += types(B)
        a("t 0 enable commit")
        r += types(C)
        say(r == ["[A]", "+48", "-48", "[C]"], f"a field that turns into a password's in the middle of a word gets keys, and the word is over: {r}")
        a("t 0 enable commit")
        r = types(D)
        say(r == ["[D]"], f"and so it is in a field enabled anew: {r}")
        types(SPACE)

        # A key that is held.
        many, t = [], time.monotonic()

        def more():
            many.extend(heard())
            return len(many)
        key(A, "press")
        hc.wait_for(lambda: more() >= 5, 5)
        key(A, "release")
        most = 2 + (time.monotonic() - t - 0.6) * 25  # the keyboard's delay and its rate
        more()
        time.sleep(0.15)  # three more, if it went on
        rests = heard()
        say(5 <= len(many) <= most and many == (["[A]"] + ["[AA]", "AA[A]"] * len(many))[:len(many)] and rests == [],
            f"a letter that is held comes again until its release: {many}, {most:.1f} at most, then {rests}")
        types(SPACE)
        types(A, B)
        key(BACKSPACE, "press")
        many = []
        hc.wait_for(lambda: more() >= 3, 5)
        key(BACKSPACE, "release")
        more()
        say(many == ["[A]", "[]", "+14", "-14"], f"Backspace held through the word is the app's from there on: {many}")

        # A method that does not answer.
        r = types(A)
        method(how="is_silent")
        starts, t = method()["starts"], time.monotonic()
        for code in (B, C, SPACE, RETURN):
            key(code)
        hc.wait_for(lambda: method()["waiting"] == 0, 5, 0.01)
        took = time.monotonic() - t
        r += heard()
        say(r == ["[A]", "Ab", "c", " ", "+28", "-28"] and 0.24 < took < 1.5 and method()["starts"] == starts,
            f"with no answer the word stays as it is shown, and the keys that waited follow as they are: {r}, after {took * 1000:.0f} ms")
        asked = method()["asked"]
        r = types(D)
        say(r == ["d"] and method()["asked"] == asked, f"so do the next ones, which it is not asked about: {r}")
        new = hc.wait_for(lambda: method()["starts"] == starts + 1, 5, 0.02)
        took = time.monotonic() - t
        r = types(A)
        say(new and took > 1.9 and r == ["[A]"], f"after 2 s it is started again, and the next letter is its own: {took:.1f} s, {r}")
        types(SPACE)
        method(how={"answers_after": 400})
        key(A)
        hc.wait_for(lambda: method()["is_late"], 5, 0.01)
        r = heard()
        hc.wait_for(lambda: not method()["is_late"], 5, 0.01)
        r += heard()
        method(how="answers")
        r += types(B)
        say(r == ["a", "[B]"] and method()["starts"] == starts + 1, f"an answer that comes too late is dropped, and its word forgotten: {r}")

        # One that ends.
        types(SPACE)
        r = types(A)
        method(how="ends")
        r += types(B)
        now = method()
        r += types(C)
        say(r == ["[A]", "Ab", "[C]"] and now["starts"] == starts + 2, f"one that ends in the middle of a word is started again at once: {r}")
        method(how="ends")
        r = types(D)
        now = method()
        r += types(A)
        say(r == ["Cd", "+30", "-30"] and not now["on"] and now["starts"] == starts + 2, f"the third end within a minute is the last, and the keys are the app's: {r}, {now}")

        def begins(how="answers"):
            """A method turned on anew, in a field that is so too."""
            method(on=True, how=how)
            a("t 0 enable commit")
            heard()
            return method()["starts"]

        # A field that changes under the keys.
        begins({"answers_after": 150})
        key(A)
        a(f"t 0 kind=0,{PASSWORD} commit")
        key(B)
        a(f"t 0 kind=0,{NORMAL} commit")
        r = settled()
        asked = method()["asked"]
        r += types(C)
        say(r == ["+30", "-30", "+48", "-48", "[C]"] and method()["asked"] == asked + 1,
            f"a password's field for a moment, while a question is open: what was typed in it is not asked about, nor what was asked before put there: {r}")
        begins({"answers_after": 150})
        key(A)
        key(B)
        a("t 0 enable commit")
        r = settled()
        r += types(C)
        say(r == ["+30", "-30", "+48", "-48", "[C]"], f"nor is what was typed in the field before, in one enabled anew: {r}")
        begins()
        r = types(A)
        a(f"t 0 kind=0,{PASSWORD} commit")
        a(f"t 0 kind=0,{NORMAL} commit")
        r += types(B)
        say(r == ["[A]", "[B]"], f"and a word does not go on after it: {r}")
        begins({"answers_after": 100})
        key(A)
        a("t 0 disable commit")
        r = settled()
        a("t 0 enable commit")
        method(how="answers")
        r += types(B)
        say(r == ["+30", "-30", "[B]"], f"a key that the method took is the app's after all, if the field has gone: {r}")

        # Control after a letter that is held.
        begins()
        key(A, "press")
        key(CTRL, "press")
        asked = method()["asked"]
        time.sleep(0.75)  # past the keyboard's delay
        now = method()["asked"]
        key(A, "release")
        key(CTRL, "release")
        r = heard()
        say(r == ["[A]", "+29", "-29"] and now == asked, f"a letter that is held is not repeated under Control: {r}, {now - asked} asked")

        # What comes after a key waits until the app has read it. This one answers a ping, and reads on, after so long:
        reads_after = lambda ms, app=a: app(f"pong-delay {ms}")
        goes_on = lambda most=5: hc.wait_for(lambda: method()["waiting"] == 0, most, 0.002)

        def clicks():
            ask("test_button", state="press", **inside)
            ask("test_button", state="release", **inside)
        begins()
        t = time.monotonic()
        r = types(RETURN, A)
        at_once = time.monotonic() - t
        types(SPACE)
        reads_after(400)
        asked, t = method()["asked"], time.monotonic()
        key(RETURN)
        key(A)
        now = method()
        r += settled()
        took = time.monotonic() - t
        say(now["is_app_reading"] and now["asked"] == asked + 1 and took >= 0.4 and at_once < 0.2 and r == ["+28", "-28", "[A]"] * 2,
            f"a letter after a Return waits until the app has read that, {took * 1000:.0f} ms, and is the method's then; {at_once * 1000:.0f} in one that reads at once: {r}")
        types(SPACE)
        reads_after(1400)
        t = time.monotonic()
        key(RETURN)
        key(A)
        goes_on()
        took, t = time.monotonic() - t, time.monotonic()
        key(RETURN)
        key(B)
        goes_on()
        again = time.monotonic() - t
        reads_after(100)
        r = settled()
        key(RETURN)
        now = method()
        r += types(C)
        say(1 <= took < 1.3 and again < 0.2 and now["is_app_reading"] and r == ["+28", "-28", "[A]", "A", "+28", "-28", "[B]", "B", "+28", "-28", "[C]"],
            f"one that stands still costs {took * 1000:.0f} ms, then {again * 1000:.0f}, until it has answered: {r}")

        # The person's way out of it waits for no app.
        types(SPACE)
        reads_after(1000)
        rows, seen = [], []
        for what, code in (("a click", None), ("Escape", ESCAPE), ("Control", CTRL), ("Option", OPTION), ("Command", COMMAND)):
            key(RETURN)
            key(A)
            is_waiting, t = method()["is_app_reading"], time.monotonic()
            if code in (None, ESCAPE):
                key(ESCAPE) if code else clicks()
            else:
                key(code, "press")
            goes_on(1)
            seen.append((what, is_waiting, round((time.monotonic() - t) * 1000)))
            if code not in (None, ESCAPE):
                key(C)
                key(code, "release")
            rows += ["+28", "-28", "[A]"] + (["A", "press", "release"] if code is None else ["A", "+1", "-1"] if code == ESCAPE else [f"+{code}", "A", "+46", "-46", f"-{code}"])
        key(CTRL, "press")
        key(C)
        is_waiting, t = method()["is_app_reading"], time.monotonic()
        key(B)
        goes_on(1)
        seen.append(("another key with Control still held", is_waiting, round((time.monotonic() - t) * 1000)))
        key(C)
        key(CTRL, "release")
        key(D)
        now = method()
        r = settled()
        say(all(is_waiting and ms < 200 for _, is_waiting, ms in seen) and r == [*rows, "+29", "+46", "-46", "+48", "-48", "+46", "-46", "-29", "[D]"], f"a way out of it ends that at once, with all in its order: {seen}, {r}")
        say(now["is_app_reading"] and now["waiting"] > 0, f"and a letter typed after Control was let go waits again: {now}")
        types(SPACE)
        reads_after(300)
        t = time.monotonic()
        key(RETURN)
        clicks()
        goes_on(1)
        key(RETURN)
        key(A)
        r = settled()
        took = time.monotonic() - t
        say(took >= 0.6 and r == ["+28", "-28", "press", "release", "+28", "-28", "[A]"], f"one that owes an answer from before the key is asked once more after it, {took * 1000:.0f} ms: {r}")
        types(SPACE)
        key(RETURN)
        key(A)
        ask("lock")
        r = heard()
        say(wrote(r).lower() == "a" and r[:2] == ["+28", "-28"] and r[-1] == "gone", f"the lock does not wait for it, and what was typed is the app's: {r}")
        ask("unlock")
        hc.wait_for(lambda: a("kfocus") == "kfocus main", 5)
        method(on=False)
        a("t 0 enable commit")
        heard()
        key(RETURN)
        key(A)
        now = method()
        r = settled()
        say(not now["is_app_reading"] and now["waiting"] == 0 and r == ["+28", "-28", "+30", "-30"], f"and with no method on nothing does: {r}")
        reads_after(0)

        # A slow one.
        begins({"answers_after": 240})
        t = time.monotonic()
        for _ in range(20):
            key(A)
        key(CTRL, "press")
        key(C)
        key(CTRL, "release")
        r = []
        hc.wait_for(lambda: r.extend(heard()) or "+46" in r, 8, 0.005)
        took = time.monotonic() - t
        r += settled()
        say(took < 0.6 and wrote(r).lower() == "a" * 20 and r[-4:] == ["+29", "+46", "-46", "-29"],
            f"one that takes 240 ms for each key: a shortcut behind twenty letters is there after {took * 1000:.0f} ms, and all of them before it: {r}")
        starts = begins({"answers_after": 400})
        r, seen = [], []
        for code in (A, B, C):
            key(code)
            hc.wait_for(lambda: method()["is_late"], 5, 0.01)
            hc.wait_for(lambda: not method()["is_late"], 5, 0.01)
            seen.append(method()["starts"] - starts)
        r = types(D)
        say(seen == [0, 0, 1] and r == ["a", "b", "c", "[D]"], f"the third late answer in a row ends it, and it is started again: {seen}, {r}")

        starts, r = begins({"answers_after": 100}), []
        for _ in range(3):
            key(A)
            a("d open two 200 100 aa5533")
            hc.wait_for(lambda: not method()["is_late"], 5, 0.01)
            r += heard()
            a("d close two")
            hc.wait_for(lambda: a("kfocus") == "kfocus main", 5)
            a("t 0 enable commit")
            heard()
        say(r == ["a", "gone", "here"] * 3 and method()["starts"] == starts, f"three answers in good time that a window made nobody wait for are not late: {method()['starts'] - starts} started, {r}")

        # The pointer behind a click.
        begins({"answers_after": 150})
        ask("test_motion", **inside)
        heard()
        key(A)
        ask("test_button", state="press", **inside)
        ask("test_button", state="release", **inside)
        key(B)
        ask("test_motion", x=win["x"] + 60, y=win["y"] + 60)
        r = []
        hc.wait_for(lambda: r.extend(heard()) or "release" in r, 5, 0.005)
        busy = method()
        ask("test_motion", x=win["x"] + 70, y=win["y"] + 70)
        r += settled()
        say(busy["is_busy"] and busy["waiting"] == 2 and r == ["[A]", "A", "press", "release", "[B]"] and pointer() == [win["x"] + 70, win["y"] + 70],
            f"a move behind one that still waits is the last: {pointer()}, {r}")

        # Answers that can't be used.
        for what in ("mark", "zero", "long"):
            starts = begins()
            r = types(A)
            method(how={"is_unsound": what})
            r += types(B)
            now = method()["starts"]
            r += types(C)
            say(r == ["[A]", "Ab", "[C]"] and now == starts + 1, f"an answer that can't be used ends it, and the key goes on ({what}): {[x[:20] for x in r]}, {now - starts} started")

        # The lock, with keys that wait.
        begins({"answers_after": 150})
        for code in (A, B, C):
            key(code)
        ask("lock")
        r = settled()
        say(r == ["a", "b", "c", "gone"], f"as the screen locks, what was typed for the app is there before: {r}")
        ask("unlock")
        method(on=False)
        hc.wait_for(lambda: a("kfocus") == "kfocus main", 5)
        a("t 0 enable commit")
        heard()

        # Accents: made here in the fields where the keys are written in as text.
        r = types(ACUTE, E)
        say(r == ["+40", "-40", "+18", "-18"], f"no method is on: a dead key and its letter are the app's: {r}")
        method(on=True)
        a("t 0 enable commit")
        heard()
        r = types(A, ACUTE, E, COMPOSE, O, C, E)
        say(r == ["[A]", "A", "\u00e9", "\u00a9", "[E]"], f"one is on: an accent is text, after the word, and so is what Compose makes: {r}")
        r = types(ACUTE, BACKSPACE, B)
        say(r == ["[EB]"], f"Backspace after a dead key takes back the dead key alone: {r}")
        types(SPACE, ACUTE)
        key(CTRL, "press")
        key(C)
        key(CTRL, "release")
        heard()
        r = types(E)
        say(r == ["[E]"], f"a shortcut ends a sequence: {r}")
        types(SPACE)
        key(ACUTE, "press")
        time.sleep(0.75)  # past the keyboard's delay: it would come again
        key(ACUTE, "release")
        r = types(E)
        say(r == ["\u00e9"], f"a dead key that is held is one: {r}")
        key(ACUTE)
        key(ACUTE, "press")
        time.sleep(0.75)
        key(ACUTE, "release")
        r = types(E)
        say(r == ["\u00b4", "[E]"], f"so is one that is held and ends a sequence: {r}")
        types(SPACE)
        r = types(ACUTE, T, B)
        say(r == ["t\u0301", "[B]"], f"a letter that no sequence has keeps the accent, as a character of its own: {ascii(r)}")
        types(SPACE)
        r = types(ACUTE, GRAVE, E, B)
        say(r == ["\u00e8\u0301", "[B]"], f"a dead key after a dead key goes on with it, and is no key of the app's: {ascii(r)}")
        types(SPACE)
        key(SHIFT, "press")
        key(CIRCUMFLEX)
        key(GRAVE)
        key(SHIFT, "release")
        r = types(E, B)
        say([x for x in r if x[1:] != "42"] == ["\u1ec5", "[B]"], f"two of them are one character in either order: {ascii(r)}")
        types(SPACE)
        r = types(ACUTE, GRAVE, ACUTE, GRAVE, ACUTE, GRAVE, T)
        say(r == ["t\u0300\u0301\u0300\u0301"], f"of six the last four count: {ascii(r)}")
        r = types(ACUTE, ONE, B)
        say(r == ["1", "[B]"], f"a character that is no letter comes alone: {ascii(r)}")
        types(SPACE)
        r = types(ACUTE, ESCAPE)
        r += types(ESCAPE, E)
        say(r == ["+1", "-1", "[E]"], f"Escape ends a sequence and is no key of the app's, nor is its release; the next one is: {r}")
        types(SPACE, ACUTE, GRAVE)
        a("d open two 200 100 aa5533")
        a("t 0 enable commit")
        r = types(E, ACUTE, E)
        a("d close two")
        hc.wait_for(lambda: a("kfocus") == "kfocus main", 5)
        a("t 0 enable commit")
        heard()
        types(ACUTE, GRAVE)
        ask("lock")
        ask("unlock")
        hc.wait_for(lambda: a("kfocus") == "kfocus main", 5)
        a("t 0 enable commit")
        r += types(E, ACUTE, E)
        say(r == ["gone", "here", "[E]", "E", "\u00e9"] * 2, f"another window and the lock end one of two dead keys, and nothing of it is left: {ascii(r)}")
        starts = begins("is_silent")
        key(A)
        hc.wait_for(lambda: method()["is_late"], 5, 0.01)
        key(ACUTE)
        hc.wait_for(lambda: method()["starts"] == starts + 1, 5, 0.02)
        r = types(E)
        say(r == ["a", "\u00e9"], f"a method that ends in the middle of a sequence takes nothing from it: {r}")
        begins("is_silent")
        t = time.monotonic()
        key(A)
        a("d open two 200 100 aa5533")
        a("t 0 enable commit")
        key(ACUTE)
        waits = time.monotonic() - t
        time.sleep(0.35)  # past the time for an answer
        r = types(E)
        say(waits < 0.25 and r == ["a", "gone", "here", "\u00e9"], f"nor does the end of the time for an answer, for a sequence begun after {waits * 1000:.0f} ms: {r}")
        a("d close two")
        hc.wait_for(lambda: a("kfocus") == "kfocus main", 5)
        method(on=True)
        a(f"t 0 enable kind=0,{PASSWORD} commit")
        heard()
        r = types(ACUTE, E)
        say(r == ["+40", "-40", "+18", "-18"], f"in a password's field they are the app's: {r}")

        # GTK 4 leaves them to us.
        method(on=False)
        g = app_with("libgtk-4.so.1")
        g("toplevel 300 200 aa5533")
        g("t new 1")
        g("t 0 enable commit")
        heard(g)
        r = types(E, ACUTE, E, RETURN, app=g)
        say(r == ["e", "\u00e9", "+28", "-28"], f"a GTK 4 app has its accents from here with no method on, and its letters as text: {r}")
        r = types(ACUTE, T, ACUTE, GRAVE, E, ACUTE, ESCAPE, E, app=g)
        say(r == ["t\u0301", "\u00e8\u0301", "e"], f"and those that no sequence has, as it writes them itself: {ascii(r)}")
        reads_after(300, g)
        key(RETURN)
        key(E)
        now = method()
        r = settled(g)
        method(added=False)
        key(RETURN)
        key(E)
        none = method()
        r += settled(g)
        method(added=True)
        reads_after(700, g)
        heard()
        key(RETURN)
        is_waiting, t = method()["is_app_reading"], time.monotonic()
        ask("test_focus", id=win["id"])
        key(D)
        other = []
        hc.wait_for(lambda: other.extend(heard()) or "-32" in other, 3, 0.005)
        took = time.monotonic() - t
        say(is_waiting and took < 0.4 and other[-2:] == ["+32", "-32"], f"another window that has the keyboard by then does not wait for it, {took * 1000:.0f} ms: {other}")
        [back] = [w["id"] for w in hc.ask(ctl, {"cmd": "windows"})["windows"] if w["id"] != win["id"]]
        ask("test_focus", id=back)
        reads_after(0, g)
        g("t 0 enable commit")
        heard(g)
        say(now["is_app_reading"] and not none["is_app_reading"] and r == ["+28", "-28", "e"] * 2, f"there a letter after a Return waits with no method on too, but not once the person has none: {r}")
        key(ACUTE)
        method(on=True)
        r = types(E, E, app=g)
        method(on=False)
        r += types(ACUTE, E, app=g)
        say(r == ["\u00e9", "[E]", "E", "\u00e9"], f"its field and a sequence go on through a method that is turned on or off: {r}")
        g(f"t 0 enable kind=0,{PASSWORD} commit")
        heard(g)
        r = types(E, ACUTE, E, app=g)
        method(on=True)
        before = method()["asked"]
        r += types(E, ACUTE, E, app=g)
        say(r == ["e", "\u00e9"] * 2 and method()["asked"] == before, f"in its password's field too, where a method that is on is not asked: {r}")
        g.close()
        method(on=False)
        g = app_with("libgtk-4.so.1", "libxul.so")
        g("toplevel 300 200 aa5533")
        g("t new 1")
        g("t 0 enable commit")
        heard(g)
        r = types(ACUTE, E, app=g)
        say(r == ["+40", "-40", "+18", "-18"], f"a browser that has GTK 4 for its dialogs makes its own: {r}")
        g.close()
        say(comp.poll() is None, "the compositor has run through all of it")
    finally:
        a.close()
        hc.stop(comp, log)

    # The key that locks waits its turn too, and what is typed after it is the password.
    with hc.lock_with(renderer, target, rt, "wayland-typing-lock", "right") as c:
        hc.told_to(c.ctl, {"cmd": "test_typing", "added": True})
        w = app_with("libgdk-3.so.0", cenv=c.cenv)
        w("toplevel 300 200 3355aa")
        ready = hc.wait_for(c.can_lock, 5) and hc.wait_for(lambda: w("kfocus") == "kfocus main", 5)
        assert ready, "the window has no keyboard, or the screen can't be locked"
        w("t new 1")
        hc.told_to(c.ctl, {"cmd": "test_typing", "on": True, "how": {"answers_after": 240}})
        w("t 0 enable commit")
        heard(w)
        t = time.monotonic()
        c.type("a" * 20)
        hc.press(c.ctl, hc.KEYS["q"], held=(hc.CONTROL, hc.SUPER))
        c.type("xyz")
        is_locked = hc.wait_for(lambda: c.stage() != "open", 8, 0.005)
        took, r = time.monotonic() - t, heard(w)
        say(is_locked and took < 0.6 and wrote(r).lower() == "a" * 20 and r[-1] == "gone" and c.shows((3, None)),
            f"with twenty letters before the key that locks and three behind it, the app has the twenty and the password three: after {took * 1000:.0f} ms, {r}, {c.seen()}")
        w.close()

    # A layout that comes after the American one in its keymap (T2376): the method is given its letters.
    with hc.lock_with(renderer, target, rt, "wayland-typing-ru", "right", {"XKB_DEFAULT_LAYOUT": "ru"}) as c:
        hc.told_to(c.ctl, {"cmd": "test_typing", "added": True})
        w = app_with("libgdk-3.so.0", cenv=c.cenv)
        w("toplevel 300 200 3355aa")
        assert hc.wait_for(lambda: w("kfocus") == "kfocus main", 5), "the window has no keyboard"
        w("t new 1")
        hc.told_to(c.ctl, {"cmd": "test_typing", "on": True})
        w("t 0 enable commit")
        heard(w)
        hc.press(c.ctl, A)
        hc.wait_for(lambda: not hc.ask(c.ctl, {"cmd": "test_typing"})["is_busy"], 5, 0.005)
        r = heard(w)
        say(r == ["\u0444"], f"with a Russian layout the method is given the Russian letter: {r}")
        w.close()
