"""arm64 backend: my own mac-vm. `python3 -I arm.py setup|ui|shot NAME|...` for discovery."""
import json
import os
import subprocess
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
from drive import Desk  # noqa: E402

TREE = os.path.dirname(HERE)
MAIN = os.path.dirname(os.path.dirname(os.path.dirname(TREE)))
VM = f"{MAIN}/build/mac-vm-i39-files"
ENV = {**os.environ, "MAC_VM_DIR": VM, "MAC_VM_SSH_PORT": "2307"}


def vm(*words, timeout=600, data=None):
    r = subprocess.run([f"{TREE}/os/tools/mac-vm", *words], env=ENV, capture_output=True, text=True, timeout=timeout, input=data)
    if r.returncode:
        raise RuntimeError(f"mac-vm {words[0]}: {(r.stdout + r.stderr)[-1500:]}")
    return r.stdout


def guest(cmd, timeout=240):
    return vm("ssh", cmd, timeout=timeout)


def push():
    guest("mkdir -p /run/g7 && chmod 755 /run/g7")
    for src, dst in ((f"{HERE}/software-guest.py", "software-guest.py"), (f"{HERE}/repo.py", "repo.py"), (f"{HERE}/flatpak-repo.sh", "flatpak-repo.sh"), (f"{HERE}/guest.py", "probe.py"), (f"{TREE}/os/tests/first-question-guest.py", "g38.py"), (f"{TREE}/os/tests/guest_lib.py", "guest_lib.py")):
        text = open(src).read()
        import base64
        b = base64.b64encode(text.encode()).decode()
        guest(f"echo {b} | base64 -d > /run/g7/{dst} && chmod 644 /run/g7/{dst}")


os.makedirs(f"{TREE}/build/shots", exist_ok=True)
D = Desk(guest, f"{VM}/qmp.sock", f"{TREE}/build/shots")

if __name__ == "__main__" and len(sys.argv) > 2 and sys.argv[1] == "run":
    import runpy
    push()
    runpy.run_path(f"{HERE}/{sys.argv[2]}", init_globals={"D": D}, run_name="scenario")
