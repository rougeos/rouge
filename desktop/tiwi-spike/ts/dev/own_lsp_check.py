#!/usr/bin/env python3
"""Our language server (packages/tiwi-rune/src/lsp.mjs), driven like an editor: a styled file is
opened, then edited keystroke by keystroke into a mistake and back; each change is followed by the
diagnostics the server publishes, with the time from the change to the diagnostics.

    dev/own_lsp_check.py [OUT.json]
"""
import json, os, sys, time

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from lsp import Client, uri  # noqa: E402

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.dirname(HERE)
out = sys.argv[1] if len(sys.argv) > 1 else os.path.join(ROOT, "results", "own-lsp-ts.json")
probe = os.path.join(ROOT, "app/src/styled/Probe2.tsx")

BASE = '''import { tiwi } from "tiwi-rune";

export const Card = tiwi.view`
  p-2 bg-surface shadow-md shadow-neutral-200
  ${{
    isUrgent: "shadow-red-200@",
    size: { small: "p-3", large: "p-5 rounded-xl" },
  }}
`;
'''
# Steps: what is typed at the "@" marker (the marker itself is removed).
STEPS = ["", " z", " z-1", " z-10", " z-10 bg-nop", " z-10 bg-nope", " ring-2", " space-x-2", ""]

res = {"steps": []}
t0 = time.monotonic()
c = Client(["/opt/node-v26.15.0/bin/node", os.path.join(ROOT, "packages/tiwi-rune/src/lsp.mjs"), "--stdio"], ROOT,
           init_options={"css": "app/src/app.css"}, log_path=os.path.join(ROOT, "run", "own-lsp.log"))
res["initialize_s"] = round(time.monotonic() - t0, 3)
open(probe, "w").write(BASE.replace("@", ""))
since = time.monotonic()
c.open(probe)


def wait_diags(since):
    r = c.wait_note(lambda m, p: m == "textDocument/publishDiagnostics" and p["uri"] == uri(probe), since, 10)
    return r


r = wait_diags(since)
res["open"] = {"ms": round((r[0] - since) * 1000, 1), "diagnostics": [d["message"] for d in r[1]["diagnostics"]]}
for typed in STEPS:
    text = BASE.replace("@", typed)
    since = time.monotonic()
    c.change(probe, text)
    r = wait_diags(since)
    ds = r[1]["diagnostics"] if r else []
    res["steps"].append({"typed": typed, "ms": round((r[0] - since) * 1000, 1) if r else None, "diagnostics": [
        {"at": f'{d["range"]["start"]["line"] + 1}:{d["range"]["start"]["character"] + 1}-{d["range"]["end"]["character"] + 1}',
         "severity": "error" if d["severity"] == 1 else "warning", "message": d["message"]} for d in ds]})
c.shutdown()
os.remove(probe)
json.dump(res, open(out, "w"), indent=1)
print(json.dumps(res, indent=1))
