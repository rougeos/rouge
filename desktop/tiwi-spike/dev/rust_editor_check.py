#!/usr/bin/env python3
"""Editor support around and inside `styled!`, scripted over the Language Server Protocol.

Part 1, rust-analyzer over rust/editor-probe/src/lib.rs: completion, hover, go-to-definition
and diagnostics for the generated items (the component, its builder methods, the variant enums),
for ordinary Rust expressions passed to them, and inside the macro; where an unknown class is
reported, how fast, and whether it shows while typing or only from `cargo check` on save.
Part 2, the Tailwind CSS language server over the same file with `includeLanguages` and a
class regex: completion, hover and diagnostics inside the class strings.

    python3 -I dev/rust_editor_check.py RUST_ANALYZER TAILWIND_LANGUAGE_SERVER [OUT.json]

The probe file is changed in memory (didChange); for the on-save check it is written and then
put back.
"""
import json, os, subprocess, sys, time

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.dirname(HERE)
sys.path.insert(0, os.path.join(ROOT, "ts", "dev"))
from lsp import Client, pos_of, uri  # noqa: E402

RA, TWLS = sys.argv[1], sys.argv[2]
OUT = sys.argv[3] if len(sys.argv) > 3 else os.path.join(ROOT, "results", "rust-editor.json")
WS = os.path.join(ROOT, "rust")
F = os.path.join(WS, "editor-probe", "src", "lib.rs")
ORIG = open(F, encoding="utf-8").read()
res = {"rust-analyzer": {}, "tailwind": {}}


def rss_tree(pid):
    total = 0
    pids = [str(pid)] + subprocess.run(["pgrep", "-P", str(pid)], capture_output=True, text=True).stdout.split()
    for p in pids:
        try:
            for l in open(f"/proc/{p}/status"):
                if l.startswith("VmRSS"):
                    total += int(l.split()[1])
        except OSError:
            pass
    return round(total / 1024)


def items_of(r):
    v = (r or {}).get("result") or {}
    return v.get("items", []) if isinstance(v, dict) else v


def hover_text(r):
    v = ((r or {}).get("result") or {}).get("contents")
    if isinstance(v, dict):
        v = v.get("value")
    elif isinstance(v, list):
        v = "\n".join(x if isinstance(x, str) else x.get("value", "") for x in v)
    return (v or "").strip()


def line_of(text, pos):
    return text.splitlines()[pos["line"]]


# ------------------------------------------------------------------ rust-analyzer
cfg = {
    "cargo": {"buildScripts": {"enable": True}},
    "procMacro": {"enable": True},
    "checkOnSave": True,
    "check": {"command": "check", "extraEnv": {"CARGO_BUILD_JOBS": "2"}},
    "cachePriming": {"enable": True, "numThreads": 2},
    "numThreads": 2,
    "diagnostics": {"enable": True},
}
env = dict(os.environ, CARGO_BUILD_JOBS="2", CARGO_TARGET_DIR=os.path.expanduser("~/tiwi-spike/rust/target-ra"))
t0 = time.monotonic()
c = Client([RA], WS, init_options=cfg, env=env, config={"rust-analyzer": cfg}, language="rust",
           log_path=os.path.expanduser("~/tiwi-spike/rust/ra.log"))
c.open(F)
c.quiescent(timeout=900)
R = res["rust-analyzer"]
R["ready_s"] = round(time.monotonic() - t0, 1)
R["server"] = subprocess.run([RA, "--version"], capture_output=True, text=True).stdout.strip()


def at(text, needle, off=0, nth=0):
    return {"textDocument": {"uri": uri(F)}, "position": pos_of(text, needle, off, nth)}


def edit(text):
    c.change(F, text)
    time.sleep(0.3)


def complete(text, needle, off, want=()):
    edit(text)
    for _ in range(20):
        r = c.request("textDocument/completion", at(text, needle, off), timeout=30)
        items = items_of(r)
        if items:
            break
        time.sleep(0.5)
    labels = [i["label"] for i in items]
    out = {"count": len(labels), "elapsed_s": r.get("elapsed"), "first": labels[:10]}
    for w in want:
        it = next((i for i in items if i["label"].split("(")[0].strip() == w), None)
        out[w] = None if it is None else {"label": it["label"], "detail": it.get("detail"), "kind": it.get("kind")}
    return out


