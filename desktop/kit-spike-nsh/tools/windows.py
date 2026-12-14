#!/usr/bin/env python3
"""Lists the windows of the sway session: app id, title, pid, size."""
import json, subprocess

def walk(n):
    if n.get("pid"):
        r = n["rect"]
        print(n.get("app_id"), repr(n.get("name")), n["pid"], f'{r["width"]}x{r["height"]}', "visible" if n.get("visible") else "hidden")
    for c in n.get("nodes", []) + n.get("floating_nodes", []):
        walk(c)

walk(json.loads(subprocess.run(["swaymsg", "-t", "get_tree"], capture_output=True, text=True).stdout))
