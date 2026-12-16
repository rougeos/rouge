"""The switch recorder (apps/canvas/src/recorder.ts): started as open-mac starts the canvas
(`kit-canvas dev` with KIT_CANVAS_SWITCH_LOG), each press that opens another entry writes one line
with every field, a press that changes no entry writes none, a hot update writes a line with its
file, and the file stays under its cap (here 3000 bytes) with one rotation. A path outside the
project is refused.

Run inside a headless session (tests/lib/session.sh), from kit/: test/switches.sh does both.
"""
import json, os, shutil, subprocess, sys, tempfile, time

KIT = os.path.abspath(os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "..", ".."))
sys.path.insert(0, os.path.join(KIT, "tests", "lib"))
from kitapp import Inspect, InspectError  # noqa: E402

NODE = os.environ.get("KIT_NODE", "node")
CLI = os.path.join(KIT, "packages", "canvas", "node", "cli.mjs")
FOLDER = os.path.join(KIT, "packages", "components")
WORK = os.path.join(KIT, "tests", "results", "canvas-switches")
LOG = os.path.join(WORK, "switches.jsonl")
CAP = 3000
FIELDS = {"kind", "time", "from", "to", "input", "handlerMs", "renderMs", "commitMs", "encodeMs", "applyMs",
          "rendererMs", "presentedMs", "longest", "bytes", "ops"}
failures = []


def check(name, ok, detail):
    print(("PASS " if ok else "FAIL ") + name + ": " + json.dumps(detail)[:700], flush=True)
    if not ok:
        failures.append(name)


def walk(n):
    yield n
    for c in n.get("children", []):
        yield from walk(c)


def lines():
    out = []
    for p in (LOG + ".1", LOG):
        if os.path.exists(p):
            out += [json.loads(l) for l in open(p) if l.strip()]
    return out


def start(log, extra=None):
    sock = os.path.join(tempfile.gettempdir(), f"kit-canvas-switches-{os.getpid()}.sock")
    for p in (sock, sock + ".renderer"):
        if os.path.exists(p):
            os.remove(p)
    env = dict(os.environ, KIT_CANVAS_STATE=os.path.join(WORK, "state.json"), KIT_INSPECT=sock, KIT_CANVAS_CONTROL="off",
               RUNE_CPU_FIRST="only", KIT_CANVAS_SWITCH_LOG=log, KIT_CANVAS_SWITCH_LOG_CAP=str(CAP), **(extra or {}))
    env.pop("KIT_TRACE", None)
    err = open(os.path.join(WORK, "canvas.err"), "w")
    p = subprocess.Popen([NODE, CLI, "dev", FOLDER, "--size", "1200x760"], cwd=KIT, env=env,
                         stdout=subprocess.DEVNULL, stderr=err, start_new_session=True)
    ins = Inspect(sock)
    end = time.time() + 60
    while time.time() < end:
        try:
            if any((x.get("id") or "").startswith("entry:") for x in walk(ins.call("tree"))):
                break
        except (OSError, InspectError):
            pass
        if p.poll() is not None:
            raise RuntimeError("canvas exited: " + open(os.path.join(WORK, "canvas.err")).read()[-1500:])
        time.sleep(0.2)
    return p, ins, sock


def stop(p, sock):
    p.terminate()
    try:
        p.wait(10)
    except subprocess.TimeoutExpired:
        os.killpg(p.pid, 9)
        p.wait()
    for x in (sock, sock + ".renderer"):
        if os.path.exists(x):
            os.remove(x)


def idle(ins):
    try:
        ins.call("idle", wait=10, timeout=3)
    except InspectError:
        pass


def press(ins, id):
    ins.call("act", id=id, action="press")
    idle(ins)
    time.sleep(0.6)  # the recorder writes every 250 ms


def selected(ins):
    rows = [x for x in walk(ins.call("tree")) if (x.get("id") or "").startswith("entry:") and "selected" in (x.get("states") or [])]
    return rows[0]["id"][len("entry:"):] if rows else None