comp = R["completion"] = {}
base_line = "    let c = Card::new().is_urgent(urgent).size(CardSize::Large);"
comp["method chain after Card::new()."] = complete(ORIG.replace(base_line, "    let c = Card::new().;"), "Card::new().;", 12, ("is_urgent", "size", "style"))
comp["variant enum CardSize::"] = complete(ORIG.replace(base_line, "    let c = Card::new().size(CardSize::);"), "CardSize::)", 10, ("Small", "Large"))
comp["extension's enum BigCardSize::"] = complete(ORIG.replace("BigCardSize::Huge", "BigCardSize::"), "BigCardSize::)", 13, ("Small", "Large", "Huge"))
comp["Rust expression passed to a variant"] = complete(ORIG.replace("is_urgent(urgent)", "is_urgent(urg)"), "is_urgent(urg)", 13, ("urgent",))
comp["type name Car"] = complete(ORIG.replace("let c = Card::new()", "let c = Car::new()"), "Car::new()", 3, ("Card",))
comp["inside the macro, variant key position"] = complete(ORIG.replace("        is_urgent: \"shadow-red-200\",", "        is_urgent: \"shadow-red-200\",\n        is_"), "        is_\n", 11)
comp["inside a class string"] = complete(ORIG.replace("\"p-2 bg-neutral-100", "\"p-2 bg- bg-neutral-100"), "\"p-2 bg- ", 8)
edit(ORIG)

hov = R["hover"] = {}
for name, needle, off, nth in [
    ("component at use (Card::new)", "Card::new", 1, 0),
    ("new()", "Card::new", 7, 0),
    ("variant method .is_urgent(..)", ".is_urgent(urgent)", 2, 0),
    ("group method .size(..)", ".size(CardSize", 2, 0),
    ("enum value CardSize::Large", "CardSize::Large", 11, 0),
    ("Rust expression passed (urgent)", "is_urgent(urgent)", 12, 0),
    ("inside macro: component name", "pub Card = view", 5, 0),
    ("inside macro: variant key is_urgent", "is_urgent: \"", 2, 0),
    ("inside macro: group key size", "size: { small", 1, 0),
    ("inside macro: option small", "small: \"p-3\"", 1, 0),
    ("inside macro: element kind view", "= view \"", 3, 0),
    ("inside macro: class string", "bg-neutral-100", 3, 0),
]:
    r = c.request("textDocument/hover", at(ORIG, needle, off, nth), timeout=30)
    hov[name] = {"text": hover_text(r)[:300], "elapsed_s": r.get("elapsed")}

gd = R["definition"] = {}
for name, needle, off in [
    ("Card at use", "Card::new", 1),
    ("new()", "Card::new", 7),
    (".is_urgent(..)", ".is_urgent(urgent)", 2),
    (".size(..)", ".size(CardSize", 2),
    ("CardSize (enum)", "CardSize::Large", 2),
    ("CardSize::Large (option)", "CardSize::Large", 11),
    ("BigCardSize::Huge (extension option)", "BigCardSize::Huge", 14),
    ("BigCard at use", "BigCard::new", 1),
    ("Card as base of BigCard (inside macro)", "= Card \"", 3),
    (".style()", "c.style()", 3),
]:
    r = c.request("textDocument/definition", at(ORIG, needle, off), timeout=30)
    v = r.get("result") or []
    v = v if isinstance(v, list) else [v]
    targets = []
    for t in v:
        tu = t.get("targetUri") or t.get("uri")
        rg = t.get("targetSelectionRange") or t.get("range")
        if tu and rg:
            path = tu.replace("file://", "")
            txt = open(path, encoding="utf-8").read() if os.path.exists(path) else ""
            ln = txt.splitlines()[rg["start"]["line"]] if txt else ""
            s, e = rg["start"]["character"], rg["end"]["character"] if rg["end"]["line"] == rg["start"]["line"] else len(ln)
            targets.append({"file": os.path.relpath(path, ROOT) if path.startswith(ROOT) else os.path.basename(path),
                            "line": rg["start"]["line"] + 1, "text": ln[s:e][:60], "line_text": ln.strip()[:100]})
    gd[name] = {"targets": targets, "elapsed_s": r.get("elapsed")}


