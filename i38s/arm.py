"""arm64 backend: this agent's own mac-vm, already made and started. `arm.py SCENARIO...`"""
import base64
import os
import runpy
import secrets
import subprocess
import sys
import traceback

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
from drive import Desk  # noqa: E402

TREE = os.path.dirname(HERE)
MAIN = os.path.dirname(os.path.dirname(os.path.dirname(TREE)))
VM = f"{MAIN}/build/mac-vm-i38-settings"
ENV = {**os.environ, "MAC_VM_DIR": VM, "MAC_VM_SSH_PORT": "2309"}


def guest(cmd, timeout=240):
    r = subprocess.run([f"{TREE}/os/tools/mac-vm", "ssh", cmd], env=ENV, capture_output=True, text=True, timeout=timeout)
    if r.returncode:
        raise RuntimeError(f"guest rc={r.returncode}: {(r.stdout + r.stderr)[-1500:]}")
    return r.stdout


class Hidden:
    """Standard output without the account's password, whatever prints it."""

    def __init__(self, inner, word):
        self.inner, self.word = inner, word

    def write(self, text):
        return self.inner.write(text.replace(self.word, "***"))

    def flush(self):
        self.inner.flush()


kept = f"{TREE}/build/arm-pw"  # untracked, read by its owner alone: a machine switched off keeps its account
password = open(kept).read().strip() if os.path.exists(kept) else "p" + secrets.token_hex(6)
guest("mkdir -p /run/g7 && chmod 755 /run/g7")
for src, dst in ((f"{HERE}/guest.py", "probe.py"), (f"{TREE}/os/tests/first-question-guest.py", "g38.py"), (f"{TREE}/os/tests/guest_lib.py", "guest_lib.py")):
    b = base64.b64encode(open(src, "rb").read()).decode()
    guest(f"echo {b} | base64 -d > /run/g7/{dst} && chmod 644 /run/g7/{dst}")
try:
    guest(f"test -e /run/g7/pw || (umask 077; printf %s {password} > /run/g7/pw)")
    password = guest("cat /run/g7/pw").strip()
except Exception:  # noqa: BLE001
    raise SystemExit("the guest did not take the password file") from None

sys.stdout, sys.stderr = Hidden(sys.stdout, password), Hidden(sys.stderr, password)
out = f"{TREE}/build/arm"
os.makedirs(out, exist_ok=True)
D = Desk(guest, f"{VM}/qmp.sock", out)
D.size, D.password, D.account_size, D.pin = (1280, 800), password, "18G", "58d9383cfd"
for scenario in sys.argv[1:]:
    print(f"######## {scenario}", flush=True)
    try:
        runpy.run_path(f"{HERE}/{scenario}", init_globals={"D": D, "OUT": out}, run_name="scenario")
    except Exception:  # noqa: BLE001
        traceback.print_exc()
