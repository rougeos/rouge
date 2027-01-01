"""Guest side of the installed Settings check of TEST image 38 (T2726). Runs as root inside a
disposable test VM, beside first-question-guest.py (as g38.py) and guest_lib.py."""
import base64
import gzip
import hashlib
import json
import os
import runpy
import shlex
import stat
import subprocess
import sys
from pathlib import Path

HERE = os.path.dirname(os.path.abspath(__file__))
g = runpy.run_path(f"{HERE}/g38.py")
g["guest_lib"].test_machine_only()
must, ask, nodes, become = g["must"], g["ask"], g["nodes"], g["become"]
USER, HOME = g["USER"], g["HOME"]
APPS = ("com.rougeos.Settings", "com.rougeos.Files", "com.rougeos.TaskManager")
RE = "/usr/libexec/rouge-environments/rouge-env"


def setup(size="24G", role="--admin"):
    os.umask(0o022)
    g["no_other_apps"]()
    for app in APPS:
        d = Path(f"/run/systemd/user/app-{app}.service.d")
        d.mkdir(parents=True, exist_ok=True)
        d.chmod(0o755)
        f = d / "90-observe.conf"
        f.write_text(f"[Service]\nEnvironment=KIT_INSPECT=%t/observe-{app.split('.')[-1]}.sock\n")
        f.chmod(0o644)
    pw = Path(f"{HERE}/pw").read_text()
    if subprocess.run(["id", USER], capture_output=True).returncode == 0:
        import pwd
        if not os.path.exists(f"/run/user/{pwd.getpwnam(USER).pw_uid}/g38.sock"):
            # The machine was switched off in between: the same account signs in again.
            enter(pw)
        return  # a second scenario on the same machine
    # Its output is never shown: it can hold a recovery key.
    r = subprocess.run(["rouge-accounts", "create", USER, *([role] if role == "--admin" else []), "--size", size], env={**os.environ, "NEWPASSWORD": pw},
                       stdin=subprocess.DEVNULL, capture_output=True, text=True, timeout=600)
    if r.returncode:
        sys.exit(f"create: {r.returncode}")
    enter(pw)


def enter(pw):
    r = subprocess.run(["rouge-accounts", "signin", USER], env={**os.environ, "PASSWORD": pw}, capture_output=True, text=True, timeout=600)
    if r.returncode:
        sys.exit(f"signin: {r.returncode}")
    import pwd
    must(f"systemctl start user@{pwd.getpwnam(USER).pw_uid}.service")
    # g38's sign_in, without a second sign-in.
    g["sign_in"].__globals__["signed_in"] = lambda: None
    g["sign_in"]()


def facts():
    return {"pin": must("cat /usr/lib/rouge/kit/source-commit"), "arch": os.uname().machine,
            "settings_sha": must("sha256sum /usr/lib/rouge/apps/settings/dist/app.mjs").split()[0][:12],
            "version": must("grep -E '^(VERSION_ID|IMAGE_VERSION|BUILD_ID)=' /etc/os-release || true")}


def flat(root):
    out = []
    for n in nodes(root):
        text = n.get("value") or n.get("label")
        if n.get("id") or text or n.get("states"):
            out.append([n.get("id"), n.get("role"), text, n.get("bounds"), n.get("states")])
        if n.get("description"):
            out.append([None, "description", n.get("description"), n.get("bounds"), None])
    return out


def ui():
    run = become()
    out = {"windows": [], "trees": {}, "shell": [], "errors": []}
    try:
        control = os.path.join(run, sorted(n for n in os.listdir(run) if n.endswith(".control"))[0])
        out["windows"] = [{**{k: w.get(k) for k in ("id", "app_id", "title", "focused", "x", "y", "width", "height", "minimized", "dialog")},
                           "box": (w.get("sandbox") or {}).get("app")}
                          for w in ask(control, {"cmd": "windows"})["windows"] if w.get("mapped")]
    except Exception as e:  # noqa: BLE001
        out["errors"].append(f"windows: {e!r}")
    for name, path in (("shell", f"{run}/g38.sock"), ("Settings", f"{run}/observe-Settings.sock"), ("Files", f"{run}/observe-Files.sock"),
                       ("TaskManager", f"{run}/observe-TaskManager.sock"),
                       *((n, f"{run}/app/com.rougeos.{n}/inspect.sock") for n in ("Cosmos", "Notes", "Terminal", "Store", "Preview"))):
        if not os.path.exists(path):
            continue
        try:
            reply = ask(path, {"op": "tree"})
            if "ok" not in reply:
                if name not in ("Cosmos", "Notes", "Terminal", "Store", "Preview"):
                    out["errors"].append(f"{name}: {str(reply)[:300]}")
                continue
            tree = reply["ok"]
            got = [x for top in (tree if isinstance(tree, list) else [tree]) for x in flat(top)]
            if name == "shell":
                out["shell"] = got
            else:
                out["trees"][name] = got
        except Exception as e:  # noqa: BLE001
            if name not in ("Cosmos", "Notes", "Terminal", "Store", "Preview"):
                out["errors"].append(f"{name}: {e!r}")
    return out


def person(code, timeout=200):
    """Shell code in the person's own session, as their own programs run."""
    become()
    os.chdir(f"{HOME}/files")
    r = subprocess.run(["systemd-run", "--user", "--wait", "--pipe", "--quiet", "--collect", "--", "sh", "-c", f"cd ~/files; {code}"],
                       capture_output=True, text=True, timeout=timeout)
    return {"rc": r.returncode, "out": (r.stdout + r.stderr)[-6000:]}


def hashes(*folders):
    """path -> [inode, sha256, mode] of every file below each of ~/files/FOLDER."""
    become()
    out = {}
    for folder in folders:
        for at, _, files in os.walk(f"{HOME}/files/{folder}"):
            for n in files:
                if n == "beat":  # a check's own running program writes it
                    continue
                p = os.path.join(at, n)
                s = os.lstat(p)
                if stat.S_ISREG(s.st_mode):
                    out[os.path.relpath(p, f"{HOME}/files")] = [s.st_ino, hashlib.sha256(open(p, "rb").read()).hexdigest()[:16], oct(s.st_mode)]
    return out


def main():
    what, *rest = sys.argv[1:]
    if what == "again":
        enter(Path(f"{HERE}/pw").read_text())
        out = "ok"
    elif what == "setup":
        setup(*rest)
        out = "ok"
    elif what == "facts":
        out = facts()
    elif what == "ui":
        out = ui()
    elif what == "tm":
        out = ask(os.path.join(become(), "observe-TaskManager.sock"), json.loads(rest[0]))
    elif what == "sh":
        out = person(rest[0], int(rest[1]) if len(rest) > 1 else 200)
    elif what == "hashes":
        out = hashes(*rest)
    elif what == "root":
        r = subprocess.run(["bash", "-c", rest[0]], capture_output=True, text=True, timeout=120)
        out = {"rc": r.returncode, "out": (r.stdout + r.stderr)[-6000:]}
    else:
        sys.exit(__doc__)
    packed = base64.b64encode(gzip.compress(json.dumps(out).encode())).decode()
    print("\n".join(["@@<"] + [packed[i:i + 120] for i in range(0, len(packed), 120)] + [">@@"]))


main()
