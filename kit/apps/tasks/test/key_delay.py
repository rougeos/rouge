#!/usr/bin/env python3
"""Typing in the Tasks app's answer field (T293): from each key sent to the first drawn frame that
shows it, and to its arrival on the app's JavaScript thread, over a copy of the real
tasks/ folder, quiet and busy. Linux, in a tests/lib/session.sh session (key_delay.sh starts one).

    apps/tasks/test/key_delay.sh [--cases quiet,busy,...] [--keys N] [--out FILE]

The keys go through the compositor, one `wtype` run a key; a key's time is the start of its run, so
every delay here is an upper bound by wtype's own start (a few milliseconds). Each
drawn frame is recorded by the inspect interface (`lists` with `record`; KIT_WATCH_NODES names the
field, so every frame carries the field's text as the user's edits left it, `edited`). A key is
drawn by the first frame whose field text holds it. KIT_TRACE logs each event as it reaches the
app's thread (`trace-in`, with the edited text's length): a key's wait for the app.

Cases:
- quiet: a task with a short question selected, no file changing;
- long: a task with a long question (40 paragraphs) and 400 log entries selected;
- busy: the short question, while a script rewrites task files (5 a second, and a burst of 100
  every 4 s), as on the day of the report;
- busy-long: the long question on the busy board;
- fast: the short question, keys 40 ms apart (25 a second) instead of 80 ms;
- repeat: a key held for 2 s (the client's own repeat): the gaps between the characters drawn.

Where a key's frame spends its time on the interface thread comes from the renderer's own
interaction timing (RUNE_PERF=1, every interaction sent: RUNE_PERF_SLOW_MS=0), which posts each
key's phases (view, commit, layout, text, paint, apply), the nodes laid out and reused and the
subtrees rebuilt to a local collector: here, a small one on 127.0.0.1:27686.

Prints one JSON object: per case, the key-to-frame and key-to-app spread (median, p95, worst),
the frames' update and encode times, and the app's log lines about files read.
"""
import argparse, http.server, json, os, random, re, shutil, subprocess, sys, threading, time

HERE = os.path.dirname(os.path.abspath(__file__))
KIT = os.path.abspath(os.path.join(HERE, "..", "..", ".."))
sys.path.insert(0, os.path.join(KIT, "tests", "lib"))
sys.path.insert(0, os.path.join(KIT, "packages", "components", "test"))
from kitapp import App, RUN, centre, pointer, loadavg, find  # noqa: E402

BUNDLE = os.path.join(HERE, "..", "dist", "app.mjs")
TOOL = os.environ.get("TASK_TOOL") or os.path.join(KIT, "..", "tools", "task")
SOURCE = os.environ.get("TYPING_TASKS") or os.path.join(KIT, "..", "tasks")
FIELD = "tasks-details-choice-text"
TEXT = "the quick brown fox jumps over the lazy dog and keeps on running "


def now():
    return time.time() * 1000


def tool(folder, *args):
    r = subprocess.run([sys.executable, TOOL, "--dir", folder, *args], capture_output=True, text=True, timeout=30)
    if r.returncode != 0:
        raise RuntimeError(f"tools/task {args}: {r.stderr}")
    return r.stdout


def prepare(folder):
    """A copy of the real board, with two tasks waiting on the owner: a short question and a long
    one with a long log. Returns their file names."""
    shutil.rmtree(folder, ignore_errors=True)
    shutil.copytree(SOURCE, folder)
    short = tool(folder, "new", "Bench: a short question", "--owner", "bench agent", "--area", "kit", "--goal", "A goal.").split()[0]
    tool(folder, "ask", short, "Which one do you prefer?\n\nA second paragraph.")
    long_ = tool(folder, "new", "Bench: a long question", "--owner", "bench agent", "--area", "kit", "--goal", "A goal.").split()[0]
    para = ("This paragraph of the question is long enough to wrap over several lines in the details pane, "
            "as the questions on the board do when an agent explains its options, its measurements and its reasons.")
    tool(folder, "ask", long_, "\n\n".join(f"Paragraph {i + 1}: {para}" for i in range(40)))
    path = tool(folder, "path", long_).strip()
    text = open(path).read()
    entry = "- 2026-12-20T10:{:02d}Z A log entry of a busy task, with a few words about what was done, found or measured\n  - and a second line under it, as tools/task writes text of several lines\n"
    text = text.rstrip("\n") + "\n" + "".join(entry.format(i % 60) for i in range(400))
    open(path, "w").write(text)
    names = {}
    for tid in (short, long_):
        names[tid] = os.path.basename(tool(folder, "path", tid).strip())
    return names[short], names[long_]


