#!/usr/bin/env python3
"""Two pages on the test account's loopback, for Cosmos. As the test account: `serve`."""
import os
import subprocess
import sys

ENTER = "/usr/libexec/rouge-person-net/enter"
WORK = os.path.join(os.environ["XDG_RUNTIME_DIR"], "i40-pages")
PAGES = {"first.html": ("Rouge article one", "#00ff80", "second.html"), "second.html": ("Rouge article two", "#ff8000", "first.html"),
         "third.html": ("Rouge article three", "#8000ff", "first.html")}
os.makedirs(WORK, exist_ok=True)
for name, (title, color, to) in PAGES.items():
    with open(f"{WORK}/{name}", "w") as f:
        f.write(f"<!DOCTYPE html><meta charset=utf-8><title>{title}</title><body style='margin:0;background:{color}'>"
                f"<h1>{title}</h1><a href='{to}' style='display:block;height:70vh;font-size:40px'>go on to {to}</a>"
                "<input aria-label='field' style='font-size:30px;width:90%'>")
subprocess.run(["chmod", "-R", "a+rX", WORK], check=True)
subprocess.run(["systemd-run", "--user", "--quiet", "--unit=i40-pages", "--collect", "--", ENTER,
                "/usr/bin/python3", "-I", "-u", "-m", "http.server", "-b", "127.0.0.1", "-d", WORK, "8767"], check=True)
subprocess.run([ENTER, "/usr/bin/bash", "-c", "for i in $(seq 40); do sleep 0.5; (exec 3<>/dev/tcp/127.0.0.1/8767) 2>/dev/null && exit 0; done; exit 1"], check=True)
print("served")
