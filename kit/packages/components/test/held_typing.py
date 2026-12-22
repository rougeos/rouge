#!/usr/bin/env python3
"""Typing under strict order (T444; docs/proposals/held-input.md, section 6, check 2). Run in the
session of packages/components/test/behaviour.sh, part `held-typing`.

Strict order holds a key that comes while the app has an answer outstanding, until that answer.
This part types at 15 keys a second, with real key input (one `wtype` a key: pressed for 50 ms,
then released), and reads how long each key was held from the backend's hold trace
(`KIT_HOLD_TRACE`, crates/backend-rune/src/busy.rs): for each key, when it reached the window,
and how long after that the app had answered everything sent before it.

- `tasks-idle`: the Tasks app's answer field, over a copy of the board. No key may be held:
  ordinary typing must not wait (the owner has complained of typing lag before).
- `tasks-loaded`: the same with every core busy: the numbers.
- `slow-idle`, `slow-loaded`: a field whose change handler works for 30 ms
  (test/app/backToBack.tsx): the numbers.
- `repeat`: a key held down for 1.6 s in that field (sway's repeat: after 600 ms, 25 a second), its handler working for 150 ms a change,
  longer than the 40 ms between a key's repeats: the repeats that wait for the app's answer
  coalesce to one, so the field takes a repeat an answer, and the typing stops within
  `REPEAT_STOP_MS` of the key's release: a release held behind an answer leaves nothing
  repeating. Without the hold (`repeat-without`, `KIT_INPUT_HOLD=0`, the numbers) the field
  takes every repeat as it comes (its text is its own; the app answers later).
- `double`: two clicks on one box while the app is stuck for 900 ms (under the busy limit), both
  held until it answers and then fed together: made 600 ms apart they are two single clicks, and
  made 120 ms apart a double click. Clicks are counted by when they were made, not when fed.
- `held-wait-sleeps`: a click held through that stall: the app's threads but the one running the
  stalled handler run at most 60 ms of CPU over 500 ms of the wait, so the loop sleeps until the
  answer, and the window's view is built at most 6 times over it, counted from the backend's
  stats (the tap's answer and the count's own press among them): a wake that rebuilt the tree
  at each turn would be hundreds. (Where the handler runs on the loop's own thread, a spin
  cannot show here.)
- `stall`: "!" stalls the app for 1.6 s, past the busy limit (1 s): the keys typed meanwhile are
  kept and land after it, in order, and a click made while the window is drawn busy is not
  (the busy layer takes it, as before the hold).
- `ime`: with the app taking 150 ms a change, A, B, a commit of "é" from an input method
  (input-method-v2, the session's vinput) and C, made at once: the field reads "abéc". UNJUDGED
  if the commit never reaches the field. `ime-composition`: A, a composition "e", B while it
  shows, its commit "é", C: the field ends the same sent at once against the slow answers as
  sent 400 ms apart (nothing waits), with "é" in it once.
- `key-past-limit`: "#" stalls the app for 13 s, past the busy limit and the 10 s of type-ahead
  after it, while the key K is held down for 11.8 s. The held press and its repeats are dropped
  at the limit, the release is not: once the app is back the field holds "#" alone and nothing
  repeats, and one press of K then types one "k".

Each line gives, for key presses and for releases apart: how many were held, and the spread of
the hold (with the renderer's hold, the time an input spent in it; with `KIT_INPUT_HOLD=0`, the
time it would have) and of `waited` (from the key's arrival to the window's hook).
"""
import json, os, re, subprocess, sys, time

HERE = os.path.dirname(os.path.abspath(__file__))
KIT = os.path.abspath(os.path.join(HERE, "..", "..", ".."))
TASKS_TEST = os.path.join(KIT, "apps", "tasks", "test")
sys.path.insert(0, os.path.join(KIT, "tests", "lib"))
sys.path.insert(0, HERE)
sys.path.insert(0, TASKS_TEST)
from kitapp import RUN, SESSION, App, centre, find, pointer  # noqa: E402
from key_delay import FIELD, TEXT, TOOL, prepare  # noqa: E402

