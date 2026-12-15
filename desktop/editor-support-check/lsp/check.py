"""Drive rust-analyzer over LSP against the Dioxus spike's demo files and record
what an editor would get inside `rsx!`, inside `tw!("...")`, and (as a baseline)
in ordinary Rust in the same files.

    python3 -I lsp/check.py WORKSPACE OUT_DIR [--phases all|completion,hover,...]

WORKSPACE is a scratch copy of the Dioxus spike's workspace with the style
spike's crates added as members (see README.md). Files in it are edited and put
back; never point this at a checkout you care about.
"""
import json
import os
import subprocess
import sys
import time

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from lsp import Client, pos_of, uri  # noqa: E402

WS = os.path.abspath(sys.argv[1])
OUT = os.path.abspath(sys.argv[2])
PHASES = sys.argv[4].split(",") if len(sys.argv) > 4 and sys.argv[3] == "--phases" else ["all"]
os.makedirs(OUT, exist_ok=True)

B = os.path.join(WS, "crates/demo/src/basics.rs")
T = os.path.join(WS, "crates/demo/src/tasks.rs")
S = os.path.join(WS, "crates/style-demo/src/screen.rs")
X = os.path.join(WS, "crates/demo/src/builder.rs")   # the no-macro baseline, see builder_baseline.rs
CUR = "‸"  # cursor marker in replacement text

def want(phase):
    return "all" in PHASES or phase in PHASES

def dump(name, data):
    with open(os.path.join(OUT, name), "w", encoding="utf-8") as f:
        json.dump(data, f, indent=1, ensure_ascii=False)

def rss(pid):
    out = {}
    pids = [str(pid)] + subprocess.run(["pgrep", "-P", str(pid)], capture_output=True, text=True).stdout.split()
    for p in pids:
        try:
            st = open(f"/proc/{p}/status").read()
            name = open(f"/proc/{p}/comm").read().strip()
        except OSError:
            continue
        d = {l.split(":")[0]: l.split(":")[1].strip() for l in st.splitlines() if l.startswith(("VmRSS", "VmHWM"))}
        out[f"{name}[{p}]"] = d
    return out

# --- start -----------------------------------------------------------------
env = dict(os.environ)
env.setdefault("CARGO_BUILD_JOBS", "2")
env["RA_LOG"] = env.get("RA_LOG", "warn")
cfg = {
    "cargo": {"buildScripts": {"enable": True}, "allTargets": True},
    "procMacro": {"enable": True},
    "checkOnSave": True,
    "check": {"command": "check"},
    "cachePriming": {"enable": True, "numThreads": 2},
    "numThreads": 2,
    "diagnostics": {"enable": True, "experimental": {"enable": os.environ.get("RA_EXPERIMENTAL") == "1"}},
}
t_start = time.monotonic()
c = Client(["rust-analyzer"], WS, init_options=cfg, env=env, log_path=os.environ.get("RA_LOG_PATH", os.path.join(OUT, "rust-analyzer.log")))
SUITE = os.environ.get("SUITE", "rsx")
for f in ((X,) if SUITE == "builder" else (B, T, S)):
    if os.path.exists(f):
        c.open(f)
q = c.quiescent(timeout=2400)
t_quiet = time.monotonic()

def wait_checks_idle(since, timeout):
    """Wait until every progress begun after `since` whose title mentions check has ended."""
    end = time.monotonic() + timeout
    seen = False
    while time.monotonic() < end:
        running = [k for k, v in c.progress.items() if v[1] >= since and "check" in (v[0] or "").lower() and v[2] is None]
        done = [k for k, v in c.progress.items() if v[1] >= since and "check" in (v[0] or "").lower() and v[2] is not None]
        if done:
            seen = True
        if seen and not running:
            return True
        time.sleep(0.2)
    return False