def diags_after(since, timeout, pred=lambda d: True, source=None):
    """First publishDiagnostics for F after `since` with a diagnostic matching pred (and source)."""
    def ok(m, p):
        return m == "textDocument/publishDiagnostics" and p["uri"] == uri(F) and any(
            pred(d) and (source is None or d.get("source") == source) for d in p["diagnostics"])
    got = c.wait_note(ok, since, timeout)
    if not got:
        return None
    t, p = got
    return {"after_s": round(t - since, 2), "diagnostics": [
        {"source": d.get("source"), "code": d.get("code"), "line": d["range"]["start"]["line"] + 1,
         "range": [d["range"]["start"]["character"] + 1, d["range"]["end"]["character"] + 1]
         if d["range"]["start"]["line"] == d["range"]["end"]["line"] else "multi-line",
         "message": d["message"][:220]} for d in p["diagnostics"]]}


def underline(text, d):
    ln = text.splitlines()[d["line"] - 1]
    if isinstance(d["range"], list):
        return ln[d["range"][0] - 1:d["range"][1] - 1]
    return "(multi-line)"


dg = R["diagnostics"] = {}
cases = [
    ("unknown class in a variant string", ORIG.replace("\"shadow-red-200\"", "\"shadow-red-200 bg-nope-500\""), "bg-nope"),
    ("unsupported class in the base string", ORIG.replace("hover:bg-white", "hover:bg-white z-10"), "z-10"),
    ("text property on a view", ORIG.replace("\"p-2 bg-neutral-100", "\"p-2 text-sm bg-neutral-100"), "text"),
    ("variant with no effect in context", ORIG.replace("small: \"p-3\"", "small: \"p-2\""), "no effect"),
    ("unknown enum option", ORIG.replace("CardSize::Large", "CardSize::Huge"), "Huge"),
    ("wrong argument type", ORIG.replace("is_urgent(urgent)", "is_urgent(3)"), "mismatched"),
    ("unknown default option", ORIG.replace("defaults: { size: small }", "defaults: { size: tiny }"), "tiny"),
]
for name, text, key in cases:
    since = time.monotonic()
    edit(text)
    typing = diags_after(since, 30, lambda d: True)
    for d in (typing or {}).get("diagnostics", []):
        d["underlines"] = underline(text, d)
    # on save: cargo check (flycheck)
    since = time.monotonic()
    c.save(F)
    saved = diags_after(since, 300, lambda d: True, source="rustc")
    for d in (saved or {}).get("diagnostics", []):
        d["underlines"] = underline(text, d)
    dg[name] = {"while_typing": typing, "on_save_cargo_check": saved}
    with open(F, "w", encoding="utf-8") as f:
        f.write(ORIG)
    since = time.monotonic()
    c.change(F, ORIG)
    c.save(F)
    # Let it settle: wait for a clean publish after the restore.
    c.wait_note(lambda m, p: m == "textDocument/publishDiagnostics" and p["uri"] == uri(F) and not p["diagnostics"], since, 120)
    time.sleep(1)

R["memory_mb"] = rss_tree(c.proc.pid)
c.shutdown()
open(F, "w", encoding="utf-8").write(ORIG)