def main():
    shutil.rmtree(WORK, ignore_errors=True)
    os.makedirs(WORK)
    p, ins, sock = start(LOG)
    entry = os.path.join(KIT, "packages", "components", "src", "Foundations.canvas.tsx")
    orig = open(entry).read()
    try:
        idle(ins)
        rows = [x["id"] for x in walk(ins.call("tree")) if (x.get("id") or "").startswith("entry:")]
        # With no entry chosen yet, the canvas shows the first one.
        first = selected(ins) or rows[0][len("entry:"):]
        targets = [r for r in rows if r[len("entry:"):] != first][:3]
        # Three presses that open another entry: three lines, each with every field, in order.
        shown = first
        for t in targets:
            press(ins, t)
        got = [x for x in lines() if x.get("kind") == "switch"]
        want = []
        for t in targets:
            want.append({"from": shown, "to": t[len("entry:"):]})
            shown = t[len("entry:"):]
        check("switches.one-line-per-switch", [{"from": x["from"], "to": x["to"]} for x in got] == want, {"want": want, "got": got})
        missing = [sorted(FIELDS - set(x)) for x in got if FIELDS - set(x)]
        check("switches.every-field", got and not missing, {"missing": missing, "first": got[0] if got else None})
        sane = all(x["presentedMs"] > 0 and x["bytes"] > 0 and x["ops"] > 0 and x["longest"] in ("handler", "render", "commit", "encode", "apply", "renderer")
                   and abs(sum(x[k] for k in ("handlerMs", "renderMs", "commitMs", "encodeMs", "applyMs", "rendererMs")) - x["presentedMs"]) < 0.5
                   for x in got)
        check("switches.stages-add-up", sane, got[:1])
        # A press that opens no other entry (the one shown) writes nothing.
        n = len(lines())
        press(ins, targets[-1])
        check("switches.no-line-without-switch", len(lines()) == n, {"before": n, "after": len(lines())})
        # A hot update: one line naming the file saved.
        open(entry, "w").write(orig + "\n// switches.py: a hot update\n")
        time.sleep(3)
        idle(ins)
        time.sleep(0.6)
        hot = [x for x in lines() if x.get("kind") == "hot"]
        check("switches.hot-update-line", any("packages/components/src/Foundations.canvas.tsx" in x.get("files", []) for x in hot), hot)
    finally:
        open(entry, "w").write(orig)
    try:
        # Past the cap: the file is renamed to .1 once, and neither file is over the cap.
        for i in range(16):
            press(ins, rows[i % len(rows)])
        sizes = {os.path.basename(x): os.path.getsize(x) for x in (LOG, LOG + ".1") if os.path.exists(x)}
        check("switches.cap-holds", len(sizes) == 2 and all(s <= CAP for s in sizes.values()), sizes)
        check("switches.no-other-files", sorted(f for f in os.listdir(WORK) if f.startswith("switches")) == ["switches.jsonl", "switches.jsonl.1"], os.listdir(WORK))
    finally:
        stop(p, sock)
    # A path outside the project is refused with one line, and nothing is written there.
    outside = os.path.join(tempfile.mkdtemp(prefix="kit-switches-outside-"), "switches.jsonl")
    p, ins, sock = start(outside)
    try:
        idle(ins)
        rows = [x["id"] for x in walk(ins.call("tree")) if (x.get("id") or "").startswith("entry:")]
        press(ins, rows[1])
        press(ins, rows[2])
    finally:
        stop(p, sock)
    err = open(os.path.join(WORK, "canvas.err")).read()
    check("switches.outside-refused", not os.path.exists(outside) and "outside the project" in err, {"exists": os.path.exists(outside), "stderr": err[-300:]})
    shutil.rmtree(os.path.dirname(outside), ignore_errors=True)
    print(f"{len(failures)} failures" + (": " + ", ".join(failures) if failures else ""))
    sys.exit(1 if failures else 0)


main()
