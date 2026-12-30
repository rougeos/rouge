"""The list of the words that pinyin offers (T1922, piece 4; src/word_list.rs), with a test client as the piece that
draws it and a program in fcitx5's place (test/engine-stand-in.py): what the piece is told and that nobody else
is, when the list is seen, where it stands, and the pointer."""
import importlib.util
import json
import os
import shutil
import signal
import socket
import time

SECONDS = (7, 7)

ONE, TWO, N, I, DOWN, ESCAPE = 2, 3, 49, 23, 108, 1
NS = "org.rouge.Shell.words"
GREEN = (0, 255, 0)
PASSWORD = "kind=0,8"
GAP, GAP_AT_THE_BOTTOM = 4, 24


def step(hc, renderer, target, work):
    say = lambda ok, what: hc.check(ok, f"{renderer}: word list: {what}")
    rt = os.path.join(work, f"{renderer}-word-list")
    beside = os.path.join(rt, "stand-in")
    for folder in (rt, beside):
        os.mkdir(folder, 0o700)
    program = os.path.join(beside, "bwrap")
    shutil.copy(os.path.join(os.path.dirname(os.path.dirname(os.path.abspath(__file__))), "engine-stand-in.py"), program)
    os.chmod(program, 0o700)
    with open(os.path.join(beside, "how"), "w") as f:
        json.dump({"start": "at once", "keys": "answers"}, f)
    probe, sock = os.path.abspath(os.path.join(target, "examples", "probe-client")), os.path.join(rt, "words.sock")
    listener = socket.socket(socket.AF_UNIX, socket.SOCK_STREAM)
    listener.bind(sock)
    listener.listen(1)
    # The list in a folder of its own: that of the person who runs this is read while the step runs, and would take its
    # place.
    config = os.path.join(rt, "config")
    os.mkdir(config, 0o700)
    with open(os.path.join(config, "keyboard.json"), "w") as f:
        json.dump({"methods": [{"typing": "pinyin"}]}, f)
    env = {"ROUGE_COMPOSITOR_TEST_INPUT": "1", "ROUGE_COMPOSITOR_TEST_ENGINE": program, "ROUGE_SHORTCUT_KEY_FOLDER": config,
           "XDG_DATA_HOME": os.path.join(rt, "data")}
    with hc.lock_draws(renderer, target, rt, "wayland-word-list", "right", env, pieces={"words": f"command = {probe} --connect {sock}\nfeed = yes\nwords = {NS}\n"}) as (c, born):
        ctl, other = c.ctl, c.menu
        piece = hc.ShellProbe(listener)

        def ask(cmd, **q):
            r = hc.ask(ctl, {"cmd": cmd, **q})
            assert r.get("ok"), (cmd, q, r)
            return r

        method = lambda **q: ask("test_typing", **q)
        report = lambda: ask("word_list")["word_list"]
        shown = lambda: report()["shown"]
        until = lambda what: bool(hc.wait_for(what, 2, 0.01))

        def types(*codes):
            for code in codes:
                ask("test_key", code=code)
            hc.wait_for(lambda: not method()["is_busy"], 5, 0.005)

        def written():
            """The last text that the app was given, finished or in brackets, as many as there were."""
            row = [what.split(":") for what in json.loads(a("t heard"))]
            return [part[2] if part[1] == "finished" else f"[{part[2]}]" for part in row if part[0] == "0" and part[1] in ("finished", "unfinished") and part[2]]

        def told():
            """The newest that the piece was told, once it has been told of what is there now."""
            now = report()
            lines = []

            def is_new():
                lines[:] = [json.loads(l) for l in json.loads(piece("feed"))["lines"]]
                said = [l["words"] for l in lines if "words" in l]
                return bool(said) and (said[-1] or {}).get("n") == (now["number"] if now["has_words"] else None)

            hc.wait_for(is_new, 2, 0.01)
            return [l["words"] for l in lines if "words" in l][-1]

        def says(**line):
            piece("feed-write " + (json.dumps(line, separators=(",", ":")) + "\n").encode().hex())
            time.sleep(0.05)

        def draws():
            says(words="drawn", n=told()["n"])
            return until(shown)

        def makes(w, h):
            piece(f"layer {NS} overlay {w} {h} 00ff00 keyboard=exclusive")
            until(lambda: report()["surface"])

        def color(x, y):
            _, _, rows = hc.png_rgba(ask("picture")["png"])
            return hc.pixel(rows, x, y)

        def click(x, y):
            for state in ("press", "release"):
                ask("test_button", x=x, y=y, state=state)
            time.sleep(0.05)

        def field(caret):
            # (A caret counts with the window's next picture.)
            a(f"t 0 enable {'caret=' + ','.join(map(str, caret)) + ' ' if caret else ''}commit picture")

        path = os.path.join(rt, "libgdk-3.so.0")
        with open(path, "wb") as f:
            f.write(b"x" * 4096)
        assert until(lambda: method()["added"]), "the list is not taken"
        a = hc.Probe(target, dict(c.cenv, PROBE_MAPS=path))
        a("toplevel 300 200 3355aa")
        a("t new 1")
        method(on=True, method="pinyin")
        hc.wait_for(lambda: method()["is_ready"], 5, 0.005)
        field((40, 50, 2, 16))
        window = next(w for w in ask("windows")["windows"] if w["focused"])
        left, top = window["x"], window["y"]
        written()

        say(told() is None and report()["number"] == 0, f"with nothing typed it is told of no words: {told()}")
        types(N)
        first = told()
        say(first == {"n": 1, "rows": [f"N{n}" for n in range(1, 10)], "marked": 0, "before": False, "after": True}, f"it is told a page of words, which is marked and whether there are more: {first}")
        lines = json.loads(other("feed"))["lines"]
        say(lines and not any("words" in l or "N1" in l for l in lines), f"and no other piece is: {len(lines)} lines")

        makes(200, 120)
        time.sleep(0.1)
        off = piece("output-told")
        say(not shown(), f"with a surface and nothing said drawn it is not seen: {report()}")
        seen, at = draws(), report()["at"]
        on = piece("output-told")
        say(seen and at == [left + 40, top + 50 + 16 + GAP], f"said drawn it is seen, under the caret: {at}, the window at {left}, {top}")
        x, y = at
        say(until(lambda: color(x + 100, y + 60) == GREEN) and color(x + 100, y - 2) != GREEN and color(x - 2, y + 60) != GREEN, "and there is its picture")
        types(I)
        say(piece("kfocus") == "kfocus none" and written() == ["[n]", "[ni]"], f"the keyboard stays with the app: {piece('kfocus')}")

        # The caret walks with the letters, and goes to another line.
        draws()
        field_ = lambda caret: (a(f"t 0 caret={','.join(map(str, caret))} commit picture"), time.sleep(0.05), report()["at"])[-1]
        same, next_line = field_((70, 48, 2, 20)), field_((10, 80, 2, 16))
        say(same == [left + 40, top + 48 + 20 + GAP] and next_line == [left + 10, top + 80 + 16 + GAP], f"it stays where the word began, and goes with the word to the next line: {same}, {next_line}")

        # What takes the pointer is the list, and the rest of the surface its shadow.
        field_((40, 50, 2, 16))
        whole = report()["at"]
        piece(f"layer-input {NS} 10 6 180 100")
        time.sleep(0.05)
        inner = report()["at"]
        say(whole == inner and until(lambda: color(inner[0] - 8, inner[1] + 40) == GREEN), f"with a shadow around it the list itself stands there: {whole}, {inner}")

        # A press on a word.
        now, (x, y) = told(), report()["at"]
        says(words="choose", n=now["n"], at=1)
        say(written() == [] and shown(), "a choice with no press on the list is not taken")
        buttons = a("pointer").split()[3]
        click(x + 100, y + 60)
        say(shown() and written() == [], f"a press on it ends neither the word nor the list: {report()}")
        types(DOWN)
        written()
        says(words="choose", n=now["n"], at=1)
        say(written() == [], "a word of an older list is not taken")
        says(words="choose", n=told()["n"], at=1)
        until(lambda: not shown())
        r = written()
        say(r == ["NI2"] and not shown() and told() is None and a("pointer").split()[3] == buttons, f"the word that was pressed on is written, and the list goes: {r}")
        piece(f"layer-commit {NS} damage")
        r = off, on, piece("output-told")
        # (It may have gone and come again between two words.)
        say(r[:2] == ("enter 1 leave 1", "enter 2 leave 1") and len(set(r[2].split()[1::2])) == 1, f"it is told that it is on the screen while it is seen, and not before or after: {r} (T2524)")
        says(words="choose", n=now["n"] + 1, at=0)
        say(written() == [], "and once")

        # A piece that is late with the next picture.
        field((40, 50, 2, 16))
        types(N)
        draws()
        n = report()["shows"]
        types(I)
        at_once = shown()
        t = time.monotonic()
        gone = until(lambda: not shown())
        took = time.monotonic() - t
        say(at_once and gone and took < 0.4, f"an old list goes after a while: after {took * 1000:.0f} ms")
        say(draws() and report()["shows"] == n + 1, "and is there again once it is drawn")

        # It goes while a frame callback that it asked for on the screen still waits: the callback comes all the same
        # (T2553). A program that waits for it would draw neither the empty list nor the next one.
        main = ask("scale")["outputs"][0]["name"]
        ask("test_screen_set", output=main, refresh=10)
        done = lambda: int(piece("layer-first 20 999999 0").split()[1])
        for _ in range(10):
            types(ESCAPE)
            types(N)
            draws()
            want = done() + 2
            # (The first may be answered at once; the second waits for the next refresh.)
            piece(f"layer-commit {NS} damage")
            piece(f"layer-commit {NS} damage")
            waits = done() < want
            types(ESCAPE)
            if waits:
                break
        piece(f"layer-first 2000 {want} 0")
        came = done()
        say(waits and not shown() and came >= want, f"a callback asked for on the screen comes after the list has gone: waited {waits}, {came} of {want}")
        ask("test_screen_set", output=main, refresh=60)
        types(N)
        draws()
        types(I)
        written()
        click(left + 5, top + 5)
        r = written()
        say(r == ["ni"] and not shown() and told() is None, f"a press beside it finishes the word as it is shown: {r}")

        # An app that does not say where its caret is, and then does.
        field(None)
        types(N)
        unsaid = told()
        draws()
        at = report()["at"]
        say(unsaid.get("text") == "n" and at == [left + (300 - 180) // 2, top + 200 - 100 - GAP_AT_THE_BOTTOM], f"with no caret it is told what is unfinished, and stands at the bottom of the window: {unsaid.get('text')}, {at}")
        a("t 0 caret=40,50,2,16 commit picture")
        said = until(lambda: "text" not in (told() or {}))
        draws()
        say(said and report()["at"] == [left + 40, top + 50 + 16 + GAP], f"and by the caret once the app says it: {report()['at']}")

        # No room under the caret: it is as high as the window's lower half and the desktop below.
        types(ESCAPE)
        piece(f"layer-destroy {NS}")
        makes(200, 300)
        field((40, 150, 2, 16))
        types(N)
        draws()
        r = report()
        say(r["above"] and r["at"] == [left + 40, top + 150 - GAP - 300], f"with no room below it stands above: {r['at']}")
        types(ESCAPE)

        # Its process ends in the middle of a word.
        field((40, 50, 2, 16))
        types(N)
        draws()
        written()
        os.kill(int(piece("pid").split()[1]), signal.SIGKILL)
        gone = until(lambda: not shown())
        piece = hc.ShellProbe(listener)
        makes(200, 120)
        time.sleep(0.1)
        say(gone and not shown(), f"its end takes the list alone, and the next one's is not seen before it is said drawn: {report()}")
        types(I)
        again = json.loads(piece("feed"))["lines"]
        words = [l["words"] for l in map(json.loads, again) if "words" in l]
        types(TWO)
        r = written()
        say(words and words[-1]["rows"][0] == "NI1" and r == ["[ni]", "NI2"], f"and it is told of the words that are there: {r}, {len(words)}")

        # A field that becomes a password's with the word still unfinished, and one that is.
        field((40, 50, 2, 16))
        types(N)
        there = draws()
        a(f"t 0 {PASSWORD} commit")
        gone = until(lambda: not shown())
        say(there and gone and told() is None, f"it goes as the field becomes a password's: {report()}")
        n = len(json.loads(piece("feed"))["lines"])
        types(N, I)
        time.sleep(0.05)
        said = [json.loads(l).get("words") for l in json.loads(piece("feed"))["lines"][n:]]
        say(not any(said) and not shown(), f"and nothing of a password comes there: {said}")

        # A question whether it is them stands beside the word, without the keys: what is composed is the app's still.
        a("t 0 kind=0,0 commit")
        field((40, 50, 2, 16))
        here = os.path.dirname(os.path.abspath(__file__))
        spec = importlib.util.spec_from_file_location("it_is_you", os.path.join(here, "it_is_you.py"))
        asking = importlib.util.module_from_spec(spec)
        spec.loader.exec_module(asking)
        q = asking.Question(hc, c, born, say)
        q.service()
        q.program()
        with open(asking.LINES, encoding="utf-8") as f:
            line = next(l["to_compositor"] for l in map(json.loads, f) if l.get("name") == "ask-unlock")
        n = q.stands({**line, "app": "com.example.Stranger"})
        types(N)
        offered = (told() or {}).get("rows", [])
        is_seen = bool(offered) and draws()
        # (On the screen too, dimmed with all behind the question, and not only by the compositor's own word.)
        x, y = report()["at"]
        on_screen = hc.wait_for(lambda: hc.close(color(x + 100, y + 60), tuple(round(v * 0.7) for v in GREEN), 3), 2)
        say(is_seen and on_screen and not q.state("keys"), f"beside a question without the keys the words are offered and shown: {offered[:2]}, {report()}, {color(x + 100, y + 60)}")
        types(ESCAPE)
        q.ends(n, "time")
        assert q.is_gone(), f"the question stands: {q.told()}"
        written()

        # The screen locks in the middle of a word.
        a("t 0 kind=0,0 commit")
        field((40, 50, 2, 16))
        types(N)
        there, (x, y) = draws(), report()["at"]
        written()
        n = len(json.loads(piece("feed"))["lines"])
        ask("lock")
        locked = until(lambda: c.stage() != "open")
        until(lambda: not shown())
        says(words="drawn", n=report()["number"])
        said = [json.loads(l).get("words") for l in json.loads(piece("feed"))["lines"][n:]]
        r = written()
        say(there and locked and not shown() and not any(said) and color(x + 100, y + 60) != GREEN and r == ["n"], f"it is never on the locked screen, and the word is finished: {c.stage()}, {r}, {said}")
        a.close()
        text = c.logged()
        say("NI1" not in text and "N1" not in text, "the log has none of the words")
