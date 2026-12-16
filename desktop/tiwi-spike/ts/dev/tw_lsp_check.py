#!/usr/bin/env python3
"""Editor support inside styled templates, scripted: the Tailwind CSS language server
(@tailwindcss/language-server, the engine of the Tailwind CSS IntelliSense extension) over a
TypeScript file written in the styled form, with the settings Tiwi's README gives. For each
position (base template, boolean variant string, grouped variant string, an extension
`tiwi(Base)`, a plain className for reference) it records completion, the resolved item for one
class, hover, and the diagnostics the server publishes.

    dev/tw_lsp_check.py LANGUAGE_SERVER_BIN [OUT.json]
"""
import json, os, sys, time

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from lsp import Client, pos_of, uri  # noqa: E402

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.dirname(HERE)
server = sys.argv[1]
out = sys.argv[2] if len(sys.argv) > 2 else os.path.join(ROOT, "results", "tw-lsp-ts.json")
probe = os.path.join(ROOT, "app/src/styled/Probe.tsx")

TEXT = '''import { tiwi } from "tiwi-rune";

export const Card = tiwi.view`
  p-2 bg-surface hover:bg-raised shadow-md
  bg-
  ${{
    isUrgent: "shadow-red-200 bg-",
    size: { small: "p-3 text-sm bg-", large: "p-5 text-xl" },
  }}
`;

export const Big = tiwi(Card)`spring-bouncy enter-`;
export const Clash = tiwi.view`p-2 p-4 z-10 bg-nope space-x-2`;
export const plain = <view className="bg-" />;
'''

SETTINGS = {
    "editor": {"tabSize": 2},
    "tailwindCSS": {
        # From Tiwi's README.
        "classFunctions": ["tiwi", "tiwi\\.[a-z-]+"],
        "experimental": {"classRegex": [[
            "tiwi(?:\\.[\\w-]+)?(?:\\([^)]*\\)|<)[^`]*(`[\\s\\S]*?`);",
            "(?:[\"'`]|}}(?!}))([^\"'`$}]*)[\"'`$]",
        ]]},
        "includeLanguages": {},
        "emmetCompletions": False,
        "classAttributes": ["class", "className"],
        "showPixelEquivalents": True,
        "rootFontSize": 16,
        "colorDecorators": True,
        "hovers": True,
        "suggestions": True,
        "codeActions": True,
        "validate": True,
        "lint": {"cssConflict": "warning", "invalidApply": "error", "invalidScreen": "error", "invalidVariant": "error",
                 "invalidConfigPath": "error", "invalidTailwindDirective": "error", "recommendedVariantOrder": "warning",
                 "usedBlocklistedClass": "warning"},
        "files": {"exclude": ["**/.git/**", "**/node_modules/**", "**/dist/**", "**/run/**"]},
    },
}

POSITIONS = [
    ("base template", "  bg-\n", 4),
    ("boolean variant string", 'shadow-red-200 bg-"', 18),
    ("grouped variant string", 'text-sm bg-"', 11),
    ("extension tiwi(Base)", "spring-bouncy enter-", 20),
    ("outside a class string (control)", "isUrgent", 4),
    ("plain className (reference)", 'className="bg-', 14),
]
HOVERS = [
    ("base template", "bg-surface", 3),
    ("boolean variant string", "shadow-red-200", 3),
    ("grouped variant string", "text-sm", 2),
    ("our addition (rune.css)", "spring-bouncy", 3),
]

open(probe, "w").write(TEXT)
res = {"server": os.path.basename(server), "positions": {}, "hovers": {}}
t0 = time.monotonic()
c = Client([server, "--stdio"], ROOT, config=SETTINGS, log_path=os.path.join(ROOT, "run", "tw-lsp.log"))
res["initialize_s"] = round(time.monotonic() - t0, 2)
c.open(probe)
time.sleep(4)


def items_of(r):
    v = r.get("result") or {}
    return v.get("items", v) if isinstance(v, dict) else v


def complete(needle, off):
    p = pos_of(TEXT, needle, off)
    for attempt in range(10):
        r = c.request("textDocument/completion", {"textDocument": {"uri": uri(probe)}, "position": p}, timeout=30)
        items = items_of(r) or []
        if items:
            return r, items
        time.sleep(1)
    return r, []


for name, needle, off in POSITIONS:
    r, items = complete(needle, off)
    labels = [i["label"] for i in items]
    entry = {"count": len(labels), "elapsed_s": r.get("elapsed"), "sample": labels[:8]}
    pick = next((i for i in items if i["label"] in ("bg-red-500", "enter-slide-up")), None)
    if pick:
        rr = c.request("completionItem/resolve", pick, timeout=20).get("result", {})
        entry["resolved"] = {"label": rr.get("label"), "kind": rr.get("kind"), "detail": rr.get("detail"),
                             "documentation": rr.get("documentation")}
    entry["ours_listed"] = [l for l in labels if l.startswith(("enter-", "exit-", "spring", "loop-"))][:12]
    res["positions"][name] = entry

for name, needle, off in HOVERS:
    p = pos_of(TEXT, needle, off)
    r = c.request("textDocument/hover", {"textDocument": {"uri": uri(probe)}, "position": p}, timeout=20)
    v = (r.get("result") or {}).get("contents")
    res["hovers"][name] = {"hovered": needle, "contents": v if v else None, "elapsed_s": r.get("elapsed")}

time.sleep(2)
diags = [p for (_, m, p) in c.notes if m == "textDocument/publishDiagnostics" and p["uri"] == uri(probe)]
last = diags[-1]["diagnostics"] if diags else []
res["diagnostics"] = [{"line": d["range"]["start"]["line"] + 1, "col": d["range"]["start"]["character"] + 1,
                       "severity": d.get("severity"), "code": d.get("code"), "message": d["message"]} for d in last]
c.shutdown()
os.remove(probe)
json.dump(res, open(out, "w"), indent=1)
print(json.dumps(res, indent=1)[:6000])