# Let the initial flycheck finish too (it shares the target directory).
initial_check_done = wait_checks_idle(t_start, 2400)
t_ready = time.monotonic()
startup = {
    "quiescent_after_s": round(t_quiet - t_start, 1) if q else None,
    "initial_cargo_check_done_after_s": round(t_ready - t_start, 1) if initial_check_done else None,
    "progress": {k: {"title": v[0], "begin_s": round(v[1] - t_start, 1),
                     "end_s": round(v[2] - t_start, 1) if v[2] else None} for k, v in c.progress.items()},
    "memory_after_ready": rss(c.proc.pid),
}
dump("startup.json", startup)
print("startup", json.dumps({k: startup[k] for k in ("quiescent_after_s", "initial_cargo_check_done_after_s")}), flush=True)

originals = {f: c.texts[f] for f in c.texts}

def apply(f, old, new):
    text = originals[f]
    assert text.count(old) >= 1, (f, old)
    text = text.replace(old, new, 1)
    cursor = None
    if CUR in text:
        i = text.index(CUR)
        text = text.replace(CUR, "", 1)
        line = text.count("\n", 0, i)
        ch = len(text[text.rfind("\n", 0, i) + 1:i].encode("utf-16-le")) // 2
        cursor = {"line": line, "character": ch}
    return text, cursor

def restore(f):
    if c.texts[f] != originals[f]:
        c.change(f, originals[f])

def typed_prefix(text, cur):
    line = text.splitlines()[cur["line"]][:cur["character"]]
    i = len(line)
    while i > 0 and (line[i - 1].isalnum() or line[i - 1] in "_-"):
        i -= 1
    return line[i:]

def fuzzy(prefix, word):
    """Subsequence match, case-insensitive, first letter anchored (as VS Code does)."""
    p, w = prefix.lower(), word.lower()
    if not p:
        return True
    if not w or w[0] != p[0]:
        return False
    j = 0
    for ch in w:
        if j < len(p) and ch == p[j]:
            j += 1
    return j == len(p)

def summarize_completion(res, expect, prefix, top=15):
    r = res.get("result")
    if r is None:
        return {"count": 0, "raw": res}
    items = r["items"] if isinstance(r, dict) else r
    def name(it):
        return (it.get("label") or "").split("(")[0].strip()
    # What an editor shows: items matching the typed prefix, ordered by sortText.
    shown = [it for it in items if fuzzy(prefix, it.get("filterText") or it.get("label") or "")]
    shown.sort(key=lambda it: (0 if (it.get("filterText") or it.get("label", "")).lower().startswith(prefix.lower()) else 1,
                               it.get("sortText") or it.get("label")))
    rank = next((i for i, it in enumerate(shown) if name(it) == expect), None)
    present = any(name(it) == expect for it in items)
    return {"count": len(items), "typed_prefix": prefix, "shown_after_filter": len(shown),
            "expected": expect, "expected_present": present, "expected_rank_after_filter": rank,
            "top_after_filter": [(it.get("label"), it.get("kind"),
                                  (it.get("labelDetails") or {}).get("description") or it.get("detail"))
                                 for it in shown[:top]],
            "elapsed_s": res.get("elapsed")}

