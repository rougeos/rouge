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
        [win] = [w for w in app.ask(cmd="windows")["windows"]][:1]
        def click():  # beside the caret, for the window's middle may be outside the field
            x, y, w, h = app.field()["caret"]
            at = dict(x=win["x"] + x + 3, y=win["y"] + y + h / 2)
            for state in ("press", "release"): app.ask(cmd="test_button", state=state, **at)
        def held(code):
            app.key(code, "press")
            app.until(lambda: engine()["waiting"] == 0, 2)
            app.key(code, "release")
        for what, way in (("nothing", lambda: None), ("Escape", lambda: app.key(1)), ("Control", lambda: held(CTRL)), ("Option", lambda: held(56)), ("Command", lambda: held(125)), ("a click", click)):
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
                    # (The method is asked about the Return first.)
                    waited += bool(app.until(lambda: engine()["is_app_reading"], 0.5))
                    t = time.monotonic()
                    way()
                    while engine()["is_app_reading"] and time.monotonic() < t + 2: time.sleep(0.0005)
                    ms.append((time.monotonic() - t) * 1000)
                finally: os.killpg(its, signal.SIGCONT)
                app.until(lambda: not engine()["is_busy"])
                app.key(KEYS[" "])
                texts.append(app.settle(0.5)["text"])
                if what != "nothing": app.key(1)
            says(f"a Return and a letter in an app that stands still, ended by {what}", waited=waited, has_field=bool(app.field()), ms=[middle(ms), most(ms)], texts=sorted(set(texts)), letters=[t.count("\u314e") for t in texts])
    finally: app.stop()
    return {}
