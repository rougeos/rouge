#!/usr/bin/env python3
"""Follow-up to rust_editor_check.py: what rust-analyzer shows *while typing* (no save), with
both diagnostic models (pushed publishDiagnostics and pulled textDocument/diagnostic), and
whether the macro is re-expanded on each keystroke (a variant added in the macro appears in
completion at the use site without saving).

    python3 -I dev/rust_ra_typing.py RUST_ANALYZER [OUT.json]
"""
import json, os, sys, time

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.dirname(HERE)
sys.path.insert(0, os.path.join(ROOT, "ts", "dev"))
from lsp import Client, pos_of, uri  # noqa: E402

RA = sys.argv[1]
OUT = sys.argv[2] if len(sys.argv) > 2 else os.path.join(ROOT, "results", "rust-editor-typing.json")
WS = os.path.join(ROOT, "rust")
F = os.path.join(WS, "editor-probe", "src", "lib.rs")
ORIG = open(F, encoding="utf-8").read()
cfg = {"procMacro": {"enable": True}, "checkOnSave": False, "numThreads": 2,
       "cachePriming": {"enable": True, "numThreads": 2},
       "diagnostics": {"enable": True, "experimental": {"enable": True}}}
env = dict(os.environ, CARGO_BUILD_JOBS="2", CARGO_TARGET_DIR=os.path.expanduser("~/tiwi-spike/rust/target-ra"))
c = Client([RA], WS, init_options=cfg, env=env, config={"rust-analyzer": cfg}, language="rust",
           log_path=os.path.expanduser("~/tiwi-spike/rust/ra-typing.log"))
c.open(F)
c.quiescent(timeout=600)
res = {}


def pulled():
    r = c.request("textDocument/diagnostic", {"textDocument": {"uri": uri(F)}}, timeout=30)
    v = r.get("result") or {}
    return [{"code": d.get("code"), "line": d["range"]["start"]["line"] + 1,
             "cols": [d["range"]["start"]["character"] + 1, d["range"]["end"]["character"] + 1],
             "message": d["message"][:200]} for d in v.get("items", [])] if "result" in r else r.get("error")


def pushed(since):
    ps = [p for (t, m, p) in c.notes if t >= since and m == "textDocument/publishDiagnostics" and p["uri"] == uri(F)]
    return [{"code": d.get("code"), "line": d["range"]["start"]["line"] + 1, "message": d["message"][:200]}
            for d in (ps[-1]["diagnostics"] if ps else [])]


res["clean file, pulled"] = pulled()
cases = [
    ("unknown class in a variant string", ORIG.replace("\"shadow-red-200\"", "\"shadow-red-200 bg-nope-500\"")),
    ("unknown enum option", ORIG.replace("CardSize::Large", "CardSize::Huge")),
    ("wrong argument type", ORIG.replace("is_urgent(urgent)", "is_urgent(3)")),
]
for name, text in cases:
    t0 = time.monotonic()
    c.change(F, text)
    time.sleep(3)
    res[name] = {"pulled": pulled(), "pushed_within_3s": pushed(t0)}
    c.change(F, ORIG)
    time.sleep(1)

# Re-expansion while typing: add a variant in the macro, complete at the use site, unsaved.
text = ORIG.replace("        is_urgent: \"shadow-red-200\",", "        is_urgent: \"shadow-red-200\",\n        is_flat: \"shadow-none\",") \
           .replace("let c = Card::new().is_urgent(urgent).size(CardSize::Large);", "let c = Card::new().is_f;")
t0 = time.monotonic()
c.change(F, text)
r = c.request("textDocument/completion", {"textDocument": {"uri": uri(F)}, "position": pos_of(text, "Card::new().is_f;", 16)}, timeout=30)
v = r.get("result") or {}
items = v.get("items", []) if isinstance(v, dict) else v
res["new variant completes at the use site before saving"] = {
    "labels": [i["label"] for i in items][:10], "elapsed_s": round(time.monotonic() - t0, 3)}
c.change(F, ORIG)
c.shutdown()
json.dump(res, open(OUT, "w"), indent=1, ensure_ascii=False)
print(json.dumps(res, indent=1, ensure_ascii=False))
