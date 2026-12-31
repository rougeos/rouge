"""The conformance groups of the canvas (run.py): canvas, clean-install, canvas-control, scroll-record, redraw, fixture-switch, sidebar."""
import json, os, re, subprocess, time

from kitapp import NODE, RESULTS, RUN, find, ids, loadavg, pointer, window_rect  # noqa: E402
from verdicts import check


def t_canvas():
    """The canvas (apps/canvas): `kit-canvas snapshot` renders every entry of its own in light and
    dark with none failing, and an entry that throws makes it fail while the others still render."""
    import shutil, tempfile
    kit = os.path.abspath(os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", ".."))
    cli = os.path.join(kit, "packages", "canvas", "node", "cli.mjs")
    out = os.path.join(RESULTS, "canvas")
    shutil.rmtree(out, ignore_errors=True)
    t = time.time()
    p = subprocess.run([NODE, cli, "snapshot", os.path.join(kit, "apps", "canvas"), "--out", out], cwd=kit, capture_output=True, text=True, timeout=300)
    idx = json.load(open(os.path.join(out, "index.json"))) if os.path.exists(os.path.join(out, "index.json")) else {}
    shots = [r for r in idx.get("results", []) if os.path.exists(os.path.join(out, r["light"])) and os.path.exists(os.path.join(out, r["dark"]))]
    check("canvas.snapshot", p.returncode == 0 and idx.get("entries", 0) >= 10 and idx.get("failed") == 0 and len(shots) == idx.get("entries"),
          {"exit": p.returncode, "entries": idx.get("entries"), "failed": idx.get("failed"), "ms_per_entry": idx.get("msPerEntry"),
           "s": round(time.time() - t, 1), "stderr": "" if p.returncode == 0 else p.stderr[-600:]})
    broken = tempfile.mkdtemp(prefix="canvas-broken-")
    try:
        shutil.copy(os.path.join(kit, "tests", "conformance", "fixtures", "broken.canvas.txt"), os.path.join(broken, "broken.canvas.tsx"))
        bout = os.path.join(broken, "out")
        p = subprocess.run([NODE, cli, "snapshot", broken, "--out", bout], cwd=kit, capture_output=True, text=True, timeout=120)
        idx = json.load(open(os.path.join(bout, "index.json"))) if os.path.exists(os.path.join(bout, "index.json")) else {}
        res = {r["title"]: r for r in idx.get("results", [])}
        err = (res.get("Throws") or {}).get("error") or ""
        check("canvas.throwing-entry", p.returncode != 0 and idx.get("failed") == 1 and "throws on purpose" in err
              and res.get("Fine", {}).get("error") is None,
              {"exit": p.returncode, "failed": idx.get("failed"), "error": err[:120]})
    finally:
        shutil.rmtree(broken, ignore_errors=True)
    # A picture is taken once the entry is at rest (T2448): what this entry draws to its measured size
    # comes 600 ms after it was told the size.
    late = tempfile.mkdtemp(prefix="canvas-late-")
    try:
        shutil.copy(os.path.join(kit, "tests", "conformance", "fixtures", "late.canvas.txt"), os.path.join(late, "late.canvas.tsx"))
        lout = os.path.join(late, "out")
        p = subprocess.run([NODE, cli, "snapshot", late, "--out", lout], cwd=kit, capture_output=True, text=True, timeout=120)
        trees = [open(os.path.join(lout, f)).read() for f in os.listdir(lout) if f.endswith(".tree.json")] if os.path.exists(lout) else []
        check("canvas.late-entry", p.returncode == 0 and len(trees) == 1 and '"late-text"' in trees[0],
              {"exit": p.returncode, "trees": len(trees), "drawn": bool(trees) and '"late-text"' in trees[0]})
    finally:
        shutil.rmtree(late, ignore_errors=True)
    # The pictures that an entry draws itself are waited for, and named as missing where they do not come (T2523).
    drawing = tempfile.mkdtemp(prefix="canvas-drawing-")
    try:
        shutil.copy(os.path.join(kit, "tests", "conformance", "fixtures", "drawing.canvas.txt"), os.path.join(drawing, "drawing.canvas.tsx"))
        dout = os.path.join(drawing, "out")
        p = subprocess.run([NODE, cli, "snapshot", drawing, "--out", dout], cwd=kit, capture_output=True, text=True, timeout=120)
        idx = json.load(open(os.path.join(dout, "index.json"))) if os.path.exists(os.path.join(dout, "index.json")) else {}
        errors = {r["title"]: r.get("error") for r in idx.get("results", [])}
        tree = os.path.join(dout, "drawing--draws-itself.tree.json")
        drawn = os.path.exists(tree) and '"all-drawn"' in open(tree).read()
        told = {"exit": p.returncode, "drawn": drawn, "errors": errors, "stderr": "" if errors else p.stderr[-600:]}
        check("canvas.draws-itself", drawn and errors.get("Draws itself", "none") is None, told)
        check("canvas.pictures-that-never-come", p.returncode != 0 and idx.get("failed") == 2 and "not all there after" in (errors.get("Never done") or "")
              and "not drawn: tooLarge" in (errors.get("Too large") or "") and "[snapshot] FAIL Drawing / Never done" in p.stderr, told)
    finally:
        shutil.rmtree(drawing, ignore_errors=True)


def lock_entries(copy):
    """yarn.lock's entries, {resolution: the whole entry}."""
    with open(os.path.join(copy, "yarn.lock")) as f:
        blocks = f.read().split("\n\n")
    return {m[1]: b.strip() for b in blocks if (m := re.search(r'^  resolution: "([^"]+)"$', b, re.M))}


def t_clean_install():
    """A clean install loads every entry: a copy of the workspace (the repository's package.json,
    its lock, kit/ and apps/) without node_modules, `yarn install --immutable` from the lock file, then a canvas
    snapshot of kit/ and apps/ with no entry file failing to load and no entry failing. (The lock
    file once did not know two workspace packages: a clean install did not link them and every
    component entry failed to load, silently.) Every entry file is loaded, and the first entry of
    each is drawn (`--one-per-file`, T418): the pictures job draws them all, and drawing all 291
    here in light and dark took 118 to 158 s of the job that most often ends a run last. In the
    copy, an app is first created under apps/ (`kit-react create`) and installed (`yarn install`),
    as an app of ours is: the install adds exactly its own entry to the lock, and its entry file
    loads and is drawn with the rest (T244)."""
    import shutil
    kit = os.path.abspath(os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", ".."))
    top = os.path.dirname(kit)
    work = os.path.join(RESULTS, "clean-install")
    copy = os.path.join(work, "rouge")
    shutil.rmtree(work, ignore_errors=True)
    skip = {"node_modules", "target", "build", "results", "run", "dist", ".git"}  # run: live sockets
    os.makedirs(copy)
    for f in ("package.json", "yarn.lock", ".yarnrc.yml"):
        shutil.copy(os.path.join(top, f), copy)
    shutil.copytree(os.path.join(top, ".yarn", "releases"), os.path.join(copy, ".yarn", "releases"))
    os.makedirs(os.path.join(copy, "tools"))
    shutil.copy(os.path.join(top, "tools", "yarn"), os.path.join(copy, "tools"))
    for d in ("kit", "apps") + ("desktop/apps", "tools/tasks", "tools/website-shots"):
        if os.path.isdir(os.path.join(top, d)):
            shutil.copytree(os.path.join(top, d), os.path.join(copy, d), symlinks=True, ignore=lambda _, names: [n for n in names if n in skip])
    os.symlink(os.path.join(kit, "target"), os.path.join(copy, "kit", "target"))  # the native module, built
    t = time.time()
    p = subprocess.run([os.path.join(copy, "tools", "yarn"), "install", "--immutable"], cwd=copy, capture_output=True, text=True, timeout=300)
    ci_s = round(time.time() - t, 1)
    if p.returncode != 0:
        check("clean-install", False, {"step": "yarn install --immutable", "exit": p.returncode, "stderr": (p.stdout + p.stderr)[-600:]})
        return
    cli = os.path.join(copy, "kit", "packages", "cli", "node", "cli.mjs")
    sibling = os.path.join(copy, "apps", "clean-install-sibling")
    before = lock_entries(copy)
    t = time.time()
    p = subprocess.run([NODE, cli, "create", sibling, "--id", "com.rougeos.CleanInstallSibling", "--name", "Clean Install Sibling"], cwd=copy, capture_output=True, text=True, timeout=60)
    if p.returncode == 0:
        p = subprocess.run([os.path.join(copy, "tools", "yarn"), "install", "--no-immutable"], cwd=copy, capture_output=True, text=True, timeout=300)
    install_s = round(time.time() - t, 1)
    after = lock_entries(copy)
    added = sorted(set(after) - set(before))
    changed = sorted(k for k in before if after.get(k) != before[k])
    linked = os.path.realpath(os.path.join(copy, "node_modules", "@rouge-apps", "clean-install-sibling")) == os.path.realpath(sibling)
    check("clean-install.sibling", p.returncode == 0 and added == ["@rouge-apps/clean-install-sibling@workspace:apps/clean-install-sibling"]
          and not changed and linked,
          {"exit": p.returncode, "install_s": install_s, "added": added, "changed": changed[:5], "linked": linked,
           "stderr": "" if p.returncode == 0 else (p.stdout + p.stderr)[-600:]})
    out = os.path.join(work, "out")
    t = time.time()
    p = subprocess.run([NODE, os.path.join(copy, "kit", "packages", "canvas", "node", "cli.mjs"), "snapshot", os.path.join(copy, "kit"), os.path.join(copy, "apps"),
                        "--out", out, "--scale", "1", "--one-per-file"], cwd=os.path.join(copy, "kit"), capture_output=True, text=True, timeout=420)
    idx = json.load(open(os.path.join(out, "index.json"))) if os.path.exists(os.path.join(out, "index.json")) else {}
    siblings = [r["title"] for r in idx.get("results", []) if r.get("group") == "Apps/Clean Install Sibling" and r.get("file", "").startswith("clean-install-sibling/")]
    check("clean-install", p.returncode == 0 and idx.get("entries", 0) >= 20 and not idx.get("fileErrors") and idx.get("failed") == 0 and len(siblings) >= 1,
          {"npm_ci_s": ci_s, "snapshot_s": round(time.time() - t, 1), "entries": idx.get("entries"), "failed": idx.get("failed"),
           "sibling_entries": len(siblings), "fileErrors": idx.get("fileErrors"), "stderr": "" if p.returncode == 0 else p.stderr[-600:]})
    shutil.rmtree(work, ignore_errors=True)


def t_canvas_control():
    """The canvas's control API (apps/canvas/AGENTS.md): a headless canvas answers every request
    (canvas-control.mjs prints one check per line)."""
    here = os.path.dirname(os.path.abspath(__file__))
    p = subprocess.run([NODE, os.path.join(here, "canvas-control.mjs")], capture_output=True, text=True, timeout=300)
    # The waits that ran out on the way (packages/canvas/node/control/waits.mjs), for the job's summary.
    for line in p.stderr.splitlines():
        if line.startswith("WAIT "):
            print(line, flush=True)
    seen = 0
    for line in p.stdout.splitlines():
        try:
            r = json.loads(line)
        except ValueError:
            continue
        seen += 1
        check(r["name"], r["ok"], r.get("detail", {}))
    if p.returncode != 0 and seen == 0:
        check("canvas-control", False, {"exit": p.returncode, "stderr": p.stderr[-600:]})


def t_scroll_record():
    """The scroll recorder in the canvas, started as the owner starts it (dev mode on kit/ with
    KIT_SCROLL_RECORD) with "Glide and stretch" opened from the sidebar: a fling over each of its
    two lists must leave scroll events (`ev`), drawn frames with the offsets of both (`fr`) and
    every frame the window ended (`enc`) in the recording
    (crates/backend-rune/src/scroll_record.rs). The display's refresh rate and present times
    (`enc`'s `hz`, `pr`) are reported, not required: a headless session has neither; macOS
    gives both."""
    import shutil, signal
    kit = os.path.abspath(os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", ".."))
    run = os.path.join(RUN, "scroll-record")
    KEYS = ("scroll-long", "scroll-short")
    shutil.rmtree(run, ignore_errors=True)
    os.makedirs(run)
    sock = os.path.join(run, "inspect.sock")
    rec = os.path.join(run, "rec.jsonl")
    env = dict(os.environ, KIT_SCROLL_RECORD=rec, KIT_CANVAS_DARK="0", KIT_INSPECT=sock, XDG_STATE_HOME=os.path.join(run, "state"))
    p = subprocess.Popen([NODE, os.path.join(kit, "packages", "canvas", "node", "cli.mjs"), "dev", kit],
                         cwd=kit, env=env, stdout=open(os.path.join(run, "canvas.log"), "w"), stderr=subprocess.STDOUT, start_new_session=True)
    from kitapp import line_call
    call = lambda op, **kw: line_call(sock, dict(op=op, **kw), 10)

    def nodes(n, acc):
        for c in n if isinstance(n, list) else [n]:
            acc.append(c)
            nodes(c.get("children") or [], acc)
        return acc
    try:
        entry = None
        for _ in range(600):
            try:
                all_ = nodes(call("tree").get("ok") or [], [])
                entry = next((n for n in all_ if str(n.get("id", "")).startswith("entry:") and (n.get("label") or "").endswith("Glide and stretch")), None)
                if entry:
                    break
            except Exception:
                pass
            time.sleep(0.1)
        call("act", id=entry["id"], action="press")
        lists = {}
        for _ in range(100):
            time.sleep(0.1)
            try:
                all_ = nodes(call("tree").get("ok") or [], [])
            except Exception:
                continue
            lists = {k: next((n for n in all_ if str(n.get("id", "")).endswith(k)), None) for k in KEYS}
            if all(lists.values()):
                break
        o = window_rect(p.pid)
        for k, n in lists.items():
            b = n["bounds"]
            pointer("move", int(o["x"] + b[0] + b[2] / 2), int(o["y"] + b[1] + b[3] / 2))
            time.sleep(0.3)
            pointer("swipe", 240, 6, 8)
            time.sleep(2.0)
        time.sleep(0.5)
        lines = [json.loads(l) for l in open(rec)] if os.path.exists(rec) else []
        kinds = {}
        for l in lines:
            kinds[l["k"]] = kinds.get(l["k"], 0) + 1
        both = [l for l in lines if l["k"] == "fr" and set(KEYS) <= set(l.get("y", {}))]
        moved = {k: max((abs(l["y"][k]) for l in both), default=0) for k in KEYS}
        hz = [l["hz"] for l in lines if l["k"] == "enc" and l.get("hz")]
        ok = kinds.get("ev", 0) > 0 and len(both) > 0 and all(v > 0 for v in moved.values()) and kinds.get("enc", 0) > 0
        check("canvas.scroll-record", ok, {"kinds": kinds, "fr_with_all": len(both), "moved": moved, "hz": hz[-1] if hz else None,
                                           "keys": [l["found"] for l in lines if l["k"] == "keys"][-1:]})
    finally:
        os.killpg(p.pid, signal.SIGTERM)
        p.wait(10)


REDRAW_ENTRY = """import { entry } from "@rouge-kit/canvas";

const ROWS = Array.from({ length: 40 }, (_, i) => i);

export const Redraw = entry("Redraw", () => (
  <view className="flex flex-col gap-2 h-64">
    <text testID="redraw-version" className="text-sm">Version 1</text>
    <scroll testID="redraw-list" className="grow min-h-0">
      <view className="flex flex-col">
        {ROWS.map((i) => <text key={i} className="h-7 text-sm">Row {i}</text>)}
      </view>
    </scroll>
  </view>
), { size: [240, 300] });
"""


def t_redraw():
    """Changes reach the screen with no input: in the canvas's real window (on macOS opened
    behind, never clicked, as open-mac --background does), an inspect scroll is drawn within three
    frames and 250 ms, and a hot update of the shown entry is in the committed tree (which only a
    frame commits) within 2 s of the save. Runs on Linux in the sway session and on macOS as is.
    On macOS a window covered whole draws nothing until it is uncovered, then at once."""
    import shutil, signal, tempfile
    kit = os.path.abspath(os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", ".."))
    run = os.path.join(RUN, "redraw")
    shutil.rmtree(run, ignore_errors=True)
    os.makedirs(run)
    # Not under tests/ (dev mode does not watch it); inside kit/ so the entry resolves the
    # workspace's packages; build/ is ignored by git.
    os.makedirs(os.path.join(kit, "build"), exist_ok=True)
    scratch = tempfile.mkdtemp(prefix="redraw-", dir=os.path.join(kit, "build"))
    src = os.path.join(scratch, "redraw.canvas.tsx")
    open(src, "w").write(REDRAW_ENTRY)
    sock = os.path.join(run, "inspect.sock")
    rec = os.path.join(run, "rec.jsonl")
    env = dict(os.environ, KIT_SCROLL_RECORD=rec, KIT_SCROLL_RECORD_KEYS="redraw-list", KIT_CANVAS_DARK="0", KIT_INSPECT=sock,
               RUNE_OPEN_INACTIVE="1", XDG_STATE_HOME=os.path.join(run, "state"))
    p = subprocess.Popen([NODE, os.path.join(kit, "packages", "canvas", "node", "cli.mjs"), "dev", scratch],
                         cwd=kit, env=env, stdout=open(os.path.join(run, "canvas.log"), "w"), stderr=subprocess.STDOUT, start_new_session=True)
    from kitapp import line_call
    call = lambda op, **kw: line_call(sock, dict(op=op, **kw), 10)

    def nodes():
        acc, stack = [], [call("tree").get("ok") or []]
        while stack:
            n = stack.pop()
            for c in n if isinstance(n, list) else [n]:
                acc.append(c)
                stack.append(c.get("children") or [])
        return acc

    def lines(k):
        return [json.loads(l) for l in open(rec) if f'"k":"{k}"' in l] if os.path.exists(rec) else []
    seen = {}
    try:
        entry = None
        for _ in range(600):
            try:
                entry = next((n for n in nodes() if str(n.get("id", "")).startswith("entry:") and (n.get("label") or "").endswith("Redraw")), None)
                if entry:
                    break
            except Exception:
                pass
            time.sleep(0.1)
        call("act", id=entry["id"], action="press")
        for _ in range(100):
            if any(n.get("id") == "redraw-list" for n in nodes()):
                break
            time.sleep(0.1)
        time.sleep(0.5)
        # An inspect scroll: drawn within three frames.
        enc0 = max((e["seq"] for e in lines("enc")), default=0)
        t0 = time.time()
        call("scroll", id="redraw-list", y=40.0)
        fr = None
        while time.time() - t0 < 2.0 and not fr:
            fr = next((f for f in lines("fr") if f["enc"] > enc0 and f["y"].get("redraw-list") == 40.0), None)
            time.sleep(0.01)
        seen["scroll"] = {"ms": round((time.time() - t0) * 1000), "frames": fr["enc"] - enc0 if fr else None}
        # A hot update: in the committed tree within 2 s of the save.
        open(src, "w").write(REDRAW_ENTRY.replace("Version 1", "Version 2"))
        t0 = time.time()
        shown = False
        while time.time() - t0 < 5.0 and not shown:
            try:
                shown = any((n.get("label") or "") == "Version 2" for n in nodes())
            except Exception:
                pass
            time.sleep(0.02)
        seen["hot_update"] = {"ms": round((time.time() - t0) * 1000) if shown else None}
        log = open(os.path.join(run, "canvas.log")).read()
        seen["hmr"] = [json.loads(l).get("saveToFrameMs") for l in log.splitlines() if '"hmr"' in l and l.startswith("{")]
        ok = (seen["scroll"]["frames"] is not None and seen["scroll"]["frames"] <= 3 and seen["scroll"]["ms"] <= 250
              and seen["hot_update"]["ms"] is not None and seen["hot_update"]["ms"] <= 2000)
        check("canvas.redraw", ok, seen)
    finally:
        os.killpg(p.pid, signal.SIGTERM)
        p.wait(10)
        shutil.rmtree(scratch, ignore_errors=True)


FIXTURE_ENTRIES = """import { entry } from "@rouge-kit/canvas";
import { useLiveQuery } from "@rouge-kit/live-query";

function Rows() {
  const rows = useLiveQuery<{ id: number; v: string }>("SELECT id, v FROM t ORDER BY id", [], ["t"]);
  return <view className="flex flex-col">{rows.map((r) => <text key={r.id} testID={`fx-row-${r.id}`} className="h-7 text-sm">{r.v}</text>)}</view>;
}

export const Plain = entry("Plain", () => <text testID="fx-plain" className="text-sm">Plain</text>, { size: [240, 200] });
export const WithDb = entry("With a database", () => <Rows />, {
  size: [240, 200],
  db: "CREATE TABLE t (id INTEGER PRIMARY KEY, v TEXT); WITH RECURSIVE n(i) AS (SELECT 1 UNION ALL SELECT i + 1 FROM n WHERE i < 5000) INSERT INTO t (v) SELECT printf('Row %d', i) FROM n;",
});
"""


def t_fixture_switch():
    """Switching to a canvas entry with a fixture database (D70): the database is made in the same
    pass as the switch, so the first frame that no longer shows the old entry already shows the
    new entry's rows; no frame in between (an empty stage or a "preparing" text). Sampled with the
    inspect interface's `drawn` and the frame counter, every frame of the switch seen."""
    import shutil, signal, tempfile
    kit = os.path.abspath(os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", ".."))
    run = os.path.join(RUN, "fixture-switch")
    shutil.rmtree(run, ignore_errors=True)
    os.makedirs(run)
    os.makedirs(os.path.join(kit, "build"), exist_ok=True)
    scratch = tempfile.mkdtemp(prefix="fixture-switch-", dir=os.path.join(kit, "build"))
    open(os.path.join(scratch, "fixture.canvas.tsx"), "w").write(FIXTURE_ENTRIES)
    sock = os.path.join(run, "inspect.sock")
    env = dict(os.environ, KIT_CANVAS_DARK="0", KIT_INSPECT=sock, XDG_STATE_HOME=os.path.join(run, "state"))
    p = subprocess.Popen([NODE, os.path.join(kit, "packages", "canvas", "node", "cli.mjs"), "dev", scratch],
                         cwd=kit, env=env, stdout=open(os.path.join(run, "canvas.log"), "w"), stderr=subprocess.STDOUT, start_new_session=True)
    from kitapp import line_call
    call = lambda op, **kw: line_call(sock, dict(op=op, **kw), 10).get("ok")

    def entries():
        acc, stack = [], [call("tree") or []]
        while stack:
            n = stack.pop()
            for c in n if isinstance(n, list) else [n]:
                acc.append(c)
                stack.append(c.get("children") or [])
        return {(n.get("label") or ""): n["id"] for n in acc if str(n.get("id", "")).startswith("entry:")}
    try:
        ids = {}
        for _ in range(600):
            try:
                ids = entries()
                if any(k.endswith("With a database") for k in ids):
                    break
            except Exception:
                pass
            time.sleep(0.1)
        plain = next(v for k, v in ids.items() if k.endswith("Plain"))
        withdb = next(v for k, v in ids.items() if k.endswith("With a database"))
        rounds = []
        for _ in range(3):
            call("act", id=plain, action="press")
            call("idle", timeout=5)
            time.sleep(0.3)
            f0 = call("frames")
            call("act", id=withdb, action="press")
            t0, samples = time.time(), []
            while time.time() - t0 < 3:
                f = call("frames")
                d = call("drawn", ids=["fx-plain", "fx-row-1"])
                samples.append((f, bool(d.get("fx-plain")), bool(d.get("fx-row-1"))))
                if d.get("fx-row-1") and samples[-1][0] > f0 + 1:
                    break
            # Every sample shows the old entry or the new one's rows, never neither; and the
            # frame counter never moved by more than one between samples, so no frame went unseen.
            between = [s for s in samples if not s[1] and not s[2]]
            gaps = [b[0] - a[0] for a, b in zip(samples, samples[1:]) if b[0] - a[0] > 1]
            first = next((s[0] - f0 for s in samples if s[2]), None)
            rounds.append({"samples": len(samples), "frames_to_rows": first, "neither": len(between), "unseen_frame_gaps": gaps,
                           "ms": round((time.time() - t0) * 1000)})
        ok = all(r["neither"] == 0 and r["frames_to_rows"] is not None and not r["unseen_frame_gaps"] for r in rounds)
        check("canvas.fixture-switch-one-frame", ok, rounds)
    finally:
        os.killpg(p.pid, signal.SIGTERM)
        p.wait(10)
        shutil.rmtree(scratch, ignore_errors=True)


def frame_work(path):
    """Where each frame's time went while a list moved, from the renderer's frame log (written
    only by a native module built with the `frame-profile` feature; None without one): per burst
    of frames (split at gaps over 400 ms; bursts under 10 frames skipped), the frame's total work
    and its painting stages, median and slowest, in ms."""
    if not os.path.exists(path):
        return None
    fr = []
    for line in open(path):
        try:
            f = json.loads(line)
        except ValueError:
            continue
        if "t" in f and "total" in f:
            fr.append(f)
    ms = lambda v: (v or 0) / 1e6
    bursts, cur = [], []
    for f in fr:
        end = ms(f["t"]) + ms(f["total"])
        if cur and end - cur[-1][0] > 400:
            bursts.append(cur); cur = []
        cur.append((end, f))
    if cur:
        bursts.append(cur)
    out = []
    for b in bursts:
        if len(b) < 10:
            continue
        row = {"frames": len(b)}
        for k in ("total", "paint", "upload", "encode", "submit", "acquire", "present", "layout", "commit"):
            v = sorted(ms(f.get(k)) for _, f in b)
            row[k] = [round(v[len(v) // 2], 1), round(v[-1], 1)]
        row["over_budget"] = sum(1 for _, f in b if ms(f.get("total")) > 1000 / 60)
        out.append(row)
    return out


def group_cpu(pgid):
    """Linux: CPU time (ms) of every thread of the processes in a process group, by thread name
    (summed over threads of the same name); {} elsewhere."""
    out = {}
    if not os.path.isdir("/proc"):
        return out
    hz = os.sysconf("SC_CLK_TCK")
    for pid in os.listdir("/proc"):
        if not pid.isdigit():
            continue
        try:
            st = open(f"/proc/{pid}/stat").read()
            if int(st.rsplit(")", 1)[1].split()[2]) != pgid:
                continue
            for tid in os.listdir(f"/proc/{pid}/task"):
                t = open(f"/proc/{pid}/task/{tid}/stat").read()
                name = t[t.index("(") + 1:t.rindex(")")]
                f = t.rsplit(")", 1)[1].split()
                out[name] = out.get(name, 0) + (int(f[11]) + int(f[12])) * 1000 / hz
        except (OSError, ValueError, IndexError):
            continue
    return out


def t_sidebar():
    """Scrolling the canvas's sidebar with the pointer resting on its rows (the owner's report of
    missed frames): two flings of the entry list, down and back, in dev mode on kit/. Scrolling
    is the drawing thread's alone: no event reaches JavaScript and no batch comes back while the
    list moves (KIT_TRACE's trace-in and trace-batch lines). Frames drawn against due at 60 Hz
    (the inspect frame counter, read every 5 ms) are reported, not required: they depend on the
    machine (the Linux build machine paints on the CPU; the macOS test VM missed 0 to 2 of about
    125 per fling, idle or loaded). On Linux each fling also reports its threads' CPU time, and
    per frame drawn, and the test session's compositor's; with a native module built with `frame-profile` on the GPU painter,
    frame_work says how long each frame's work took by stage (frame_work(); the CPU painter
    writes no frame log)."""
    import shutil, signal
    kit = os.path.abspath(os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", ".."))
    run = os.path.join(RUN, "sidebar")
    shutil.rmtree(run, ignore_errors=True)
    os.makedirs(run)
    sock = os.path.join(run, "inspect.sock")
    frames_log = os.path.join(run, "frames.jsonl")
    env = dict(os.environ, KIT_TRACE="1", KIT_CANVAS_DARK="0", KIT_INSPECT=sock, XDG_STATE_HOME=os.path.join(run, "state"),
               RUNE_FRAME_LOG=frames_log)
    logp = os.path.join(run, "canvas.log")
    p = subprocess.Popen([NODE, os.path.join(kit, "packages", "canvas", "node", "cli.mjs"), "dev", kit],
                         cwd=kit, env=env, stdout=open(logp, "w"), stderr=subprocess.STDOUT, start_new_session=True)

    class A:  # what kitapp.centre needs
        pass
    a = A(); a.p = p
    from kitapp import line_call
    call = lambda op, **kw: line_call(sock, dict(op=op, **kw), 10)
    try:
        tree = None
        for _ in range(600):
            try:
                tree = call("tree").get("ok")
                if tree and re.search(r"\d+ of \d+ entries", json.dumps(tree)):
                    break
            except (OSError, ValueError):  # the canvas not answering yet, or half an answer
                pass
            time.sleep(0.1)
        list_node = find(tree, "canvas-list")
        o = window_rect(p.pid)
        b = list_node["bounds"]
        x, y = o["x"] + b[0] + b[2] / 2, o["y"] + b[1] + b[3] / 2
        pointer("move", int(x), int(y))
        time.sleep(1.0)
        before = open(logp).read().count("\n")
        samples, late, flings = [], [], []
        # The test session's compositor (tests/lib/session.sh), its own process group.
        try:
            compositor = int(open(os.path.join(os.environ.get("SESS_STATE", ""), "sway.pid")).read())
        except (OSError, ValueError):
            compositor = None
        for px in (240, -240):
            t0 = time.time()
            cpu0 = group_cpu(p.pid)
            comp0 = sum(group_cpu(compositor).values()) if compositor else 0
            pointer("swipe", px, 6, 8)
            s = []
            while time.time() - t0 < 2.5:
                s.append((time.time(), call("frames")["ok"]))
                time.sleep(0.005)
            # The motion: from the first frame after the swipe to the last one.
            moving = [s[i] for i in range(1, len(s)) if s[i][1] != s[i - 1][1]]
            if len(moving) < 2:
                flings.append({"frames": len(moving)}); continue
            span = moving[-1][0] - moving[0][0]
            drawn = moving[-1][1] - moving[0][1]
            due = round(span * 60)
            gaps = [moving[i][0] - moving[i - 1][0] for i in range(1, len(moving))]
            cpu = group_cpu(p.pid)
            busy = sorted(((round(v - cpu0.get(k, 0)), k) for k, v in cpu.items()), reverse=True)
            fling = {"drawn": drawn, "due": due, "ms": round(span * 1000), "longest_gap_ms": round(max(gaps) * 1000, 1)}
            if busy:
                # The 2.5 s window's CPU by thread (the fling and its tail), and per frame drawn.
                fling["cpu_ms_by_thread"] = {k: v for v, k in busy[:5] if v > 0}
                fling["cpu_ms_per_frame"] = {k: round(v / max(drawn, 1), 1) for v, k in busy[:3] if v > 0}
            if compositor:
                fling["compositor_cpu_ms"] = round(sum(group_cpu(compositor).values()) - comp0)
            flings.append(fling)
            time.sleep(0.5)
        lines = open(logp).read().splitlines()[before:]
        js = [l for l in lines if '"trace-in"' in l or '"trace-batch"' in l]
        ok = all(f.get("drawn", 0) >= 10 for f in flings) and not js
        check("canvas.sidebar-scroll", ok, {"flings": flings, "frame_work": frame_work(frames_log), "javascript": js[:5], "load": loadavg()})
    finally:
        os.killpg(p.pid, signal.SIGTERM)
        p.wait(10)
