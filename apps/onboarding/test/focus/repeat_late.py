"""T3089: the walk's zones-late-moved case alone, many times, under our compositor, with a trace of
every 20 ms from the Return on the network panel until after the Tab. Not a check of the kit run."""
import json, os, sys, threading, time

import walk
from walk import Inspect, Setup, Ours, ZONES

N = int(os.environ.get("REPEATS", "20"))
TAG = os.environ.get("TAG", "a")


class Trace:
    def __init__(self, path):
        self.inspect, self.rows, self.t0 = Inspect(path), [], time.monotonic()
        self.on = True
        self.thread = threading.Thread(target=self.run, daemon=True)
        self.thread.start()

    def mark(self, what):
        self.rows.append((round((time.monotonic() - self.t0) * 1000), "MARK " + what))

    def run(self):
        last = None
        while self.on:
            began = time.monotonic()
            try:
                seen = self.read()
            except Exception as e:
                seen = "no tree: " + str(e)[:200]
            ms = round((began - self.t0) * 1000)
            took = round((time.monotonic() - began) * 1000)
            if seen != last or took > 100:
                self.rows.append((ms, f"{seen} (read {took} ms)"))
                last = seen
            time.sleep(0.02)

    def read(self):
        stack, focused, watched, pages = [self.inspect.tree()], [], {}, []
        while stack:
            n = stack.pop()
            stack += n.get("children") or []
            i, states = str(n.get("id")), n.get("states") or []
            if "focused" in states:
                focused.append(i)
            if i in ("setup-next", "setup-back", "setup-access"):
                watched.setdefault(i, []).append({k: n.get(k) for k in ("label", "states", "bounds")})
            if i == "setup-notice" or n.get("role") == "alert":
                watched.setdefault("alert", []).append(n.get("label"))
            if i.startswith("setup-page-") and "/" not in i:
                text = []
                sub = [n]
                while sub:
                    m = sub.pop()
                    sub += m.get("children") or []
                    if m.get("role") in ("text", "paragraph"):
                        text.append(m.get("label") or m.get("value") or m.get("text"))
                pages.append((i[11:], text))
        return json.dumps({"focused": focused, "pages": pages, **watched}, sort_keys=True)

    def stop(self):
        self.on = False
        self.thread.join(5)


def once(k):
    host = Ours()
    s = Setup(host, zones={"kind": "unknown"})
    trace = None
    try:
        s.page("welcome")
        s.keys.key("Return")
        s.page("language")
        s.tab_to("setup-next")
        s.keys.key("Return")
        s.page("network")
        s.tab_to("setup-next")
        trace = Trace(s.inspect.path)
        time.sleep(0.1)
        trace.mark("Return")
        s.keys.key("Return")
        trace.mark("Return sent")
        s.page("zone")
        walk.wait(lambda: "setup-back" in s.at(), 3)
        start = s.at()
        trace.mark(f"Tab, keyboard at {start}")
        s.keys.key("Tab")
        trace.mark("Tab sent")
        time.sleep(0.5)
        before = s.at()
        trace.mark(f"before={before}")
        trace.stop()
        bad = before != ["setup-access"]
        print(f"RUN {TAG}.{k} start={start} before={before} {'ODD' if bad else 'ok'}", flush=True)
        if bad or k == 0:
            for ms, row in trace.rows:
                print(f"  T {TAG}.{k} {ms:6d} {row}", flush=True)
            for path in (host.app_log, host.log_path):
                said = open(path, errors="replace").read()
                print(f"  LOG {TAG}.{k} {path}:", said[-1500:], flush=True)
                for line in said.splitlines():
                    if "T3089" in line:
                        print(f"  DBG {TAG}.{k} {line}", flush=True)
        return bad
    finally:
        if trace:
            trace.on = False
        s.stop()
        host.stop()


odd = errors = 0
for k in range(N):
    try:
        odd += once(k)
    except Exception as e:
        errors += 1
        print(f"RUN {TAG}.{k} error {str(e)[:600]}", flush=True)
print(f"TOTAL {TAG}: {N} runs, {odd} odd, {errors} errors", flush=True)
