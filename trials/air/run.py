#!/usr/bin/env python3
"""The batch of T3028 against an installed system over ssh, from the computer that has the key.

    run.py --account qa [--host H --user root --key FILE --port N] [--out DIR] PART…

Host, user, key and port come from the options or from AIR_HOST, AIR_USER, AIR_KEY, AIR_PORT, never
from a file in the tree, and are not printed. The system has root's marker of the test account
(/run/rouge-apps-test-account) and its password (/run/rouge-apps-test-password, 0600); neither is
brought back. PART: account-open a b c d e f g-before g-after clean account-close, or `all`
(account-open a b f c d e clean: the most first). `sleep` is g-before, a wait
for a sleep and a wake that someone else makes, and g-after. A part that stops (another session in front, the
screen locked, interrupted) ends the run; `clean`, which gives no input, still runs. Pictures and the
log come to DIR (default build/air/<time>/)."""
import argparse
import io
import os
import re
import select
import signal
import subprocess
import sys
import tarfile
import threading
import time
from pathlib import Path

HERE = Path(__file__).resolve().parent
# What gives the most first, should the turn be cut short.
ALL = ["account-open", "a", "b", "f", "c", "d", "e", "h", "clean"]
PARTS = ALL + ["g-before", "g-after", "sleep", "account-close"]
REMOTE = "/run/rouge-air"


class Target:
    def __init__(self, a):
        self.interrupted = threading.Event()
        self.secret = [w for w in (a.host, a.key) if w]
        self.ssh = ["ssh", "-p", str(a.port), "-o", "BatchMode=yes", "-o", "ConnectTimeout=20",
                    "-o", "ServerAliveInterval=5", "-o", "ServerAliveCountMax=4", "-o", "LogLevel=ERROR"]
        # This computer's own record of the host's key where it has one, and nothing but that key then. A
        # new key is taken only where there is none, into a file of the batch's own.
        name = a.host if str(a.port) == "22" else f"[{a.host}]:{a.port}"
        if subprocess.run(["ssh-keygen", "-F", name], capture_output=True).returncode == 0:
            self.ssh += ["-o", "StrictHostKeyChecking=yes"]
        else:
            self.ssh += ["-o", "StrictHostKeyChecking=accept-new", "-o", f"UserKnownHostsFile={a.known_hosts}"]
        if a.key:
            self.ssh += ["-i", a.key, "-o", "IdentitiesOnly=yes"]
        self.ssh.append(f"{a.user}@{a.host}")

    def scrub(self, text):
        for s in self.secret:
            text = text.replace(s, "<target>")
        return text

    def run(self, command, data=None, timeout=120):
        p = subprocess.run(self.ssh + [command], input=data, capture_output=True, timeout=timeout)
        return p.returncode, p.stdout, self.scrub(p.stderr.decode(errors="replace"))

    def stream(self, command, log, limit):
        """Runs COMMAND, printing its lines; a word goes to it every few seconds, so that it knows
        that its caller is there. Returns its status."""
        p = subprocess.Popen(self.ssh + [command], stdin=subprocess.PIPE, stdout=subprocess.PIPE, stderr=subprocess.STDOUT,
                             start_new_session=True)  # Control-C is ours to pass on: the run then says that it stopped
        done = threading.Event()

        def beat():
            told = time.monotonic()
            while not done.wait(0.5):
                if self.interrupted.is_set():
                    try:
                        p.stdin.close()  # the run sees its caller gone
                    except OSError:
                        pass
                    return
                if time.monotonic() - told < 5:
                    continue
                told = time.monotonic()
                try:
                    p.stdin.write(b".\n")
                    p.stdin.flush()
                except (OSError, ValueError):
                    return

        def end():
            if not done.wait(limit):
                p.kill()

        for fn in (beat, end):
            threading.Thread(target=fn, daemon=True).start()
        try:
            for raw in p.stdout:
                line = self.scrub(raw.decode(errors="replace"))
                print(line, end="", flush=True)
                log.write(line)
                log.flush()
            return p.wait()
        finally:
            done.set()
            if p.poll() is None:
                p.kill()


def bundle():
    data = io.BytesIO()
    with tarfile.open(fileobj=data, mode="w:gz") as t:
        for f in sorted((HERE / "guest").glob("*.py")):
            t.add(f, arcname=f.name)
    return data.getvalue()


def fetch(target, out):
    """Brings the pictures taken so far, and takes away there those that came."""
    try:
        rc, data, _ = target.run(f"cd {REMOTE}/out 2>/dev/null && find . -name '*.png' -print0 | tar --null -T - -cf -", timeout=300)
        if rc or not data:
            return
        came = []
        with tarfile.open(fileobj=io.BytesIO(data)) as t:
            for m in t.getmembers():
                name = os.path.basename(m.name)
                if m.isfile() and name.endswith(".png") and re.fullmatch(r"[A-Za-z0-9._-]+", name):
                    # The part's own counter starts again at each part.
                    (out / f"{int(m.mtime)}-{name}").write_bytes(t.extractfile(m).read())
                    came.append(name)
        if came:
            target.run(f"cd {REMOTE}/out && rm -f -- {' '.join(came)}")
    except (subprocess.TimeoutExpired, tarfile.TarError, OSError) as e:
        print(f"note: the pictures did not come ({type(e).__name__})", flush=True)


