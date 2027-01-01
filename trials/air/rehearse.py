"""The rehearsal on x86_64, in a virtual machine of a hosted job: `rehearse.py WORK WHAT…`.
WHAT: `batch` or `batch=a,b` (the parts in one go), `stops` (the three ways a run must stop). The
batch is started over ssh as it will be on the computer; the account and its two files are made the
way the computer's owner of the account makes them. No picture leaves the job."""
import os
import runpy  # noqa: F401
import secrets
import signal
import subprocess
import sys
import threading
import time
import traceback
from pathlib import Path
from types import SimpleNamespace

HERE = Path(__file__).resolve().parent
sys.path.insert(0, "os/tests")
import integrity_lib as lib  # noqa: E402

tmp, whats = Path(sys.argv[1]), sys.argv[2:]
# `size=WxH` among the words: the virtual screen's.
SIZE = next((w[5:].split("x") for w in whats if w.startswith("size=")), ["1280", "800"])
whats = [w for w in whats if not w.startswith("size=")]
# `only=a,b` among the words: run.py's --only.
ONLY = next((w[5:] for w in whats if w.startswith("only=")), "")
whats = [w for w in whats if not w.startswith("only=")]
guest_dir = tmp / "guest"
lib.A = SimpleNamespace(work=str(guest_dir), out=str(guest_dir), disk=str(tmp / "test.raw"),
                        enrolled_vars=lib.vmtest.enrolled_vars(str(tmp / "keys"), str(tmp / "enrolled.fd")))
v = lib.vm(lib.overlay("t"), "t", memory=9216, netdev_opts=",hostfwd=tcp:127.0.0.1:2222-:22",
           extra_args=["-vga", "none", "-device", f"virtio-vga,xres={SIZE[0]},yres={SIZE[1]}"])
KEY = tmp / "ssh-key"
failed = []


def guest(cmd, timeout=240):
    rc, text = v.run(cmd, timeout=timeout)
    if rc:
        raise RuntimeError(f"guest rc={rc}: {text[-1500:]}")
    return text


def verdict(name, good, detail=""):
    if not good:
        failed.append(name)
    print(f"REHEARSAL {'pass' if good else 'FAIL'} {name} | {str(detail)[:600]}", flush=True)


def run_py(*parts, only=""):
    return [sys.executable, "-Bu", str(HERE / "run.py"), "--account", "qa", "--host", "127.0.0.1", "--user", "root", "--port", "2222",
            "--key", str(KEY), "--out", str(tmp / "air"), "--no-pictures", *(["--only", only] if only else []), *parts]


def batch(parts):
    began = time.monotonic()
    rc = subprocess.run(run_py(*parts, only=ONLY), timeout=2400).returncode
    print(f"REHEARSAL batch {' '.join(parts)}: status {rc}, {round(time.monotonic() - began)} s", flush=True)


def leftover():
    """What a stopped run may leave: its devices, its process."""
    return guest("grep -c 'rouge air' /proc/bus/input/devices; pgrep -cf '[m]ain.py --account'; true").split()


def stop_case(name, act, undo=None):
    """Part a is started, and once its first window has come, ACT happens."""
    p = subprocess.Popen(run_py("a", only="files,notes,settings"), stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True,
                         start_new_session=True)
    seen, acted = [], None
    watchdog = threading.Timer(420, p.kill)
    watchdog.start()
    try:
        for line in p.stdout:
            print(line, end="", flush=True)
            seen.append(line)
            if acted is None and "A.files.window" in line:
                time.sleep(2)
                act(p)
                acted = time.monotonic()
        p.wait()
        took = round(time.monotonic() - acted, 1) if acted else None
    finally:
        watchdog.cancel()
    time.sleep(8)
    left = leftover()
    stop = [x.strip() for x in seen if x.startswith("STOP")]
    later = [x for x in seen if "A.notes." in x or "A.settings." in x]
    kept = guest("tail -n 1 /run/rouge-air/state/stops.log 2>/dev/null; true").strip()
    verdict(f"{name}: the run stops, nothing of ours stays, no later app is tried",
            acted is not None and left == ["0", "0"] and not later and kept.startswith("a: "),
            {"status": p.returncode, "seconds to end": took, "said": stop, "kept there": kept, "devices and processes left": left, "later lines": len(later)})
    guest("rm -f /run/rouge-air/state/stops.log; true")
    if undo:
        undo()