class Churn:
    """Rewrites task files the way tools/task does (a new file renamed into place), `rate` a second,
    and `burst` files at once every `every` seconds: the board on the day of the report."""

    def __init__(self, folder, rate=5.0, burst=100, every=4.0, avoid=()):
        burst = int(os.environ.get("TYPING_BURST", burst))
        self.folder, self.rate, self.burst, self.every = folder, rate, burst, every
        self.files = sorted(f for f in os.listdir(folder) if re.match(r"T\d+-.*\.md$", f) and f not in avoid)
        self.stop_ = threading.Event()
        self.written = 0
        self.t = threading.Thread(target=self.run, daemon=True)

    def touch(self, f):
        p = os.path.join(self.folder, f)
        text = open(p).read()
        stamp = time.strftime("%Y-%m-%dT%H:%MZ", time.gmtime())
        text = re.sub(r"^updated: .*$", f"updated: {stamp}", text, count=1, flags=re.M)
        text = text.rstrip("\n") + f"\n- {stamp} churn {self.written}\n"
        tmp = p + ".tmp"
        open(tmp, "w").write(text)
        os.replace(tmp, p)
        self.written += 1

    def run(self):
        rnd = random.Random(293)
        next_burst = time.time() + 1.0
        while not self.stop_.is_set():
            self.touch(rnd.choice(self.files))
            if time.time() >= next_burst:
                for f in rnd.sample(self.files, min(self.burst, len(self.files))):
                    self.touch(f)
                next_burst = time.time() + self.every
            self.stop_.wait(1.0 / self.rate)

    def __enter__(self):
        self.t.start()
        return self

    def __exit__(self, *exc):
        self.stop_.set()
        self.t.join()


class Collector:
    """The renderer's interaction timing (OTLP/HTTP JSON on 127.0.0.1:27686): one record per key
    edit, from its `ui.interaction` span and the `update` and `queue_wait` spans under it."""

    PORT = 27686

    def __init__(self):
        self.spans, lock = [], threading.Lock()
        self.lock = lock
        outer = self

        class H(http.server.BaseHTTPRequestHandler):
            def do_POST(self):
                body = self.rfile.read(int(self.headers.get("Content-Length") or 0))
                try:
                    d = json.loads(body)
                    for rs in d.get("resourceSpans", []):
                        for ss in rs.get("scopeSpans", []):
                            with lock:
                                outer.spans.extend(ss.get("spans", []))
                except ValueError:
                    pass
                self.send_response(200)
                self.send_header("Content-Length", "2")
                self.end_headers()
                self.wfile.write(b"{}")

            def log_message(self, *a):
                pass

        self.server = http.server.ThreadingHTTPServer(("127.0.0.1", self.PORT), H)
        threading.Thread(target=self.server.serve_forever, daemon=True).start()

    @staticmethod
    def attrs(span):
        out = {}
        for kv in span.get("attributes", []):
            v = kv["value"]
            out[kv["key"]] = float(v["intValue"]) if "intValue" in v else v.get("doubleValue", v.get("stringValue", v.get("boolValue")))
        return out

    def take(self, since_ms):
        """The key edits since `since_ms` (wall clock), each with its phases."""
        with self.lock:
            spans = list(self.spans)
        by_trace = {}
        for sp in spans:
            by_trace.setdefault(sp["traceId"], []).append(sp)
        out = []
        for sps in by_trace.values():
            root = next((x for x in sps if x["name"] == "ui.interaction"), None)
            if not root or int(root["startTimeUnixNano"]) / 1e6 < since_ms:
                continue
            a = self.attrs(root)
            if a.get("rune.action") != "key_edit":
                continue
            rec = {"at": int(root["startTimeUnixNano"]) / 1e6, "input_to_present": a.get("rune.input_to_present_ms"),
                   "work": a.get("rune.work_ms"), "nodes": a.get("rune.nodes"), "reused": a.get("rune.reused_nodes"),
                   "shaped": a.get("rune.shaped"), "rebuilt": a.get("rune.rebuilt.0"), "cause": a.get("rune.cause")}
            for x in sps:
                if x["name"] == "queue_wait":
                    rec["queue_wait"] = (int(x["endTimeUnixNano"]) - int(x["startTimeUnixNano"])) / 1e6
                if x["name"] == "update":
                    for k, v in self.attrs(x).items():
                        rec[k.replace("rune.", "")] = v
            out.append(rec)
        return out

    def close(self):
        self.server.shutdown()


