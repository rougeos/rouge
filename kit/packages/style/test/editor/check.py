#!/usr/bin/env python3
"""Editor support, checked by script, as an editor would drive the language servers:

1. The Tailwind CSS language server (the engine of the Tailwind CSS IntelliSense extension) with
   the settings in packages/style/editor-settings.jsonc: completion inside a `tiwi.view` template,
   a variant string, a `tiwi(Base)` extension, and a string of the Rust `tiwi!` macro.
2. Our class checker (packages/style/src/lsp.mjs): an undrawable class is flagged at its position.
3. rust-analyzer: completion of a `tiwi!` component's variant methods.

That TypeScript rejects a wrong variant is checked by the package's tests (test/typeErrors.tsx.txt).

    test/editor/check.py TAILWIND_LANGUAGE_SERVER [RUST_ANALYZER] [OUT.json]

Run from anywhere; the probes are written into the kit checkout and removed afterwards.
"""
import json, os, re, sys, time

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from lsp import Client, pos_of, uri  # noqa: E402

HERE = os.path.dirname(os.path.abspath(__file__))
PKG = os.path.dirname(os.path.dirname(HERE))
KIT = os.path.dirname(os.path.dirname(PKG))
tw_server = sys.argv[1]
ra = sys.argv[2] if len(sys.argv) > 2 else "rust-analyzer"
out = sys.argv[3] if len(sys.argv) > 3 else os.path.join(KIT, "build", "editor-check.json")
os.makedirs(os.path.dirname(out), exist_ok=True)
log_dir = os.path.join(KIT, "build")

probe_ts = os.path.join(KIT, "apps/demo/src/__editor_probe.tsx")
probe_rs = os.path.join(KIT, "crates/kit-macros/tests/zz_editor_probe.rs")

TS = '''import { tiwi } from "@rouge-kit/style";

export const Card = tiwi.view`
  p-2 bg-surface shadow-md
  bg-
  ${{
    isUrgent: "shadow-red-200 bg-",
    size: { small: "p-3 text-sm bg-", large: "p-5 cursor-pointer" },
  }}
`;

export const Big = tiwi(Card)`rounded-xl enter-`;
'''

RS = '''use kit_macros::tiwi;

tiwi! {
    Card = view "p-2 bg-white bg-" {
        is_urgent: "shadow-red-200",
        size: { small: "p-3", large: "p-5" },
    }
}

#[test]
fn probe() {
    let _ = Card::new().is;
}
'''


def settings():
    """editor-settings.jsonc as the nested object the server asks for."""
    text = open(os.path.join(PKG, "editor-settings.jsonc")).read()
    text = "\n".join(re.sub(r'^\s*//.*$', "", l) for l in text.splitlines())
    flat = json.loads(text)
    tree = {}
    for k, v in flat.items():
        parts = k.split(".")
        if parts[0] != "tailwindCSS":
            continue
        d = tree
        for p in parts[:-1]:
            d = d.setdefault(p, {})
        d[parts[-1]] = v
    tw = tree["tailwindCSS"]
    tw["experimental"]["configFile"] = "apps/demo/src/app.css"
    tw.update({"emmetCompletions": False, "classAttributes": ["class", "className"], "validate": True, "hovers": True,
               "suggestions": True, "codeActions": True, "showPixelEquivalents": True, "rootFontSize": 16,
               "colorDecorators": True, "files": {"exclude": ["**/node_modules/**", "**/target/**", "**/build/**"]},
               "lint": {"cssConflict": "warning", "invalidApply": "error", "invalidScreen": "error", "invalidVariant": "error",
                        "invalidConfigPath": "error", "invalidTailwindDirective": "error", "recommendedVariantOrder": "warning",
                        "usedBlocklistedClass": "warning"}})
    return {"editor": {"tabSize": 2}, "tailwindCSS": tw}


def items_of(r):
    v = r.get("result") or {}
    return v.get("items", v) if isinstance(v, dict) else (v or [])