LOCK = ("python3 -I -c 'import glob,socket; s=socket.socket(socket.AF_UNIX); "
        "s.connect(glob.glob(\"/run/user/*/wayland-*.control\")[0]); s.sendall(b\"{\\\"cmd\\\":\\\"lock\\\"}\\n\"); print(s.recv(999))'")


def sleep_wait():
    """`sleep` as the computer's owner runs it: at READY FOR SLEEP the screen locks, as a wake leaves
    it, and the file is made."""
    batch(["account-open"])
    go = tmp / "awake"
    p = subprocess.Popen(run_py("sleep") + ["--go", str(go), "--sleep-by", "login"], stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True)
    lines, deadline = [], threading.Timer(900, p.kill)
    deadline.start()
    for line in p.stdout:
        print(line, end="", flush=True)
        lines.append(line)
        if line.startswith("READY FOR SLEEP"):
            guest(LOCK)
            time.sleep(5)
            go.touch()
    p.wait()
    deadline.cancel()
    verdict("sleep: both halves in one run, with the screen locked between", p.returncode == 0, {"status": p.returncode})
    batch(["clean"])


def stops():
    batch(["account-open"])
    # 1. Interrupted: the caller gets Control-C, as a person's terminal gives it to it and its ssh.
    stop_case("interrupted", lambda p: os.killpg(p.pid, signal.SIGINT))
    # 2. Another session in front: terminal 1, then back.
    tty = guest("cat /sys/class/tty/tty0/active").split()[-1].removeprefix("tty")
    stop_case("another session in front", lambda p: guest("chvt 1"), lambda: guest(f"chvt {tty}"))
    # 3. The screen locks. It is opened again by a new session of the account.
    stop_case("the screen locks", lambda p: print(guest(LOCK), flush=True),
              lambda: guest("rouge-session stop qa >/dev/null 2>&1; true", timeout=90))
    batch(["account-open", "clean"])


code = 0
try:
    v.start()
    v.login(240)
    subprocess.run(["ssh-keygen", "-q", "-t", "ed25519", "-N", "", "-C", "air", "-f", str(KEY)], check=True)
    pub = Path(f"{KEY}.pub").read_text().strip()
    guest(f"mkdir -p -m 700 /root/.ssh && echo '{pub}' >> /root/.ssh/authorized_keys && systemctl start sshd")
    # The two files, as the computer's owner of the account makes them. The password is random and is
    # never printed.
    secret = tmp / "pw"
    secret.touch(mode=0o600)
    secret.write_text("p" + secrets.token_hex(12) + "\n")
    lib.push_file(v, str(secret), "/run/rouge-apps-test-password")
    secret.unlink()
    guest("chown root:root /run/rouge-apps-test-password && chmod 600 /run/rouge-apps-test-password && "
          "printf 'qa\\n' > /run/rouge-apps-test-account && chmod 644 /run/rouge-apps-test-account")
    # The computer's own administrator, closed: without one, qa could not be wiped.
    guest("NEWPASSWORD=$(head -c 18 /dev/urandom | base64) rouge-accounts create other --admin --size 1G >/dev/null 2>&1", timeout=600)
    for what in whats:
        if what == "stops":
            stops()
        elif what == "sleep-wait":
            sleep_wait()
        elif what == "sleep":
            # The first half, then the screen locked as after a wake, then the second.
            batch(["g-before"])
            guest(LOCK)
            time.sleep(3)
            batch(["g-after", "clean"])
        elif what == "command":
            batch(["account-open"])
            guest("install -d -o qa -g qa /home/qa/config/desktop && echo '{\"shortcutKey\":\"command\"}' > /home/qa/config/desktop/keyboard.json && "
                  "chown qa:qa /home/qa/config/desktop/keyboard.json && sleep 3")
            batch(["all"])
            batch(["g-before", "g-after", "clean"])
        else:
            batch((what.partition("=")[2] or "account-open,a,b,clean").split(","))
    batch(["account-close"])
except Exception:  # noqa: BLE001
    traceback.print_exc()
    code = 1
finally:
    if v.alive():
        try:
            v.poweroff(60)
        finally:
            v.stop()
    else:
        v.stop()
sys.exit(code or (1 if failed else 0))
