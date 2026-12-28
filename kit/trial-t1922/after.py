"""A trial, never lands (T1922, piece 2b): read by apps.py. Whether text after a Return waits for the app, for how long, and what that costs."""


def after(name):
    global SUFFIX
    def says(wait, what, **more): print(f"AFTER {name} | at most {wait} ms | {what} | " + json.dumps(more, ensure_ascii=False), flush=True)
    middle = lambda v: round(sorted(v)[len(v) // 2], 2) if v else None
    most = lambda v: round(max(v), 2) if v else None
    for wait in (0, 250, 1000):
        os.environ["ROUGE_TRIAL_WAIT_MS"], SUFFIX = str(wait), f"-{wait}"
        app = App(name)
        its, engine = os.getpgid(app.p.pid), lambda: app.ask(cmd="test_typing")
        def types(keys, gap):
            for k in keys:
                app.key(KEYS[k])
                if gap: time.sleep(gap)
            app.until(lambda: not engine()["is_busy"])
        def rounds(what, keys, want, gap, stop=0):
            wrong, was = [], engine()
            for _ in range(8):
                app.clear()
                if stop:
                    os.killpg(its, signal.SIGSTOP)
                    threading.Timer(stop, os.killpg, (its, signal.SIGCONT)).start()
                types(keys, gap)
                got = app.settle(0.8 if stop else 0.4)["text"]
                if got != want: wrong.append(got)
            now = engine()
            kept, said = now["kept_ms"][len(was["kept_ms"]):], now["answers_ms"][len(was["answers_ms"]):]
            read = [a for a in said if a >= 0]
            says(wait, what, wrong=len(wrong), first=wrong[:1], keys_that_waited=len(kept), waited_ms=[middle(kept), most(kept)], answers=len(read), answer_ms=[middle(read), most(read)], unanswered=len(said) - len(read))
        try:
            app.ask(cmd="test_typing", on=True, method="korean")
            app.until(lambda: engine()["is_ready"], 6)
            app.until(app.field)
            keys, want = "gksrmf cu\nqhsek\nrmflrh\n", "\ud55c\uae00 \uccd0\n\ubcf8\ub2e4\n\uadf8\ub9ac\uace0\n"
            for gap in (0.04, 0.005, 0): rounds(f"three lines, {gap * 1000:.0f} ms apart", keys, want, gap)
            for stop in (0.2, 0.44, 0.9): rounds(f"three lines, 40 ms apart, the app standing still for {stop} s", keys[7:], want[3:], 0.04, stop)
            for gap in (0.04, 0):
                took, was = [], engine()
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
                kept = engine()["kept_ms"][len(was["kept_ms"]):]
                says(wait, f"from a key to its text in the app, {gap * 1000:.0f} ms after a Return, 30 times", seen=len(took), ms=[middle(took), most(took)], keys_that_waited=len(kept), waited_ms=[middle(kept), most(kept)])
            app.clear()
            was, took = engine(), []
            os.killpg(its, signal.SIGSTOP)
            try:
                for k in "\nr\nk\ns\nr":
                    t = time.monotonic()
                    app.key(KEYS[k])
                    app.until(lambda: not engine()["is_busy"])
                    took.append(round((time.monotonic() - t) * 1000))
            finally: os.killpg(its, signal.SIGCONT)
            app.settle(0.8)
            held = engine()
            app.key(KEYS["\n"])
            app.settle()
            says(wait, "an app that does not answer: four Returns, each with a letter after it", ms_until_done=took, answers=held["answers_ms"][len(was["answers_ms"]):], and_later=engine()["answers_ms"][len(held["answers_ms"]):])
            if name == "gtk4":
                app.ask(cmd="test_typing", on=False)
                time.sleep(0.3)
                rounds("English, the method off, the app standing still for 0.44 s", "dog\ncat\nend ", "dog\ncat\nend ", 0.04, 0.44)
        finally: app.stop()
    return {}
