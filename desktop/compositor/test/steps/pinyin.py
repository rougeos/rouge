"""Pinyin, which has words to choose from (T1922, piece 4; src/typing.rs, `Words`), with a program in fcitx5's
place that has a list of its own making (test/engine-stand-in.py): the list is of the key that was answered last
and goes with its word, two keys go nowhere at its ends, a switch between two of fcitx5's methods starts nothing,
and what it learned is written down. fcitx5's own words are another check's (test/engine-limits-check.py)."""
import json
import os
import shutil
import signal
import time

SECONDS = (3, 3)  # pixman and gles on a hosted runner, as the check prints them

ESCAPE, ONE, TWO, EQUAL, I, BRACKET, CTRL, A, X, C, N, SPACE, UP, DOWN = 1, 2, 3, 13, 23, 26, 29, 30, 45, 46, 49, 57, 103, 108


def step(hc, renderer, target, work):
    rt = os.path.join(work, f"{renderer}-pinyin")
    beside = os.path.join(rt, "stand-in")
    os.makedirs(beside, 0o700)
    os.chmod(rt, 0o700)
    program = os.path.join(beside, "bwrap")
    shutil.copy(os.path.join(os.path.dirname(os.path.dirname(os.path.abspath(__file__))), "engine-stand-in.py"), program)
    os.chmod(program, 0o700)
    with open(os.path.join(beside, "how"), "w") as f:
        json.dump({"start": "at once", "keys": "answers"}, f)
    say = lambda ok, what: hc.check(ok, f"{renderer}: pinyin: {what}")
    # The list in a folder of its own: that of the person who runs this is read while the step runs, and would take its
    # place.
    config = os.path.join(rt, "config")
    os.mkdir(config, 0o700)
    with open(os.path.join(config, "keyboard.json"), "w") as f:
        json.dump({"methods": [{"typing": "korean"}, {"typing": "pinyin"}]}, f)
    env = {"ROUGE_COMPOSITOR_TEST_INPUT": "1", "ROUGE_COMPOSITOR_TEST_ENGINE": program, "ROUGE_SHORTCUT_KEY_FOLDER": config,
           "XDG_DATA_HOME": os.path.join(rt, "data")}
    comp, ctl, cenv, log = hc.start(renderer, target, rt, "wayland-pinyin", env)
    a = None

    def ask(cmd, **q):
        r = hc.ask(ctl, {"cmd": cmd, **q})
        assert r.get("ok"), (cmd, q, r)
        return r

    method = lambda **q: ask("test_typing", **q)
    key = lambda code, *state: ask("test_key", code=code, **({"state": state[0]} if state else {}))

    def lines(file):
        path = os.path.join(beside, file)
        if not os.path.exists(path):
            return []
        with open(path) as f:
            return [json.loads(row) for row in f]

    heard = lambda: [row[0] for row in lines("heard")]

    def told():
        """What was written in the app: finished text, and what is unfinished in brackets."""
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
        return told()

    def switches(times):
        """Control-Space, first to the one before and then on through the list."""
        key(CTRL, "press")
        for _ in range(times):
            key(SPACE)
        key(CTRL, "release")
        hc.wait_for(lambda: method()["is_ready"], 5, 0.005)
        a("t 0 enable commit")
        return method()["method"]

    def words():
        """The first word, how many, the marked one, and whether there are pages before and after."""
        w = method()["words"]
        return (w["rows"][:1], len(w["rows"]), w["marked"], w["before"], w["after"])

    none = ([], 0, None, False, False)
    try:
        path = os.path.join(rt, "libgdk-3.so.0")
        with open(path, "wb") as f:
            f.write(b"x" * 4096)
        method(saves_ms=400)
        assert hc.wait_for(lambda: method()["added"], 5, 0.01), "the list is not taken"
        a = hc.Probe(target, dict(cenv, PROBE_MAPS=path))
        a("toplevel 300 200 3355aa")
        a("t new 1")
        on = switches(2)
        told()

        r = types(N)
        first = words()
        r += types(I)
        say(on == "pinyin" and r == ["[n]", "[ni]"] and first == (["N1"], 9, 0, False, True) and words() == (["NI1"], 9, 0, False, True), f"each key has its words, a page of them: {r}, {first}, {words()}")
        asked = len(heard())
        r, top = types(UP), words()
        say(r == [] and top == (["NI1"], 9, 0, False, True) and len(heard()) == asked, f"Up at the first of all goes nowhere, and not to the last page: {top}")
        r, down = types(DOWN), words()
        r += types(UP) + types(EQUAL)
        page = words()
        say(set(r) == {"[ni]"} and down[2] == 1 and page == (["NI10"], 9, 0, True, True), f"the arrows mark, and a key turns the page: {down}, {page}, {r}")
        r = types(UP)
        say(words() == (["NI1"], 9, 8, False, True), f"Up at the first of a later page goes on to the one before: {words()}")
        r = types(TWO)
        say(r == ["NI2"] and words() == none, f"a number takes its word, and the list goes with it: {r}, {words()}")
        r = types(N, I, DOWN, SPACE)
        say(r[-1] == "NI2" and words() == none, f"Space takes the marked one: {r}")
        r = types(N, ESCAPE)
        say(r == ["[n]", "[]"] and words() == none, f"Escape drops the word: {r}")
        types(N, I)
        key(CTRL, "press")
        key(X)
        key(CTRL, "release")
        r = [part for part in types() if part[0] not in "+-"]
        say(r == ["ni"] and words() == none, f"a shortcut finishes it as it is shown, and the list goes: {r}, {words()}")

        r = types(BRACKET)
        rest = types(N, ONE)
        say(r == ["\u3010"] and rest == ["[n]", "N1"] and words() == none, f"a sign with more than one form is written at once, and once: {r}, {rest}")

        asked = heard().count("ProcessKeyEventBatch")
        r = types(*[A] * 53)
        now = heard().count("ProcessKeyEventBatch") - asked
        one = types(ONE)
        say(r[-1] == "[" + "a" * 50 + "]" and len(r) == now == 50 and one == ["A" * 50 + "1"], f"a word has 50 letters at the most, and is chosen as any: {now} asked about, {len(r[-1]) - 2} shown, then {one[0][-3:]}")

        # To the other one, by way of the layout alone, and back, in the middle of a word.
        starts, before = method()["starts"], len(heard())
        types(N, I)
        on = switches(2)
        r = told()
        r += types(A)
        back = switches(1)
        r += told()
        r = [part for part in r + types(N) if part[0] not in "+-"]
        said = [row for row in lines("heard")[before:] if row[0] in ("Reset", "SetCurrentIM")]
        say((on, back) == ("korean", "pinyin") and r == ["ni", "[A]", "A", "[n]"] and method()["starts"] == starts, f"a switch between two methods finishes the word and starts nothing: {r}, {method()['starts'] - starts} starts")
        # (`switches` makes a new field, so the key after it is of a new word too.)
        say([row[1] if row[0] == "SetCurrentIM" else row[0] for row in said] == ["Reset", "hangul", "Reset", "Reset", "pinyin", "Reset"], f"and it hears of the word's end first: {[row[:-1] for row in said]}")
        types(ESCAPE)

        # What it learned.
        time.sleep(0.5)
        before = heard().count("Save")
        types(N, ONE, N, TWO)
        early = heard().count("Save") - before
        hc.wait_for(lambda: heard().count("Save") > before, 2, 0.01)
        time.sleep(0.5)
        late = heard().count("Save") - before
        say((early, late) == (0, 1), f"what it learned is written down a while after a word, once for all of them: {early}, then {late}")
        pid = lines("starts")[-1]["pid"]

        def is_over():
            try:
                with open(f"/proc/{pid}/stat") as f:
                    return f.read().rsplit(")", 1)[1].split()[0] == "Z"
            except OSError:
                return True

        gone = lambda: hc.wait_for(is_over, 3, 0.005)
        t = time.monotonic()
        method(list=[])
        is_gone = gone()
        say(is_gone and pid in lines("ended") and time.monotonic() - t < 0.5, f"with no method in the list it ends by itself, so that it can write it down: after {(time.monotonic() - t) * 1000:.0f} ms, {lines('ended')}")
        method(list=["pinyin"])
        hc.wait_for(lambda: method()["is_ready"], 5, 0.005)
        pid = lines("starts")[-1]["pid"]
        os.kill(pid, signal.SIGSTOP)
        t = time.monotonic()
        method(list=[])
        slow = time.monotonic() - t
        is_gone = gone()
        took = time.monotonic() - t
        say(is_gone and 0.9 < took < 2 and slow < 0.1, f"one that does not is ended after {took:.1f} s, and nothing waits for it: {slow * 1000:.0f} ms")
    finally:
        if a is not None:
            a.close()
        hc.stop(comp, log)
