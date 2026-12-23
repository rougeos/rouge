"""toolkits.py's JSON lines made short, one a case: what was sent, how far
the content moved up to the stop and after it (its own glide)."""
import json
import sys

for line in sys.stdin:
    line = line.strip()
    try:
        r = json.loads(line)
    except ValueError:
        print(line[:300], flush=True)
        continue
    if "case" in r and "bar" in r:
        print(f"  {r['toolkit']:10} {r['case']:16} bar {r['bar']} edge {r['edge']}", flush=True)
    elif "case" in r:
        f = r.get("follow") or {}
        print(f"  {r['toolkit']:10} {r['case']:20} #{r.get('rep', 0)} sent {r['sent']:9} during {r['during']:9} "
              f"after {r['after']:9} till_ms {r.get('after_last_ms')} ratio {f.get('ratio')} lag {f.get('lag_ms')}", flush=True)
    elif "version" in r:
        print(f"  {r['toolkit']} {r['version']}", flush=True)
    elif "error" in r:
        print(f"  ERROR {r['toolkit']} {r['error']} {r.get('log', '')[-600:]}", flush=True)
    elif "known_by_its_libraries" in r:
        print(f"  {r['toolkit']} maps {r['known_by_its_libraries']}", flush=True)
    else:
        print(line[:300], flush=True)