def complete(c, path, text, needle, off, want, tries=20):
    p = pos_of(text, needle, off)
    labels = []
    for _ in range(tries):
        r = c.request("textDocument/completion", {"textDocument": {"uri": uri(path)}, "position": p}, timeout=60)
        labels = [i["label"] for i in items_of(r)]
        if any(want(l) for l in labels):
            break
        time.sleep(2)
    return labels


res = {}
open(probe_ts, "w").write(TS)
open(probe_rs, "w").write(RS)
try:
    # 1. Tailwind CSS language server.
    c = Client([tw_server, "--stdio"], KIT, config=settings(), log_path=os.path.join(log_dir, "tw-lsp.log"))
    c.open(probe_ts)
    c.open(probe_rs)
    time.sleep(3)
    tw = {}
    for name, path, text, needle, off in [
        ("tiwi template", probe_ts, TS, "  bg-\n", 5),
        ("boolean variant string", probe_ts, TS, 'shadow-red-200 bg-"', 18),
        ("grouped variant string", probe_ts, TS, 'text-sm bg-"', 11),
        ("tiwi(Base) extension", probe_ts, TS, "rounded-xl enter-", 17),
        ("tiwi! string (Rust)", probe_rs, RS, 'bg-white bg-"', 12),
    ]:
        want = (lambda l: l.startswith("enter-")) if "enter-" in needle else (lambda l: l == "bg-accent")
        labels = complete(c, path, text, needle, off, want)
        ok = any(want(l) for l in labels)
        tw[name] = {"passed": ok, "items": len(labels), "sample": [l for l in labels if want(l)][:3] or labels[:5]}
    c.shutdown()
    res["tailwind_language_server"] = tw

    # 2. Our checker.
    node = os.environ.get("NODE", "node")
    c = Client([node, os.path.join(PKG, "src/lsp.mjs"), "--stdio"], KIT, init_options={"css": "apps/demo/src/app.css"},
               log_path=os.path.join(log_dir, "own-lsp.log"))
    since = time.monotonic()
    c.open(probe_ts)
    r = c.wait_note(lambda m, p: m == "textDocument/publishDiagnostics" and p["uri"] == uri(probe_ts), since, 20)
    ds = r[1]["diagnostics"] if r else []
    want_line = TS[:TS.index("cursor-pointer")].count("\n")
    want_col = len(TS[:TS.index("cursor-pointer")].split("\n")[-1])
    hits = [d for d in ds if d["range"]["start"]["line"] == want_line and d["range"]["start"]["character"] == want_col]
    res["own_checker"] = {
        "passed": bool(hits) and all(d["severity"] == 1 for d in hits),
        "expected_at": f"{want_line + 1}:{want_col + 1}",
        "ms": round((r[0] - since) * 1000, 1) if r else None,
        "diagnostics": [f'{d["range"]["start"]["line"] + 1}:{d["range"]["start"]["character"] + 1}-{d["range"]["end"]["character"] + 1} '
                        f'{"error" if d["severity"] == 1 else "warning"}: {d["message"]}' for d in ds],
    }
    c.shutdown()

    # 3. rust-analyzer.
    t0 = time.monotonic()
    c = Client([ra], KIT, language="rust", log_path=os.path.join(log_dir, "ra.log"),
               config={"rust-analyzer": {"procMacro": {"enable": True}, "cargo": {"buildScripts": {"enable": True}}}})
    c.open(probe_rs)
    labels = complete(c, probe_rs, RS, "Card::new().is", 14, lambda l: l.startswith("is_urgent"), tries=60)
    labels_all = complete(c, probe_rs, RS, "Card::new().", 12, lambda l: l.startswith("size"), tries=10)
    res["rust_analyzer"] = {
        "passed": any(l.startswith("is_urgent") for l in labels) and any(l.startswith("size") for l in labels_all),
        "seconds": round(time.monotonic() - t0, 1),
        "sample": [l for l in labels_all if l.split("(")[0] in ("is_urgent", "size", "style", "new")][:6] or labels_all[:8],
    }
    c.shutdown()
finally:
    for p in (probe_ts, probe_rs):
        if os.path.exists(p):
            os.remove(p)

json.dump(res, open(out, "w"), indent=1)
print(json.dumps(res, indent=1))