# --- completion --------------------------------------------------------------
COMPLETIONS = [
    # id, file, old, new, expected label, what
    ("elem-top", B, '        h1 { "Basics" }\n', '        h1 { "Basics" }\n        butt‸\n', "button", "element name, top level of rsx"),
    ("elem-nested", B, '        section { class: "card row",\n', '        section { class: "card row",\n            butt‸\n', "button", "element name inside an element"),
    ("attr", B, '                id: "reset-button",\n', '                id: "reset-button",\n                cla‸\n', "class", "attribute name on <button>"),
    ("attr-value-pos", B, '                id: "reset-button",\n', '                id: "reset-button",\n                plac‸\n', "placeholder", "attribute not valid on <button> (expect absent)"),
    ("event", B, '                id: "reset-button",\n', '                id: "reset-button",\n                ondbl‸\n', "ondoubleclick", "event handler name"),
    ("event-on", B, '                id: "reset-button",\n', '                id: "reset-button",\n                on‸\n', "onclick", "event handler after `on`"),
    ("component", T, '                NewTask {}\n', '                NewTask {}\n                TaskR‸\n', "TaskRow", "component name"),
    ("prop", T, '                            selected: ui.selected_task == Some(task.id),\n', '                            sel‸\n', "selected", "component prop name"),
    ("prop-empty", T, '                NewTask {}\n', '                NewTask {}\n                TaskRow { ‸ }\n', "selected", "component props, empty braces"),
    ("expr-var", B, '                disabled: count() == 0,', '                disabled: cou‸() == 0,', "count", "variable in an attribute expression"),
    ("expr-method", B, '                onclick: move |_| count.set(0),', '                onclick: move |_| count.se‸(0),', "set", "method on a signal in a handler"),
    ("closure-body", B, '                    loading.set(true);', '                    loading.se‸(true);', "set", "method call inside a closure block"),
    ("closure-param", B, '                oninput: move |e| name.set(e.value()),', '                oninput: move |e| name.set(e.val‸()),', "value", "method on the event parameter"),
    ("fmt-string", B, '"Clicked {count} times"', '"Clicked {cou‸} times"', "count", "variable inside a format string in rsx"),
    ("baseline-outside", B, '    let lines = use_memo(move || notes.read().lines().count());', '    let lines = use_memo(move || notes.re‸().lines().count());', "read", "BASELINE: same kind of call outside rsx"),
    ("tw-class", S, 'tw!("text-sm text-muted")', 'tw!("text-sm text-mu‸")', "text-muted", "class name inside tw!(\"...\")"),
    ("plain-class", S, 'class: "text-sm leading-relaxed text-muted"', 'class: "text-sm leading-rel‸"', "leading-relaxed", "class name in a plain class string"),
]
if SUITE == "builder":
    COMPLETIONS = [
        ("builder-widget", X, 'gtk::Button::builder().label("Reset")', 'gtk::Butt‸::builder().label("Reset")', "Button", "BUILDER: widget type name"),
        ("builder-attr", X, '.label("Reset").build()', '.label("Reset").css_cla‸.build()', "css_classes", "BUILDER: attribute-like builder method"),
        ("builder-attr-dot", X, '.label("Reset").build()', '.label("Reset").‸.build()', "css_classes", "BUILDER: all builder methods after a dot"),
        ("builder-event", X, '        button.connect_clicked(move |_| {', '        button.connect_cli‸(move |_| {', "connect_clicked", "BUILDER: event handler name"),
        ("builder-var", X, '            count.set(count.get() + 1);', '            cou‸.set(count.get() + 1);', "count", "BUILDER: variable in a closure"),
        ("builder-closure-method", X, '            label.set_label(&format!', '            label.set_la‸(&format!', "set_label", "BUILDER: method inside a closure body"),
    ]

if want("completion"):
    out = {}
    for cid, f, old, new, expect, what in COMPLETIONS:
        text, cur = apply(f, old, new)
        c.change(f, text)
        time.sleep(0.3)
        res = c.request("textDocument/completion", {"textDocument": {"uri": uri(f)}, "position": cur}, timeout=60)
        out[cid] = {"what": what, "file": os.path.relpath(f, WS), "position": cur, **summarize_completion(res, expect, typed_prefix(text, cur))}
        restore(f)
        print("completion", cid, out[cid].get("count"), out[cid].get("expected_present"),
              out[cid].get("expected_rank_after_filter"), flush=True)
    dump("completion.json", out)

# --- hover and definition -----------------------------------------------------
TARGETS = [
    ("element", B, 'button {\n                id: "counter-button"', 2),
    ("attribute", B, 'class: "primary"', 2),
    ("event", B, 'onclick: move |_| count += 1', 2),
    ("component", T, 'TaskRow {\n', 2),
    ("prop", T, 'selected: ui.selected_task', 2),
    ("expr-var", B, 'count() == 0', 1),
    ("signal-method", B, 'count.set(0)', 7),
    ("closure-param", B, 'e.value()', 0),
    ("closure-method", B, 'e.value()', 3),
    ("fmt-string-var", B, '"Clicked {count} times"', 11),
    ("tw-literal", S, 'tw!("text-sm text-muted")', 8),
    ("baseline-outside", B, 'notes.read().lines()', 7),
]
if SUITE == "builder":
    TARGETS = [
        ("builder-widget", X, 'gtk::Button::builder().label("Reset")', 7),
        ("builder-attr", X, '.css_classes(["primary"])', 3),
        ("builder-event", X, 'button.connect_clicked', 9),
        ("builder-closure-var", X, 'count.set(count.get() + 1)', 1),
        ("builder-closure-method", X, 'label.set_label(&format!', 8),
    ]