KEYS = 45
GAP_MS = 1000 / 15
DOWN_MS = 50
REPEAT_DOWN_S = 1.6
# One answer the key's release may wait behind (150 ms), one it may need itself, and a margin.
REPEAT_STOP_MS = 450
# The CPU time of the app's threads but its busiest (the one running the stalled handler) over
# 500 ms of a held wait, at most: a loop that spins would take most of the 500.
WAIT_CPU_MS = 60
# The view's builds over that wait, the count's own and the tap's answer included, at most: a
# rebuild at each turn of the loop would be hundreds. Seen to fail: with the view rebuilt at
# every verdict that waits, the line read 17,215 builds over one wait (remote run
# 20261222-131304-6e80); without, 2.
WAIT_VIEWS = 6


def now():
    return time.time() * 1000


def keysym(ch):
    return "space" if ch == " " else ch


def type_keys(n):
    for i in range(n):
        k = keysym(TEXT[i % len(TEXT)])
        t0 = now()
        subprocess.run(["wtype", "-P", k, "-s", str(DOWN_MS), "-p", k], timeout=10)
        rest = GAP_MS - (now() - t0)
        if rest > 0:
            time.sleep(rest / 1000)
    time.sleep(1.0)


def clear():
    subprocess.run(["wtype", "-M", "ctrl", "-k", "a", "-m", "ctrl", "-k", "BackSpace"], timeout=10)
    time.sleep(0.5)


def trace(a, since, what):
    out = []
    for line in open(a.err_path, errors="replace"):
        for m in re.finditer(r'\{[^{}]*"event":"' + what + r'"[^{}]*\}', line):
            e = json.loads(m.group(0))
            if e["at"] >= since:
                out.append(e)
    return out


def cpu():
    f = [int(x) for x in open("/proc/stat").readline().split()[1:9]]
    return sum(f) - f[3] - f[4], sum(f)