# ------------------------------------------------------------------ Tailwind CSS language server
TW_SETTINGS = {
    "editor": {"tabSize": 4},
    "tailwindCSS": {
        "includeLanguages": {"rust": "html"},
        # Each string literal inside a styled! { ... } block (up to the closing brace at line start).
        "experimental": {"classRegex": [["styled!\\s*\\{([\\s\\S]*?)\\n\\}", "\"([^\"]*)\""]]},
        "classAttributes": [],
        "emmetCompletions": False,
        "showPixelEquivalents": True, "rootFontSize": 16, "colorDecorators": True, "hovers": True,
        "suggestions": True, "codeActions": True, "validate": True,
        "lint": {"cssConflict": "warning", "invalidApply": "error", "invalidScreen": "error", "invalidVariant": "error",
                 "invalidConfigPath": "error", "invalidTailwindDirective": "error", "recommendedVariantOrder": "warning",
                 "usedBlocklistedClass": "warning"},
        "files": {"exclude": ["**/.git/**", "**/target/**", "**/node_modules/**"]},
    },
}
T = ORIG.replace("\"p-2 bg-neutral-100", "\"p-2 p-4 bg- bg-neutral-100") \
        .replace("\"shadow-red-200\"", "\"shadow-red-200 bg-\"") \
        .replace("large: \"p-5\"", "large: \"p-5 text-\"") \
        .replace("\"rounded-xl\"", "\"rounded-xl bg-\"") \
        .replace("let urgent = count > 3;", "let urgent = count > 3;\n    let _s = \"bg-\";")
open(F, "w", encoding="utf-8").write(T)
W = res["tailwind"]
t0 = time.monotonic()
tw = Client([TWLS, "--stdio"], os.path.join(WS, "editor-probe"), config=TW_SETTINGS, language="rust",
            log_path=os.path.expanduser("~/tiwi-spike/rust/twls.log"))
W["initialize_s"] = round(time.monotonic() - t0, 2)
tw.open(F)
time.sleep(4)


def tw_complete(needle, off):
    for _ in range(10):
        r = tw.request("textDocument/completion", {"textDocument": {"uri": uri(F)}, "position": pos_of(T, needle, off)}, timeout=30)
        items = items_of(r)
        if items:
            return r, items
        time.sleep(1)
    return r, []


W["completion"] = {}
for name, needle, off in [
    ("base string", "p-2 p-4 bg- ", 11),
    ("boolean variant string", "shadow-red-200 bg-\"", 18),
    ("grouped variant string", "p-5 text-\"", 9),
    ("extension's string", "rounded-xl bg-\"", 14),
    ("string outside styled! (control)", "_s = \"bg-", 9),
]:
    r, items = tw_complete(needle, off)
    labels = [i["label"] for i in items]
    e = {"count": len(labels), "elapsed_s": r.get("elapsed"), "first": labels[:6],
         "app_token_listed": [l for l in labels if l in ("bg-ink", "bg-card", "text-ink")]}
    pick = next((i for i in items if i["label"] in ("bg-red-500", "text-ink", "bg-card")), None)
    if pick:
        rr = tw.request("completionItem/resolve", pick, timeout=20).get("result", {})
        e["resolved"] = {"label": rr.get("label"), "detail": rr.get("detail"), "documentation": rr.get("documentation")}
    W["completion"][name] = e
W["hover"] = {}
for name, needle, off in [("base string", "bg-neutral-100", 3), ("boolean variant string", "shadow-red-200", 3),
                          ("grouped variant string", "p-3", 1), ("app token (text-ink)", "text-ink", 3),
                          ("hover: prefix", "hover:bg-white", 8)]:
    r = tw.request("textDocument/hover", {"textDocument": {"uri": uri(F)}, "position": pos_of(T, needle, off)}, timeout=20)
    W["hover"][name] = {"text": hover_text(r)[:300], "elapsed_s": r.get("elapsed")}
time.sleep(2)
ds = [p for (_, m, p) in tw.notes if m == "textDocument/publishDiagnostics" and p["uri"] == uri(F)]
W["diagnostics"] = [{"line": d["range"]["start"]["line"] + 1, "col": d["range"]["start"]["character"] + 1,
                     "code": d.get("code"), "message": d["message"][:200]} for d in (ds[-1]["diagnostics"] if ds else [])]
W["memory_mb"] = rss_tree(tw.proc.pid)
tw.shutdown()
open(F, "w", encoding="utf-8").write(ORIG)

json.dump(res, open(OUT, "w"), indent=1, ensure_ascii=False)
print(json.dumps(res, indent=1, ensure_ascii=False)[:20000])
