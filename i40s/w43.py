"""Image 43: image 40's Cosmos part unchanged (apps.py), then two more fresh starts on its first page with what is kept."""
import os
import runpy
import sys
import time

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
D.pin = "28792d7962"  # noqa: F821
old = runpy.run_path(f"{HERE}/apps.py", init_globals={"D": D, "OUT": OUT}, run_name="scenario")  # noqa: F821
from evidence43 import watch  # noqa: E402

p, COSMOS = old["p"], old["COSMOS"]
for n in (1, 2):
    p.sh(f"flatpak kill {COSMOS} 2>/dev/null; true")
    time.sleep(3)
    since = p.sh("date +%s").strip()
    old["cosmos_open"]()
    old["press"](p, COSMOS, "cosmos-address")
    p.d.key("ctrl+a")
    p.d.type("http")
    p.d.key("shift+semicolon")
    p.d.type("//127.0.0.1:8767/first.html\n")
    watch(p, OUT, f"first-start{n}", since)  # noqa: F821
