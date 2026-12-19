"""T252: canvas.switch's measurement (tests/conformance/switch_checks.switch_measure, as the
conformance job runs it) N times with the Images entries in the canvas and N times without them
(apps/canvas/entries/images.canvas.tsx moved aside), alternating, in one session. Writes one JSON
line per run: the variant, the summary, each switch in order (entry, frames, pressedAt), and the
image trace lines with their times (KIT_IMAGE_TRACE). Inside a session (tests/lib/session.sh)."""
import json, os, re, shutil, sys
HERE = os.path.dirname(os.path.abspath(__file__))
KIT = os.path.abspath(os.path.join(HERE, "..", ".."))
sys.path.insert(0, os.path.join(KIT, "tests", "lib"))
sys.path.insert(0, os.path.join(KIT, "tests", "conformance"))
os.environ["KIT_IMAGE_TRACE"] = "1"
from kitapp import RUN  # noqa: E402
from switch_checks import switch_measure  # noqa: E402

n = int(sys.argv[1]) if len(sys.argv) > 1 else 10
f = os.path.join(KIT, "apps", "canvas", "entries", "images.canvas.tsx")
aside = os.path.join(RUN, "images.canvas.tsx.aside")
for i in range(2 * n):
    variant = "with" if i % 2 == 0 else "without"
    if variant == "without":
        shutil.move(f, aside)
    try:
        m = switch_measure(rounds=2, name="switch")
    finally:
        if variant == "without":
            shutil.move(aside, f)
    log = open(os.path.join(RUN, "switch", "canvas.log"), errors="replace").read()
    images = re.findall(r"kit: image (?:trace|request|timer) .*", log)
    switches = [{"entry": l["entry"].split(":", 1)[-1], "round": l["round"], "frames": l.get("toPresentedFrames"), "at": l.get("pressedAt")}
                for l in m["lines"] if l.get("event") == "switch"]
    print(json.dumps({"run": i, "variant": variant, "summary": m["summary"], "others_cores": m["others"].cores,
                      "switches": switches, "images": images}), flush=True)