def phases(recs):
    """The spread of each part of a key's frame, from the renderer's records."""
    keys = ["input_to_present", "queue_wait", "work", "handler_ms", "view_ms", "commit_ms", "layout_ms", "text_ms", "paint_ms",
            "apply_ms", "nodes", "reused", "shaped"]
    out = {"n": len(recs)}
    for k in keys:
        out[k] = spread([r.get(k, 0.0) for r in recs])
    rebuilt = {}
    for r in recs:
        if r.get("rebuilt"):
            rebuilt[r["rebuilt"]] = rebuilt.get(r["rebuilt"], 0) + 1
    out["rebuilt_most"] = sorted(rebuilt.items(), key=lambda kv: -kv[1])[:3]
    return out


def seen(coll):
    """What the collector got, by span name and action: to tell no timing from no key edits."""
    with coll.lock:
        spans = list(coll.spans)
    names = {}
    for sp in spans:
        k = sp["name"] + ":" + str(Collector.attrs(sp).get("rune.action", ""))
        names[k] = names.get(k, 0) + 1
    return names


class Keyboard:
    """Keys through the compositor, one `wtype` a key. A key reaches the window somewhere inside its
    run (measured: before the run ends, by 6 to 12 ms), so times are taken from the run's start:
    an upper bound, long by wtype's own start (a few milliseconds)."""

    def type(self, ch):
        t0 = now()
        subprocess.run(["wtype", ch], timeout=10)
        return t0, now()

    def close(self):
        pass


