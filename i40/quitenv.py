"""T3061: what a sandboxed app sees of the desktop, which Kit's newer Command-Q asks for."""
import os
import sys

sys.path.insert(0, os.path.join(os.getcwd(), "i40") if os.path.isdir("i40") else os.path.dirname(os.path.abspath(__file__)))
from head import *  # noqa: E402,F401,F403

d = D  # noqa: F821
p = begin(d, OUT)  # noqa: F821
for app in ("com.rougeos.Preview", "com.rougeos.Notes"):
    said = d.sh(f"systemd-run --user --wait --pipe --quiet --collect -- flatpak run --command=printenv {app} XDG_CURRENT_DESKTOP 2>&1 | tail -3; true")
    verdict(f"{app}: XDG_CURRENT_DESKTOP in the sandbox names Rouge", "Rouge" in said.strip().split(":"), said=said.strip())
print(d.sh("flatpak list --app --columns=application 2>&1; true"), flush=True)
summary()
