"""Copy, then switch at once: the app that was left may still copy, once and briefly (T2208)."""
import os
import time

SECONDS = (19, 19)  # pixman and gles on a hosted runner, as the check prints them

ESC, TAB, C, V, META = 1, 15, 46, 47, 125


def step(hc, renderer, target, work):
    say = lambda ok, what: hc.check(ok, f"{renderer}: switcher, copy: {what}")
    rt = os.path.join(work, f"{renderer}-switcher-copy")
    os.mkdir(rt, 0o700)
    comp, ctl, cenv, log = hc.start(renderer, target, rt, "wayland-switcher-copy", {"ROUGE_COMPOSITOR_TEST_INPUT": "1"})
    apps = {}
    try:
        key = lambda code, state=None: hc.ask(ctl, dict({"cmd": "test_key", "code": code}, **({"state": state} if state else {})))
        on = lambda: next((w["app_id"] for w in hc.ask(ctl, {"cmd": "windows"})["windows"] if w["focused"]), None)

        def switch():
            key(META, "press")
            key(TAB)
            key(META, "release")

        for name in "abc":
            apps[name] = hc.Probe(target, cenv)
            apps[name](f"toplevel 300 200 3355aa app={name}")
            apps[name]("clipboard")
            time.sleep(0.3)

        def turn():
            """The one with the keyboard, the one a tap goes to, and another."""
            here = on()
            switch()
            there = on()
            switch()
            time.sleep(1.2)
            return apps[here], apps[there], next(p for n, p in apps.items() if n not in (here, there))

        def pasted(p):
            """What a paste in the app that has the keyboard gives."""
            key(V)
            p("paste")
            time.sleep(0.2)
            return p("pasted")

        def set_to(p, words):
            p(f"copy-own {words}")

        for how in ("a tap", "held"):
            old, new, other = turn()
            key(C)
            if how == "held":
                key(META, "press")
                key(TAB)
                time.sleep(0.3)
                set_to(other, "somebody else")
                set_to(old, f"late, {how}")
                key(META, "release")
            else:
                switch()
                time.sleep(0.3)
                set_to(other, "somebody else")
                set_to(old, f"late, {how}")
            set_to(old, "again")
            got = pasted(new)
            say(got == f"text late, {how}", f"{how}: the app left copies once after the key, and no third app before it: {got}")

        old, new, other = turn()
        key(C)
        switch()
        key(META, "press")
        key(TAB)
        key(TAB)
        key(META, "release")
        set_to(old, "after two switches")
        got = pasted(other)
        say(got == "text after two switches", f"a second switch with no press between takes nothing away: {got}")

        old, new, other = turn()
        key(META, "press")
        key(TAB)
        key(TAB)
        key(META, "release")
        key(C)
        set_to(other, "from elsewhere")
        time.sleep(1.2)
        switch()
        key(C)
        key(META, "press")
        key(TAB)
        key(ESC)
        key(META, "release")
        got = pasted(old)
        say(got == "text from elsewhere", f"after Escape the app is offered what is copied again: {got}")

        old, new, other = turn()
        key(C)
        switch()
        time.sleep(1.3)
        key(C)
        set_to(new, "at once")
        got = pasted(new)
        say(got == "text at once", f"after the second, the app with the keyboard copies as ever: {got}")

        old, new, other = turn()
        set_to(old, "before")
        key(C)
        switch()
        got = pasted(new)
        set_to(old, "after the paste")
        got = got, pasted(new)
        say(got == ("text before",) * 2, f"a press in the app it went to ends it: {got}")

        old, new, other = turn()
        key(C)
        set_to(old, "kept")
        key(C)
        switch()
        time.sleep(1.3)
        set_to(old, "too late")
        got = pasted(new)
        say(got == "text kept", f"and so does a second: {got}")

        old, new, other = turn()
        key(C)
        set_to(old, "still")
        time.sleep(1.2)
        switch()
        time.sleep(0.2)
        set_to(old, "not pressed of late")
        got = pasted(new)
        say(got == "text still", f"an app that was not just pressed keeps nothing: {got}")
        # (Last: a fourth app, which has made no data device yet.)
        apps["d"] = hc.Probe(target, cenv)
        apps["d"]("toplevel 300 200 aa5533 app=d")
        time.sleep(0.3)
        key(C)
        key(META, "press")
        key(TAB)
        apps["d"]("clipboard")
        got = apps["d"]("offers")
        key(META, "release")
        say(got.startswith("offers 0 "), f"a data device made while an app is chosen is offered nothing: {got}")
    finally:
        for p in apps.values():
            p.close()
        hc.stop(comp, log)