def spread(xs):
    xs = sorted(x for x in xs if x is not None)
    if not xs:
        return None
    return {"n": len(xs), "median": round(xs[len(xs) // 2], 1), "p95": round(xs[min(len(xs) - 1, int(len(xs) * 0.95))], 1),
            "worst": round(xs[-1], 1)}


def field_text(fr):
    ed = fr.get("edited") or {}
    return next(iter(ed.values()))["v"] if ed else None


def app_inputs(a, since):
    """The field's edits as they reached the app's thread (KIT_TRACE's `trace-in`): (time, length)."""
    out = []
    for line in open(a.err_path, errors="replace"):
        for m in re.finditer(r'\{"event":"trace-in","t":"input"[^{}]*\}', line):
            e = json.loads(m.group(0))
            if e["at"] >= since:
                out.append((e["at"], e.get("n", 0)))
    return out


def analyse(rec, sent, base, inputs):
    frames = sorted(rec["frames"], key=lambda f: f["at"])
    drawn, answered, updates, encodes, views, built, misses = [], [], [], [], [], [], 0
    runs = []
    for i, ((t0, t), _) in enumerate(sent):
        n = len(base) + i + 1
        runs.append(t - t0)
        f = next((f for f in frames if f["at"] >= t0 and (field_text(f) or "") and len(field_text(f)) >= n), None)
        a = next((at for at, k in inputs if at >= t0 and k >= n), None)
        if f is None:
            misses += 1
        else:
            drawn.append(f["at"] - t0)
            updates.append(f.get("update"))
            encodes.append(f.get("encode"))
            views.append(f.get("view"))
            built.append(f.get("built"))
        answered.append(a - t0 if a else None)
    gaps = [b["at"] - a["at"] for a, b in zip(frames, frames[1:])]
    return {"keys": len(sent), "not_drawn": misses, "wtype_run_ms": spread(runs), "key_to_frame_ms": spread(drawn), "key_to_app_ms": spread(answered),
            "frame_update_ms": spread(updates), "frame_view_ms": spread(views), "frame_built": spread(built),
            "frame_encode_ms": spread(encodes), "frames": len(frames),
            "assistive": any(f.get("assistive") for f in frames),
            "frame_gap_ms": spread(gaps)}


def analyse_repeat(rec, t0):
    """A held key: when each new character was first drawn, and the gaps between them."""
    frames = sorted(rec["frames"], key=lambda f: f["at"])
    seen, firsts = 0, []
    for f in frames:
        v = field_text(f)
        if v is not None and len(v) > seen:
            firsts.append((f["at"], len(v) - seen))
            seen = len(v)
    gaps = [b[0] - a[0] for a, b in zip(firsts, firsts[1:])]
    return {"chars": seen, "first_after_press_ms": round(firsts[0][0] - t0, 1) if firsts else None,
            "frames_with_new_chars": len(firsts), "more_than_one_new_char": sum(1 for _, k in firsts if k > 1),
            "gap_ms": spread(gaps), "frame_update_ms": spread([f.get("update") for f in frames])}


def clear_field(kb):
    subprocess.run(["wtype", "-M", "ctrl", "-k", "a", "-m", "ctrl", "-k", "BackSpace"], timeout=10)
    time.sleep(0.4)


def select(a, file):
    """Shows the task in the details pane, brings its answer field into view (below a long
    question it is under the window's edge) and puts the keyboard in it."""
    x, y = centre(a, f"tasks-list-{file}")
    pointer("move", int(x), int(y))
    pointer("click")
    for _ in range(100):
        if find(a.tree(), FIELD):
            break
        time.sleep(0.05)
    time.sleep(0.4)
    fb = find(a.tree(), FIELD)["bounds"]
    sb = find(a.tree(), "tasks-details-scroll")["bounds"]
    if fb[1] + fb[3] > sb[1] + sb[3]:
        a.inspect.call("scroll", id="tasks-details-scroll", y=fb[1] - sb[1] - 120)
        time.sleep(0.5)
    x, y = centre(a, FIELD)
    pointer("move", int(x), int(y))
    pointer("click")
    time.sleep(0.4)


def type_case(a, kb, keys, gap_ms, coll=None):
    clear_field(kb)
    time.sleep(0.3)
    a.inspect.call("lists", record=True)
    since = now()
    sent = []
    for i in range(keys):
        ch = TEXT[i % len(TEXT)]
        t = kb.type(ch)
        sent.append((t, ch))
        time.sleep(max(0, gap_ms - (t[1] - t[0])) / 1000)
    time.sleep(1.5)
    rec = a.inspect.call("lists", record=False)
    r = analyse(rec, sent, "", app_inputs(a, since))
    if coll:
        r["renderer"] = phases(coll.take(since))
        r["renderer"]["seen"] = seen(coll)
    return r


def repeat_case(a, kb):
    clear_field(kb)
    time.sleep(0.3)
    a.inspect.call("lists", record=True)
    t0 = now()
    subprocess.run(["wtype", "-P", "x", "-s", "2000", "-p", "x"], timeout=10)
    time.sleep(1.0)
    rec = a.inspect.call("lists", record=False)
    return analyse_repeat(rec, t0)


def log_counts(a):
    text = open(a.err_path, errors="replace").read()
    reads = re.findall(r"\[tasks\] ((?:[+-]\S+ ?)+)", text)
    return {"batches_read": len(reads), "files_read": sum(len(r.split()) for r in reads)}


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--cases", default="quiet,long,busy,busy-long,fast,repeat")
    ap.add_argument("--keys", type=int, default=40)
    ap.add_argument("--out")
    args = ap.parse_args()
    folder = os.path.join(RUN, "typing-tasks")
    short, long_ = prepare(folder)
    out = {"load_before": loadavg(), "board_files": len(os.listdir(folder))}
    a = App(bundle=BUNDLE, size="1100x760", n=7, cwd=os.path.join(HERE, ".."),
            env={"TASKS_DIR": folder, "TZ": "UTC", "TASK_TOOL": os.path.abspath(TOOL), "KIT_WATCH_NODES": FIELD, "KIT_TRACE": "1", "RUNE_PERF": "1", "RUNE_PERF_SLOW_MS": "0"})
    kb = None
    coll = Collector()
    try:
        a.wait_first_frame()
        a.wait_sockets()
        a.inspect.idle(5)
        time.sleep(0.5)
        x, y = centre(a, "tasks-sidebar-inbox")
        pointer("move", int(x), int(y))
        pointer("click")
        time.sleep(0.5)
        kb = Keyboard()
        for case in args.cases.split(","):
            file = long_ if "long" in case else short
            select(a, file)
            before = log_counts(a)
            t0 = time.time()
            if case.startswith("busy"):
                with Churn(folder, avoid=(short, long_)) as c:
                    time.sleep(1.5)
                    r = type_case(a, kb, args.keys, 80, coll)
                    r["files_rewritten"] = c.written
            elif case == "fast":
                r = type_case(a, kb, args.keys, 40, coll)
            elif case == "repeat":
                r = repeat_case(a, kb)
            else:
                r = type_case(a, kb, args.keys, 80, coll)
            after = log_counts(a)
            r["app_read"] = {k: after[k] - before[k] for k in after}
            r["seconds"] = round(time.time() - t0, 1)
            r["load"] = loadavg()
            r["shown"] = (find(a.tree(), "tasks-details-title") or {}).get("label")
            out[case] = r
            print(json.dumps({case: r}), flush=True)
            time.sleep(1.0)
    finally:
        if kb:
            kb.close()
        a.stop()
        coll.close()
    s = json.dumps(out, indent=1)
    if args.out:
        open(args.out, "w").write(s)
    print(s)


if __name__ == "__main__":
    main()