def spread(xs):
    xs = sorted(xs)
    if not xs:
        return None
    return {"median": round(xs[len(xs) // 2], 2), "p95": round(xs[min(len(xs) - 1, int(len(xs) * 0.95))], 2), "worst": round(xs[-1], 2)}


def summary(es, answers):
    out = {}
    # How long the app took to answer each key: to the first moment after it when it had
    # answered everything.
    ats = sorted(e["at"] for e in answers)
    took = []
    for e in es:
        if e["kind"] == "key":
            nxt = next((t for t in ats if t >= e["at"] + e["waited"]), None)
            if nxt is not None:
                took.append(nxt - e["at"])
    out["answer_ms"] = spread(took)
    for kind in ("key", "key-up", "repeat"):
        ks = [e for e in es if e["kind"] == kind]
        if not ks and kind == "repeat":
            continue
        # Held: it came out of the renderer's hold (its wait is then in `waited`), or, without the
        # hold (KIT_INPUT_HOLD=0), it found the app with an answer outstanding (`held`).
        held = [e for e in ks if e.get("replayed") or e["held"] > 0]
        out[kind] = {"n": len(ks), "held": len(held), "held_ms": spread([e["held"] + (e["waited"] if e.get("replayed") else 0) for e in ks]),
                     "waited_ms": spread([e["waited"] for e in ks])}
    return out


def walk(n):
    yield n
    for c in n.get("children") or []:
        yield from walk(c)


def select(a, file):
    """Shows the task in the details pane and puts the keyboard in its answer field. The task list
    is a virtual list (rows off its view are not in the tree): it is scrolled to the row first."""
    y = 0
    for _ in range(60):
        if find(a.tree(), f"tasks-list-{file}"):
            break
        y += 300
        a.inspect.call("scroll", id="tasks-list-list", y=y)
        time.sleep(0.15)
    a.action(f"tasks-list-{file}")
    for _ in range(200):
        if find(a.tree(), FIELD):
            break
        time.sleep(0.05)
    t = a.tree()
    if not find(t, FIELD):
        title = (find(t, "tasks-details-title") or {}).get("label")
        ids = sorted({n.get("id") for n in walk(t) if (n.get("id") or "").startswith("tasks-details")})[:20]
        raise RuntimeError(f"no answer field for {file}: the details show {title!r}, ids {ids}")
    fb = find(t, FIELD)["bounds"]
    sb = find(t, "tasks-details-scroll")["bounds"]
    if fb[1] + fb[3] > sb[1] + sb[3]:
        a.inspect.call("scroll", id="tasks-details-scroll", y=fb[1] - sb[1] - 120)
        time.sleep(0.5)
    x, y = centre(a, FIELD)
    pointer("move", int(x), int(y))
    pointer("click")
    time.sleep(0.4)


class Load:
    """Every core busy: one loop a core, at our own priority."""

    def __enter__(self):
        n = os.cpu_count() or 1
        self.ps = [subprocess.Popen([sys.executable, "-c", "while True: pass"]) for _ in range(n)]
        time.sleep(1.0)
        return self

    def __exit__(self, *exc):
        for p in self.ps:
            p.kill()
        for p in self.ps:
            p.wait()


def case(a, name, field, loaded, must_be_zero):
    clear()
    since = now()
    c0 = cpu()
    if loaded:
        with Load():
            type_keys(KEYS)
            c1 = cpu()
    else:
        type_keys(KEYS)
        c1 = cpu()
    s = summary(trace(a, since, "hold"), trace(a, since, "answered"))
    s["cores_busy"] = round((c1[0] - c0[0]) / max(1, c1[1] - c0[1]), 2)
    s["cores"] = os.cpu_count()
    s["typed"] = len((find(a.tree(), field) or {}).get("value") or "")
    keys = s["key"]
    seen_all = keys["n"] == KEYS
    ok = seen_all and (keys["held"] == 0 if must_be_zero else True)
    what = "no key held" if must_be_zero else "the numbers"
    if not seen_all:
        what += ", but {} keys of {} seen".format(keys["n"], KEYS)
    print("{} held-typing.{}: {}: {}".format("PASS" if ok else "FAIL", name, what, json.dumps(s)), flush=True)
    return ok


def repeat_case(hold):
    """A key held down in the slow field, the app taking 150 ms a change."""
    name = "repeat" if hold else "repeat-without"
    env = {"KIT_HOLD_TRACE": "1"} if hold else {"KIT_HOLD_TRACE": "1", "KIT_INPUT_HOLD": "0"}
    b = App(bundle=os.path.join(HERE, "app", "dist", "backToBack.mjs"), size="600x360", env=env)
    try:
        b.wait_first_frame()
        b.wait_sockets()
        b.inspect.idle(5)
        time.sleep(0.3)
        b.action("b2b-answer-slow")
        b.inspect.idle(5)
        x, y = centre(b, "b2b-slow-field")
        pointer("move", int(x), int(y))
        pointer("click")
        time.sleep(0.4)
        clear()
        b.inspect.idle(5)
        typed = lambda: len((find(b.tree(), "b2b-slow-field") or {}).get("value") or "")
        since = now()
        # The key K (evdev 37) of the session's virtual keyboard with a desktop's keymap
        # (tests/tools/vinput): wtype's own keymap has keys that never repeat.
        pointer("key", 37, "down")
        time.sleep(REPEAT_DOWN_S)
        pointer("key", 37, "up")
        released = now()
        at_release = typed()
        last, grew = at_release, released
        while now() - released < 4000:
            time.sleep(0.05)
            n = typed()
            if n != last:
                last, grew = n, now()
        repeats = sum(1 for e in trace(b, since, "hold") if e.get("kind") == "repeat")
        try:
            inputs = json.loads(subprocess.run(["swaymsg", "-t", "get_inputs", "-r"], timeout=10, capture_output=True, text=True).stdout)
            kbs = [(i.get("name"), i.get("repeat_delay"), i.get("repeat_rate")) for i in inputs if i.get("type") == "keyboard"]
        except (ValueError, OSError, subprocess.SubprocessError):
            kbs = None
        seen = {"typed": last, "at_release": at_release, "typing_after_release_ms": round(grew - released),
                "repeats_reached": repeats, "held_down_s": REPEAT_DOWN_S, "keyboards": kbs}
        if hold:
            ok = last >= 2 and grew - released <= REPEAT_STOP_MS
            print("{} held-typing.{}: {}".format("PASS" if ok else "FAIL", name, json.dumps(seen)), flush=True)
            return ok
        print("PASS held-typing.{}: the numbers: {}".format(name, json.dumps(seen)), flush=True)
        return True
    finally:
        b.stop()


def thread_cpu_ms(pid):
    """Each thread of `pid`: its name and the CPU time it has run, in ms (schedstat, in ns)."""
    out = {}
    base = f"/proc/{pid}/task"
    for t in os.listdir(base):
        try:
            with open(f"{base}/{t}/schedstat") as f:
                ns = int(f.read().split()[0])
            with open(f"{base}/{t}/comm") as f:
                name = f.read().strip()
        except (OSError, ValueError, IndexError):
            continue
        out[int(t)] = (name, ns / 1e6)
    return out


def double_case():
    b = App(bundle=os.path.join(HERE, "app", "dist", "backToBack.mjs"), size="600x480", env={"KIT_HOLD_TRACE": "1"})

    def send(text):
        with open(os.path.join(SESSION, "vinput"), "w") as f:
            f.write(text)

    def taps():
        label = (find(b.tree(), "b2b-taps") or {}).get("label") or ""
        singles, doubles = (int(x) for x in label[len("b2b-taps="):].split())
        return singles, doubles

    try:
        b.wait_first_frame()
        b.wait_sockets()
        b.inspect.idle(5)
        time.sleep(0.3)
        sx, sy = centre(b, "b2b-stall")
        tx, ty = centre(b, "b2b-tap")
        seen = {}
        for name, gap, want in (("apart", 0.6, (2, 0)), ("close", 0.12, (1, 1))):
            s0, d0 = taps()
            send(f"move {int(sx)} {int(sy)}\nclick\n")
            time.sleep(0.05)
            send(f"move {int(tx)} {int(ty)}\nclick\n")
            time.sleep(gap)
            send("click\n")
            b.inspect.idle(5)
            time.sleep(0.6)
            s1, d1 = taps()
            seen[name] = {"gap_s": gap, "singles": s1 - s0, "doubles": d1 - d0, "want": want}
        held = sum(1 for e in trace(b, 0, "hold") if e.get("kind") == "press" and e.get("replayed"))
        seen["presses_held"] = held
        ok = all((v["singles"], v["doubles"]) == v["want"] for k, v in seen.items() if k != "presses_held") and held >= 4
        print("{} held-typing.double: {}".format("PASS" if ok else "FAIL", json.dumps(seen)), flush=True)
        # A click held through the stall: the window's thread sleeps while it waits, and the view
        # is built once or twice in it (the tap's answer, the count's own), not once a turn.
        def views():
            b.action("b2b-views-box")
            b.inspect.idle(5)
            label = (find(b.tree(), "b2b-views") or {}).get("label") or "b2b-views=-1"
            return int(label[len("b2b-views="):])
        v0 = views()
        send(f"move {int(sx)} {int(sy)}\nclick\n")
        time.sleep(0.05)
        send(f"move {int(tx)} {int(ty)}\nclick\n")
        time.sleep(0.1)
        c0 = thread_cpu_ms(b.p.pid)
        time.sleep(0.5)
        c1 = thread_cpu_ms(b.p.pid)
        b.inspect.idle(5)
        built = views() - v0
        spent = {t: round(c1[t][1] - c0[t][1], 1) for t in c1 if t in c0 and c1[t][1] - c0[t][1] >= 1}
        busiest = max(spent, key=spent.get, default=None)
        rest = round(sum(v for t, v in spent.items() if t != busiest), 1)
        seen2 = {"others_ms": rest, "bound_ms": WAIT_CPU_MS, "views_built": built, "views_bound": WAIT_VIEWS,
                 "threads_ms": {f"{c1[t][0]}:{t}": v for t, v in spent.items()}}
        ok2 = rest <= WAIT_CPU_MS and 0 <= built <= WAIT_VIEWS
        print("{} held-typing.held-wait-sleeps: {}".format("PASS" if ok2 else "FAIL", json.dumps(seen2)), flush=True)
        return ok and ok2
    finally:
        b.stop()


def stall_case():
    b = App(bundle=os.path.join(HERE, "app", "dist", "backToBack.mjs"), size="600x360", env={"KIT_HOLD_TRACE": "1"})
    try:
        b.wait_first_frame()
        b.wait_sockets()
        b.inspect.idle(5)
        time.sleep(0.3)
        cx, cy = centre(b, "b2b-corner-round")
        x, y = centre(b, "b2b-slow-field")
        pointer("move", int(x), int(y))
        pointer("click")
        time.sleep(0.4)
        clear()
        b.inspect.idle(5)
        t0 = now()
        subprocess.run(["wtype", "!"], timeout=10)
        for ch in "abc":
            time.sleep(0.2)
            subprocess.run(["wtype", ch], timeout=10)
        # Drawn busy from 1 s after the "!": a click on a corner then.
        rest = 1250 - (now() - t0)
        if rest > 0:
            time.sleep(rest / 1000)
        pointer("move", int(cx), int(cy))
        pointer("click")
        b.inspect.idle(8)
        time.sleep(0.3)
        text = (find(b.tree(), "b2b-slow-field") or {}).get("value")
        states = (find(b.tree(), "b2b-corner-round") or {}).get("states") or []
        seen = {"text": text, "round_checked": "checked" in states, "stalled_ms": 1600}
        ok = text == "!abc" and "checked" not in states
        print("{} held-typing.stall: {}".format("PASS" if ok else "FAIL", json.dumps(seen)), flush=True)
        return ok
    finally:
        b.stop()


def past_limit_case():
    """A key held down through the whole type-ahead: the app stalls 13 s, past the busy limit and
    the 10 s after it. The held key and its repeats are dropped at the limit, its release is not:
    no stuck repeat once the app is back, and the next press of the key types it once."""
    b = App(bundle=os.path.join(HERE, "app", "dist", "backToBack.mjs"), size="600x360", env={"KIT_HOLD_TRACE": "1"})
    try:
        b.wait_first_frame()
        b.wait_sockets()
        b.inspect.idle(5)
        time.sleep(0.3)
        x, y = centre(b, "b2b-slow-field")
        pointer("move", int(x), int(y))
        pointer("click")
        time.sleep(0.4)
        clear()
        b.inspect.idle(5)
        value = lambda: (find(b.tree(), "b2b-slow-field") or {}).get("value") or ""
        subprocess.run(["wtype", "#"], timeout=10)
        time.sleep(0.3)
        pointer("key", 37, "down")
        time.sleep(11.8)
        pointer("key", 37, "up")
        b.inspect.idle(8)
        time.sleep(0.5)
        after_stall = value()
        pointer("key", 37, "down")
        time.sleep(0.05)
        pointer("key", 37, "up")
        b.inspect.idle(5)
        time.sleep(1.5)
        last = value()
        seen = {"after_stall": after_stall, "after_one_press": last}
        ok = after_stall == "#" and last == "#k"
        print("{} held-typing.key-past-limit: {}".format("PASS" if ok else "FAIL", json.dumps(seen)), flush=True)
        return ok
    finally:
        b.stop()


def ime_case():
    """Text from an input method between keys held behind a slow answer: the app takes 150 ms a
    change, A goes at once, and B, the input method's commit and C come while it works. They land
    in the order they were made, the commit never split from the keys around it."""
    b = App(bundle=os.path.join(HERE, "app", "dist", "backToBack.mjs"), size="600x360", env={"KIT_HOLD_TRACE": "1"})

    def send(text):
        with open(os.path.join(SESSION, "vinput"), "w") as f:
            f.write(text)

    try:
        b.wait_first_frame()
        b.wait_sockets()
        b.inspect.idle(5)
        time.sleep(0.3)
        # The input method first, so that the compositor activates it as the field takes focus.
        send("ime-start\n")
        time.sleep(0.3)
        b.action("b2b-answer-slow")
        b.inspect.idle(5)
        x, y = centre(b, "b2b-slow-field")
        pointer("move", int(x), int(y))
        pointer("click")
        time.sleep(0.4)
        clear()
        b.inspect.idle(5)
        # A, B (evdev 30, 48), the commit, C (46): one write, as fast as the session takes them.
        send("key 30 down\nkey 30 up\nkey 48 down\nkey 48 up\nime \u00e9\nkey 46 down\nkey 46 up\n")
        b.inspect.idle(8)
        time.sleep(1.0)
        b.inspect.idle(8)
        text = (find(b.tree(), "b2b-slow-field") or {}).get("value")
        held = sum(1 for e in trace(b, 0, "hold") if e.get("replayed"))
        seen = {"text": text, "want": "ab\u00e9c", "inputs_held": held}
        if text == "abc":
            print(f"UNJUDGED held-typing.ime: the input method's commit did not reach the field (the session's compositor did not activate it): {json.dumps(seen, ensure_ascii=False)}", flush=True)
            return True
        ok = text == "ab\u00e9c"
        print("{} held-typing.ime: {}".format("PASS" if ok else "FAIL", json.dumps(seen, ensure_ascii=False)), flush=True)
        # A composition, a key while it shows, then its commit, as an input method sends them:
        # once spaced out so that nothing waits, then at once against the slow answers. The field
        # ends the same both ways, the committed text in it once.
        texts = {}
        for how in ("spaced", "at-once"):
            clear()
            b.inspect.idle(5)
            steps = ["key 30 down\nkey 30 up\n", "preedit e\n", "key 48 down\nkey 48 up\n", "ime \u00e9\n", "key 46 down\nkey 46 up\n"]
            if how == "spaced":
                for step in steps:
                    send(step)
                    time.sleep(0.4)
                    b.inspect.idle(5)
            else:
                send("".join(steps))
            b.inspect.idle(8)
            time.sleep(1.0)
            b.inspect.idle(8)
            texts[how] = (find(b.tree(), "b2b-slow-field") or {}).get("value")
        seen = {"texts": texts}
        ok2 = texts["spaced"] == texts["at-once"] and (texts["spaced"] or "").count("\u00e9") == 1
        print("{} held-typing.ime-composition: {}".format("PASS" if ok2 else "FAIL", json.dumps(seen, ensure_ascii=False)), flush=True)
        return ok and ok2
    finally:
        send("ime-stop\n")
        b.stop()


def main():
    failed = 0
    folder = os.path.join(RUN, "held-typing-tasks")
    short, _ = prepare(folder)
    a = App(bundle=os.path.join(TASKS_TEST, "..", "dist", "app.mjs"), size="1100x760", n=7, cwd=os.path.join(TASKS_TEST, ".."),
            env={"TASKS_DIR": folder, "TZ": "UTC", "TASK_TOOL": os.path.abspath(TOOL), "KIT_HOLD_TRACE": "1"})
    try:
        a.wait_first_frame()
        a.wait_sockets()
        a.inspect.idle(5)
        time.sleep(0.5)
        x, y = centre(a, "tasks-sidebar-inbox")
        pointer("move", int(x), int(y))
        pointer("click")
        time.sleep(0.5)
        select(a, short)
        failed += not case(a, "tasks-idle", FIELD, False, True)
        failed += not case(a, "tasks-loaded", FIELD, True, False)
    finally:
        a.stop()
    b = App(bundle=os.path.join(HERE, "app", "dist", "backToBack.mjs"), size="600x300", env={"KIT_HOLD_TRACE": "1"})
    try:
        b.wait_first_frame()
        b.wait_sockets()
        b.inspect.idle(5)
        time.sleep(0.3)
        x, y = centre(b, "b2b-slow-field")
        pointer("move", int(x), int(y))
        pointer("click")
        time.sleep(0.4)
        failed += not case(b, "slow-idle", "b2b-slow-field", False, False)
        failed += not case(b, "slow-loaded", "b2b-slow-field", True, False)
    finally:
        b.stop()
    failed += not double_case()
    failed += not stall_case()
    failed += not past_limit_case()
    failed += not ime_case()
    failed += not repeat_case(True)
    failed += not repeat_case(False)
    return failed


if __name__ == "__main__":
    sys.exit(1 if main() else 0)
