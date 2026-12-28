"""A trial, never lands (T1922, piece 2b): read by apps.py. What comes after a Return, in real apps, with the wait as it is built, and its early ends."""


def after(name):
    def says(what, **more): print(f"AFTER {name} | {what} | " + json.dumps(more, ensure_ascii=False), flush=True)
    middle = lambda v: round(sorted(v)[len(v) // 2], 2) if v else None
    most = lambda v: round(max(v), 2) if v else None
    app = App(name)
    its, engine = os.getpgid(app.p.pid), lambda: app.ask(cmd="test_typing")
    def types(keys, gap):
        for k in keys:
            app.key(KEYS[k])
            if gap: time.sleep(gap)
        app.until(lambda: not engine()["is_busy"])
    def rounds(what, keys, want, gap, stop=0):
        wrong = []
        for _ in range(8):
            app.clear()
            if stop:
                os.killpg(its, signal.SIGSTOP)
                threading.Timer(stop, os.killpg, (its, signal.SIGCONT)).start()
            types(keys, gap)
            got = app.settle(0.8 if stop else 0.4)["text"]
            if got != want: wrong.append(got)
        says(what, wrong=len(wrong), first=wrong[:1])
    try:
        app.ask(cmd="test_typing", on=True, method="korean")
        app.until(lambda: engine()["is_ready"], 6)
        app.until(app.field)
        keys, want = "gksrmf cu\nqhsek\nrmflrh\n", "\ud55c\uae00 \uccd0\n\ubcf8\ub2e4\n\uadf8\ub9ac\uace0\n"
        for gap in (0.04, 0.005, 0): rounds(f"three lines, {gap * 1000:.0f} ms apart", keys, want, gap)
        for stop in (0.2, 0.44, 0.9): rounds(f"three lines, 40 ms apart, the app standing still for {stop} s", keys[7:], want[3:], 0.04, stop)
        for gap in (0.04, 0):
            took = []
            for _ in range(30):
                app.clear()
                app.key(KEYS["\n"])
                time.sleep(gap)
                t = time.monotonic()
                app.key(KEYS["g"])
                seen = lambda: app.now["shown"] == "\u314e" or "\u314e" in app.now["text"]
                while time.monotonic() < t + 1 and not seen(): time.sleep(0.0005)
                if seen(): took.append((time.monotonic() - t) * 1000)
                app.key(KEYS[" "])
            says(f"from a key to its text in the app, {gap * 1000:.0f} ms after a Return, 30 times", seen=len(took), ms=[middle(took), most(took)])
        app.clear()
        took = []
        os.killpg(its, signal.SIGSTOP)
        try:
            for k in "\nr\nk\ns\nr":
                t = time.monotonic()
                app.key(KEYS[k])
                app.until(lambda: not engine()["is_busy"])
                took.append(round((time.monotonic() - t) * 1000))
        finally: os.killpg(its, signal.SIGCONT)
        app.settle(0.8)
        says("an app that does not answer: four Returns, each with a letter after it", ms_until_done=took)
        [win] = [w for w in app.ask(cmd="windows")["windows"]][:1]
        at = dict(x=win["x"] + win["width"] / 2, y=win["y"] + win["height"] / 2)
        app.ask(cmd="test_motion", **at)
        def click():
            for state in ("press", "release"): app.ask(cmd="test_button", state=state, **at)
        def held(code):
            app.key(code, "press")
            app.until(lambda: engine()["waiting"] == 0, 2)
            app.key(code, "release")
        for what, way in (("nothing", lambda: None), ("a click", click), ("Escape", lambda: app.key(1)), ("Control", lambda: held(CTRL)), ("Option", lambda: held(56)), ("Command", lambda: held(125))):
            ms, waited, texts = [], 0, []
            for _ in range(5):
                app.clear()
                app.key(KEYS["\n"])  # so that an answer has come since the last miss
                app.settle(0.2)
                app.clear()
                os.killpg(its, signal.SIGSTOP)
                try:
                    app.key(KEYS["\n"])
                    app.key(KEYS["g"])
                    waited += engine()["is_app_reading"]
                    t = time.monotonic()
                    way()
                    app.until(lambda: engine()["waiting"] == 0, 2)
                    ms.append((time.monotonic() - t) * 1000)
                finally: os.killpg(its, signal.SIGCONT)
                app.until(lambda: not engine()["is_busy"])
                app.key(KEYS[" "])
                texts.append(app.settle(0.5)["text"])
                if what != "nothing": app.key(1)
            says(f"a Return and a letter in an app that stands still, ended by {what}", waited=waited, ms=[middle(ms), most(ms)], texts=sorted(set(texts)), letters=[t.count("\u314e") for t in texts])
        if name == "gtk4":
            app.clear()
            app.ask(cmd="test_typing", on=False)
            time.sleep(0.3)
            rounds("English, the method off, the app standing still for 0.44 s", "dog\ncat\nend ", "dog\ncat\nend ", 0.04, 0.44)
    finally: app.stop()
    return {}