def short_hover(res):
    r = res.get("result")
    if not r:
        return None
    v = r.get("contents")
    if isinstance(v, dict):
        v = v.get("value")
    return v[:600] if isinstance(v, str) else v

def short_def(res, ws):
    r = res.get("result")
    if not r:
        return None
    if isinstance(r, dict):
        r = [r]
    out = []
    for loc in r:
        u = loc.get("targetUri") or loc.get("uri")
        rng = loc.get("targetSelectionRange") or loc.get("range")
        path = u.replace("file://", "")
        rel = os.path.relpath(path, ws) if path.startswith(ws) else "…/" + "/".join(path.split("/")[-4:])
        try:
            line = open(path, encoding="utf-8").read().splitlines()[rng["start"]["line"]].strip()[:160]
        except Exception:
            line = None
        out.append({"file": rel, "line": rng["start"]["line"] + 1, "text": line})
    return out

if want("hover"):
    out = {}
    for tid, f, needle, off in TARGETS:
        p = pos_of(originals[f], needle, off)
        h = c.request("textDocument/hover", {"textDocument": {"uri": uri(f)}, "position": p}, timeout=60)
        d = c.request("textDocument/definition", {"textDocument": {"uri": uri(f)}, "position": p}, timeout=60)
        out[tid] = {"file": os.path.relpath(f, WS), "position": p, "token": needle[off:off + 12],
                    "hover": short_hover(h), "definition": short_def(d, WS)}
        print("hover", tid, bool(out[tid]["hover"]), bool(out[tid]["definition"]), flush=True)
    dump("hover-definition.json", out)

# --- diagnostics ----------------------------------------------------------------
DIAGS = [
    ("misspelt-attribute", B, '                class: "primary",', '                clas: "primary",'),
    ("misspelt-element", B, '        h1 { "Basics" }', '        hh1 { "Basics" }'),
    ("misspelt-prop", T, 'selected: ui.selected_task == Some(task.id),', 'selectd: ui.selected_task == Some(task.id),'),
    ("missing-prop", T, '                            selected: ui.selected_task == Some(task.id),\n', ''),
    ("wrong-prop-type", T, 'selected: ui.selected_task == Some(task.id),', 'selected: "yes",'),
    ("expr-type-error", B, 'disabled: count() == 0,', 'disabled: count() == "zero",'),
    ("syntax-expr", B, 'onclick: move |_| count += 1,', 'onclick: move |_| count += ,'),
    ("syntax-rsx", B, 'section { class: "card row",\n            p {', 'section { class "card row",\n            p {'),
    ("tw-unknown-class", S, 'tw!("text-sm text-muted")', 'tw!("text-sm text-mutd")'),
    ("baseline-type-error-outside", B, '    let mut loading = use_signal(|| false);\n', '    let mut loading = use_signal(|| false);\n    let _x: u32 = "text";\n'),
    ("baseline-syntax-error-outside", B, '    let mut loading = use_signal(|| false);\n', '    let mut loading = use_signal(|| false);\n    let _y = 1 + ;\n'),
    ("baseline-unknown-method-outside", B, '    let mut loading = use_signal(|| false);\n', '    let mut loading = use_signal(|| false);\n    count.sett(1);\n'),
]
if SUITE == "builder":
    DIAGS = [
        ("builder-misspelt-method", X, '.css_classes(["primary"])', '.css_clases(["primary"])'),
        ("builder-wrong-type", X, '.spacing(8).build()', '.spacing("8").build()'),
        ("builder-closure-type-error", X, 'count.set(count.get() + 1);', 'count.set("one");'),
        ("builder-syntax-error", X, '.spacing(8).build()', '.spacing(8,,).build()'),
    ]