def wait_for_wake(target, go):
    """Says READY FOR SLEEP and waits, ten minutes at most, for the file GO or a Return here; then for
    the system to answer. Nothing is connected meanwhile, and nothing here makes it sleep."""
    go.unlink(missing_ok=True)
    print(f"READY FOR SLEEP: when the system has slept and woken, make the file {go} or press Return", flush=True)
    end = time.monotonic() + 600
    while not go.exists():
        if target.interrupted.is_set() or time.monotonic() > end:
            return False
        if sys.stdin.isatty() and select.select([sys.stdin], [], [], 1)[0]:
            sys.stdin.readline()
            break
        time.sleep(1)
    end = time.monotonic() + 180
    while time.monotonic() < end and not target.interrupted.is_set():
        try:
            if target.run("true", timeout=30)[0] == 0:
                return True
        except subprocess.TimeoutExpired:
            pass
        time.sleep(3)
    return False


def main():
    p = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    p.add_argument("--account", required=True)
    p.add_argument("--host", default=os.environ.get("AIR_HOST"))
    p.add_argument("--user", default=os.environ.get("AIR_USER", "root"))
    p.add_argument("--key", default=os.environ.get("AIR_KEY"))
    p.add_argument("--port", default=os.environ.get("AIR_PORT", "22"))
    p.add_argument("--out", type=Path, default=HERE.parents[1] / "build/air" / time.strftime("%Y%m%d-%H%M%S"))
    p.add_argument("--no-pictures", action="store_true", help="leave them on the system (a hosted job's files are public)")
    p.add_argument("--go", type=Path, help="of `sleep`: the file that says the system woke (default DIR/awake)")
    p.add_argument("--sleep-by", choices=["login"], help="of g-after: the sleep is asked of the login service (systemctl suspend), so the screen must be locked after it")
    p.add_argument("--only", default="", help="of part a, these apps alone; of part h, of preview,cosmos,taskmanager,devmode (comma list)")
    p.add_argument("parts", nargs="+", choices=PARTS + ["all"])
    a = p.parse_args()
    if not a.host or not a.account.isalnum() or not all(w.isalnum() for w in a.only.split(",") if w):
        p.error("a host (--host or AIR_HOST), an account and --only of plain words")
    a.out.mkdir(parents=True, exist_ok=True)
    a.known_hosts = a.out.parent / "known_hosts"
    target = Target(a)
    rc, _, err = target.run(f"install -d -m 700 {REMOTE} {REMOTE}/code && tar -xzf - -C {REMOTE}/code", bundle())
    if rc:
        sys.exit(f"the code did not go over: {err[-300:]}")
    results, stopped = [], False
    # Control-C: the run on the system sees its caller gone and stops; nothing more is started here.
    interrupted = target.interrupted
    signal.signal(signal.SIGINT, lambda *_: interrupted.set())
    with open(a.out / "run.log", "a") as log:
        todo = [x for one in a.parts for x in (ALL if one == "all" else ["g-before", "wait", "g-after"] if one == "sleep" else [one])]
        for part in todo:
            if stopped and part != "clean":
                continue
            if interrupted.is_set():
                break
            if part == "wait":
                awake = bool(results) and results[-1][:2] == ("g-before", 0) and wait_for_wake(target, a.go or a.out / "awake")
                if not awake:
                    print("note: no second half: the first did not pass, or nothing said within ten minutes that the system woke")
                    results.append(("sleep", 1, 0))
                continue
            if part == "g-after" and results and results[-1][0] == "sleep":
                continue
            print(f"######## {part}", flush=True)
            now = f"--now {time.time():.1f}" if part == "g-after" else ""
            if part == "g-after" and a.sleep_by:
                now += f" --sleep-by {a.sleep_by}"
            only = f"--only {a.only}" if a.only else ""
            began = time.time()
            ended = threading.Event()

            def meanwhile():
                # A turn cut short still leaves what was seen up to then.
                while not ended.wait(8):
                    fetch(target, a.out)

            taking = threading.Thread(target=meanwhile, daemon=True)
            if not a.no_pictures:
                taking.start()
            try:
                rc = target.stream(f"python3 -IBu {REMOTE}/code/main.py --account {a.account} --heartbeat {only} {now} {part}", log, 960)
            finally:
                ended.set()
                if taking.is_alive():
                    taking.join()
            results.append((part, rc, round(time.time() - began)))
            stopped = stopped or rc not in (0, 1)
            if not a.no_pictures:
                fetch(target, a.out)
    if interrupted.is_set():
        print("RESULT interrupted: `clean` takes away what the parts made")
    for part, rc, seconds in results:
        word = {0: "passed", 1: "failed checks", 3: "STOPPED"}.get(rc, f"ended with {rc}")
        print(f"RESULT {part}: {word}, {seconds} s")
    if not stopped and "clean" in a.parts + (ALL if "all" in a.parts else []):
        target.run(f"rm -rf {REMOTE}")
    sys.exit(max((min(rc, 3) if rc >= 0 else 3) for _, rc, _ in results) if results else 2)


if __name__ == "__main__":
    main()
