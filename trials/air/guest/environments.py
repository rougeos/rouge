"""Developer Mode and the test account's environments, as Settings and Terminal have them."""
import base64
import json
import os

from report import hide
from session import password, until

RE = "/usr/libexec/rouge-environments/rouge-env"
# Settings' own call (com.rougeos.Accounts.SetDevMode), as the person; the password on standard input.
DEVMODE = """
import base64, json, os, socket, sys
on = sys.argv[1] == "on"
with open(f"/run/rouge/accounts-list/{os.getuid()}.json") as f:
    row = next(r for r in json.load(f)["accounts"] if r.get("own"))
if bool(row.get("dev_mode")) is on:
    print("already")
    sys.exit()
more = {"password": base64.b64encode(sys.stdin.read().rstrip("\\n").encode()).decode()} if on else {}
with socket.socket(socket.AF_UNIX) as s:
    s.settimeout(60)
    s.connect("/run/rouge/accounts-ask")
    s.sendall(json.dumps({"method": "com.rougeos.Accounts.SetDevMode",
                          "parameters": {"revision": row["revision"], "dev_mode": on, **more}}).encode() + b"\\0")
    said = b""
    while not said.endswith(b"\\0"):
        piece = s.recv(65536)
        if not piece:
            break
        said += piece
answer = json.loads(said[:-1])
print("refused " + str(answer.get("error")) if answer.get("error") else "done")
"""


def developer_mode(person, on):
    secret = ""
    if on:
        secret = password()
        hide(secret)
        hide(base64.b64encode(secret.encode()).decode())
    rc, out = person.in_manager("python3", "-I", "-c", DEVMODE, "on" if on else "off", input=secret, timeout=90)
    return out if rc == 0 else f"status {rc}: {out[-200:]}"


def records(person):
    """The environments' ids, read from their files: a call of List would make the first one."""
    rc, out = person.run("sh", "-c", 'ls -1 "$HOME/config/environments" 2>/dev/null')
    return [n for n in out.split() if len(n) == 12 and all(c in "0123456789abcdef" for c in n)] if rc == 0 else []


def is_ready(person, ident):
    return person.run("test", "-e", f"{person.home}/config/environments/{ident}/image-ready")[0] == 0


def fetching(person, ident):
    rc, out = person.run("cat", f"{person.runtime}/rouge-environments/fetch-{ident}")
    return out[:200] if rc == 0 else None


def listed(person):
    rc, out = person.in_manager(RE, "list", timeout=60)
    try:
        got = json.loads(out)
        return got if isinstance(got, list) else got.get("environments", [])
    except ValueError:
        return []


def remove_all(person):
    """Every environment of the test account, and the images its engine holds."""
    said = []
    for ident in records(person):
        rc, url = person.in_manager(RE, "socket", ident, timeout=120)
        person.in_manager(RE, "stop", ident, timeout=120)
        rc2, out = person.in_manager(RE, "remove", ident, timeout=180)
        if rc2:
            said.append(f"remove {ident}: {out[-200:]}")
        if rc == 0 and url.startswith("unix:"):
            person.in_manager("podman", "--url", url.split()[-1], "image", "rm", "--all", "--force", timeout=300)
    until(lambda: not records(person), 30, 1)
    return said


def disk_used(person):
    s = os.statvfs(person.home)
    return round((s.f_blocks - s.f_bfree) * s.f_frsize / 2**30, 2)