def diag_summary(f, params, text):
    lines = text.splitlines()
    out = []
    for d in params.get("diagnostics", []):
        r = d["range"]
        src_line = lines[r["start"]["line"]] if r["start"]["line"] < len(lines) else ""
        sc, ec = r["start"]["character"], r["end"]["character"]
        snippet = src_line[sc:ec] if r["start"]["line"] == r["end"]["line"] else src_line[sc:] + " …"
        out.append({"source": d.get("source"), "code": (d.get("code") if not isinstance(d.get("code"), dict) else d["code"].get("value")),
                    "severity": d.get("severity"), "message": d.get("message", "")[:500],
                    "range": f'{r["start"]["line"]+1}:{sc+1}-{r["end"]["line"]+1}:{ec+1}',
                    "span_text": snippet[:120]})
    return out

def latest_publish(f, since):
    best = None
    for (t, m, p) in c.notes:
        if t >= since and m == "textDocument/publishDiagnostics" and p["uri"] == uri(f):
            best = (t, p)
    return best

RUNS = int(os.environ.get("RUNS", "3"))
NATIVE_ONLY = os.environ.get("NATIVE_ONLY") == "1"
NATIVE_WAIT = float(os.environ.get("NATIVE_WAIT", "30"))
if want("diagnostics"):
    out = {}
    for did, f, old, new in DIAGS:
        runs = []
        for run in range(RUNS):
            text, _ = apply(f, old, new)
            # As you type: no save.
            t0 = time.monotonic()
            c.change(f, text)
            v = c.versions[f]
            # rust-analyzer publishes only when the set of diagnostics changes, so
            # "no publish within the wait" means "no native diagnostic".
            got = c.wait_note(lambda m, p: m == "textDocument/publishDiagnostics" and p["uri"] == uri(f)
                              and any(d.get("source") != "rustc" for d in p["diagnostics"]), t0, NATIVE_WAIT)
            time.sleep(1.5)   # collect any follow-up publish
            lp = latest_publish(f, t0)
            native = {"first_publish_s": round(got[0] - t0, 3) if got else None,
                      "diagnostics": [d for d in diag_summary(f, lp[1], text) if d["source"] != "rustc"] if lp else []}
            if NATIVE_ONLY:
                c.change(f, originals[f])
                c.wait_note(lambda m, p: m == "textDocument/publishDiagnostics" and p["uri"] == uri(f)
                            and not any(d.get("source") != "rustc" for d in p["diagnostics"]), time.monotonic(), NATIVE_WAIT)
                runs.append({"native_as_you_type": native})
                print("diag-native", did, run, native["first_publish_s"], len(native["diagnostics"]), flush=True)
                continue
            # On save: cargo check (flycheck).
            t1 = time.monotonic()
            c.save(f)
            ok = wait_checks_idle(t1, 900)
            t_done = time.monotonic()
            time.sleep(1.0)
            lp2 = latest_publish(f, t1)
            # Diagnostics in other files (e.g. the error lands in the macro's definition).
            others = {}
            for (t, m, p) in c.notes:
                if t >= t1 and m == "textDocument/publishDiagnostics" and p["uri"] != uri(f) and p["diagnostics"]:
                    others[p["uri"].replace("file://" + WS + "/", "")] = len(p["diagnostics"])
            saved = {"check_done_s": round(t_done - t1, 2) if ok else None,
                     "diagnostics": [d for d in diag_summary(f, lp2[1], text) if d["source"] == "rustc"] if lp2 else None,
                     "other_files_with_diagnostics": others}
            runs.append({"native_as_you_type": native, "cargo_check_on_save": saved})
            # Put the file back and let the check settle.
            c.change(f, originals[f])
            t2 = time.monotonic()
            c.save(f)
            wait_checks_idle(t2, 900)
            print("diag", did, run, native["first_publish_s"], len(native["diagnostics"] or []),
                  saved["check_done_s"], len(saved["diagnostics"] or []), flush=True)
        out[did] = {"file": os.path.relpath(f, WS), "edit": {"old": old, "new": new}, "runs": runs}
    dump("diagnostics.json", out)

