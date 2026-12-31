"""toolkits.py's lines, short."""
import json
import sys

for line in sys.stdin:
    r = json.loads(line)
    if "case" in r:
        o = r.get("ours") or {}
        print(f"{r['case']:11} sent {r['sent']:8} during {r['during']:8} after {r['after']:8} last moved {r['after_last_ms']} ms"
              f"  ours would go {o.get('far')}", flush=True)
    else:
        print(line.strip()[:900], flush=True)