# --- rename -----------------------------------------------------------------------
if want("rename") and SUITE != "builder":
    RENAMES = [
        ("component-at-definition", T, 'fn TaskRow(', 3, "TaskLine"),
        ("component-at-use", T, 'TaskRow {\n', 2, "TaskLine"),
        ("prop-at-definition", T, 'selected: bool) -> Element', 2, "is_selected"),
        ("prop-at-use", T, 'selected: ui.selected_task', 2, "is_selected"),
    ]
    out = {}
    for rid, f, needle, off, new_name in RENAMES:
        p = pos_of(originals[f], needle, off)
        pr = c.request("textDocument/prepareRename", {"textDocument": {"uri": uri(f)}, "position": p}, timeout=60)
        r = c.request("textDocument/rename", {"textDocument": {"uri": uri(f)}, "position": p, "newName": new_name}, timeout=120)
        edits = []
        res = r.get("result") or {}
        for dc in res.get("documentChanges", []) or []:
            u = dc.get("textDocument", {}).get("uri", "")
            path = u.replace("file://", "")
            try:
                src = open(path, encoding="utf-8").read().splitlines()
            except Exception:
                src = []
            for e in dc.get("edits", []):
                rg = e["range"]; ln = rg["start"]["line"]
                edits.append({"file": os.path.relpath(path, WS), "line": ln + 1,
                              "old": src[ln][rg["start"]["character"]:rg["end"]["character"]] if ln < len(src) else None,
                              "new": e["newText"], "context": src[ln].strip()[:120] if ln < len(src) else None})
        for u, es in (res.get("changes") or {}).items():
            for e in es:
                edits.append({"file": u, "line": e["range"]["start"]["line"] + 1, "new": e["newText"]})
        out[rid] = {"prepare": pr.get("result") or pr.get("error"), "error": r.get("error"), "edits": edits}
        print("rename", rid, len(edits), r.get("error"), flush=True)
    dump("rename.json", out)

# --- formatting through the language server ---------------------------------------------
if want("format") and SUITE != "builder":
    messy, _ = apply(B, '            button {\n                id: "counter-button",\n                class: "primary",',
                     '            button {\n  id: "counter-button",\n                                class:    "primary"   ,')
    messy = messy.replace("    let mut count = use_signal(|| 0);", "    let mut count   =   use_signal(||   0);", 1)
    c.change(B, messy)
    time.sleep(1)
    r = c.request("textDocument/formatting", {"textDocument": {"uri": uri(B)},
                  "options": {"tabSize": 4, "insertSpaces": True}}, timeout=60)
    edits = r.get("result") or []
    new_text = []
    for e in edits:
        new_text.append({"range": e["range"], "newText": e["newText"][:300]})
    # Apply to see what changed in the two regions.
    lines = messy.splitlines(True)
    def offset(pos):
        return sum(len(l) for l in lines[:pos["line"]]) + pos["character"]
    formatted = messy
    for e in sorted(edits, key=lambda e: (e["range"]["start"]["line"], e["range"]["start"]["character"]), reverse=True):
        formatted = formatted[:offset(e["range"]["start"])] + e["newText"] + formatted[offset(e["range"]["end"]):]
    dump("format-lsp.json", {
        "edits": len(edits), "error": r.get("error"),
        "rust_statement_fixed": "let mut count = use_signal(|| 0);" in formatted,
        "rsx_lines_after": [l for l in formatted.splitlines() if "counter-button" in l or "class:    " in l or 'class: "primary"' in l],
    })
    restore(B)
    print("format", len(edits), flush=True)

dump("memory-end.json", rss(c.proc.pid))
c.shutdown()
print("done", flush=True)
