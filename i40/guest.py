"""Guest side of the installed Files and Preview check of image 40 (T2985, T2885, T103).
Runs as root inside a disposable test VM. Copied beside first-question-guest.py (as g38.py)
and guest_lib.py. Every answer is one JSON line."""
import base64
import gzip
import hashlib
import json
import os
import runpy
import stat
import subprocess
import sys
from pathlib import Path

HERE = os.path.dirname(os.path.abspath(__file__))
g = runpy.run_path(f"{HERE}/g38.py")
g["guest_lib"].test_machine_only()
must, ask, nodes, become = g["must"], g["ask"], g["nodes"], g["become"]
USER, PASSWORD, HOME = g["USER"], g["PASSWORD"], g["HOME"]
APP = "com.rougeos.Files"


def uid():
    import pwd
    return pwd.getpwnam(USER).pw_uid


def setup(size="1G"):
    g["no_other_apps"]()
    d = Path(f"/run/systemd/user/app-{APP}.service.d")
    d.mkdir(parents=True, exist_ok=True)
    d.chmod(0o755)
    f = d / "90-observe.conf"
    f.write_text("[Service]\nEnvironment=KIT_INSPECT=%t/observe-files.sock\n")
    f.chmod(0o644)
    # Nothing of these two commands' output is ever passed on: the job's log is public.
    def quiet(word, var, *more):
        r = subprocess.run(["rouge-accounts", word, USER, *more], env={**os.environ, var: PASSWORD},
                           stdin=subprocess.DEVNULL, capture_output=True, timeout=600)
        if r.returncode:
            sys.exit(f"rouge-accounts {word} failed with status {r.returncode} (output withheld)")

    def signed_in():
        quiet("signin", "PASSWORD")
        must(f"systemctl start user@{uid()}.service")

    quiet("create", "NEWPASSWORD", "--size", size)
    g["sign_in"].__globals__["signed_in"] = signed_in
    g["sign_in"]()

def again():
    """Sign in once more, after a sign-out. Nothing of the command's output is passed on."""
    r = subprocess.run(["rouge-accounts", "signin", USER], env={**os.environ, "PASSWORD": PASSWORD},
                       stdin=subprocess.DEVNULL, capture_output=True, timeout=600)
    if r.returncode:
        sys.exit(f"rouge-accounts signin failed with status {r.returncode} (output withheld)")
    must(f"systemctl start user@{uid()}.service")
    must(f"rouge-session start {USER}")


def facts():
    return {
        "pin": must("cat /usr/lib/rouge/kit/source-commit"),
        "arch": os.uname().machine,
        "apps": must("cd /usr/lib/rouge/apps && sha256sum */dist/app.mjs | cut -c1-12,65-"),
        "admin": must(f"id {USER}"),
    }


def mounts():
    """The account's folder: who owns each thing at its top and what is mounted there."""
    become()
    top = {}
    for n in sorted(os.listdir(HOME)):
        st = os.lstat(f"{HOME}/{n}")
        top[n] = [oct(st.st_mode), f"{st.st_uid}:{st.st_gid}"]
    st = os.stat(HOME)
    top["."] = [oct(st.st_mode), f"{st.st_uid}:{st.st_gid}"]
    held = [line.split()[3:6] for line in open("/proc/self/mountinfo") if line.split()[4].startswith("/home")]
    return {"top": top, "mounts": held}


def walk(root):
    out = {}
    for at, dirs, files in os.walk(root):
        for n in sorted(dirs + files):
            p = os.path.join(at, n)
            s = os.lstat(p)
            e = {"ino": s.st_ino, "mode": oct(s.st_mode), "mtime": s.st_mtime_ns, "uid": s.st_uid, "gid": s.st_gid}
            if stat.S_ISLNK(s.st_mode):
                e["link"] = os.readlink(p)
            if stat.S_ISREG(s.st_mode):
                data = open(p, "rb").read()
                e["sha"] = hashlib.sha256(data).hexdigest()[:16]
                if p.endswith(".trashinfo"):
                    e["text"] = data.decode(errors="replace")
            out[os.path.relpath(p, root)] = e
    return out


def disk():
    return {"home": walk(f"{HOME}/files"), "trash": walk(f"{HOME}/trash")}


def flat(root):
    """id -> [bounds, label/value, states, role], and every node with a label and no id."""
    out = []
    for n in nodes(root):
        text = n.get("value") or n.get("label")
        if n.get("id") or text or n.get("states"):
            out.append([n.get("id"), n.get("role"), text, n.get("bounds"), n.get("states")])
    return out


def ui():
    run = become()
    out = {"windows": [], "files": {}, "surfaces": {"files": {}, "preview": {}}, "shell": None, "errors": []}
    control = os.path.join(run, sorted(n for n in os.listdir(run) if n.endswith(".control"))[0])
    out["windows"] = [{k: w.get(k) for k in ("id", "app_id", "title", "mapped", "focused", "x", "y", "width", "height", "minimized", "dialog")}
                      for w in ask(control, {"cmd": "windows"})["windows"] if w.get("mapped")]
    screen = ask(control, {"cmd": "scale"})["outputs"][0]
    out["screen"], out["usable"] = screen["logical"], screen["usable"]
    try:
        out["shell"] = ask(f"{run}/g38.sock", {"op": "tree"})["ok"]
    except Exception as e:  # noqa: BLE001
        out["errors"].append(f"shell: {e!r}")
    rows = []
    db = f"{HOME}/apps/{APP}/data/windows.sqlite"
    try:
        r = json.loads(subprocess.check_output(["node", f"{HERE}/rows.mjs", db], stderr=subprocess.DEVNULL, timeout=8))
        rows = r.get("rows", [])
    except Exception as e:  # noqa: BLE001
        out["errors"].append(f"rows: {e!r}")
    out["rows"] = rows
    for row in rows:
        try:
            reply = ask(f"{run}/observe-files.sock", {"op": "tree", "surface": row["placement"]})
            if "ok" in reply:
                out["files"][row["placement"]] = flat(reply["ok"])
            else:
                out["errors"].append(f"files {row['placement']}: {reply}")
        except Exception as e:  # noqa: BLE001
            out["errors"].append(f"files: {e!r}")
    # Every window each app says it has, dialogs and documents too.
    for app, sock in (("files", f"{run}/observe-files.sock"), ("preview", f"{run}/app/com.rougeos.Preview/inspect.sock")):
        if not os.path.exists(sock):
            continue
        try:
            for wid in ask(sock, {"op": "window"})["ok"].get("windows", []):
                if wid is None:
                    continue
                about = ask(sock, {"op": "window", "surface": wid}).get("ok", {})
                reply = ask(sock, {"op": "tree", "surface": wid})
                if "ok" in reply:
                    out["surfaces"][app][wid] = {"title": about.get("title"), "nodes": flat(reply["ok"])}
        except Exception as e:  # noqa: BLE001
            out["errors"].append(f"{app}: {e!r}")
    if out["shell"] is not None:
        tree = out["shell"]
        out["shell"] = [x + [i] for i, top in enumerate(tree if isinstance(tree, list) else [tree]) for x in flat(top)]
    return out


def person(code):
    """Shell code as the person, in ~/files."""
    become()
    os.chdir(f"{HOME}/files")
    r = subprocess.run(["bash", "-c", code], capture_output=True, text=True, timeout=600)
    return {"rc": r.returncode, "out": (r.stdout + r.stderr)[-3000:]}


ROWS = """import { copyFileSync, existsSync, mkdtempSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { DatabaseSync } from "node:sqlite";
const into = mkdtempSync(join(tmpdir(), "rows-"));
try {
  const [from, copy] = [process.argv[2], join(into, "windows.sqlite")];
  if (existsSync(`${from}-wal`)) copyFileSync(`${from}-wal`, `${copy}-wal`);
  copyFileSync(from, copy);
  const db = new DatabaseSync(copy);
  const cols = db.prepare("PRAGMA table_info(open_windows)").all().map(c => c.name);
  const placement = cols.includes("placement_id") ? "COALESCE(placement_id,window_key)" : "window_key";
  const rows = db.prepare(`SELECT window_key AS key, path, selected, ${placement} AS placement FROM open_windows ORDER BY rowid`).all();
  db.close();
  console.log(JSON.stringify({ ok: true, rows: rows.map(r => ({ key: String(r.key), path: String(r.path), selected: String(r.selected), placement: String(r.placement) })) }));
} catch (e) {
  console.log(JSON.stringify({ ok: false, error: String((e && e.message) || e).slice(0, 300) }));
}
rmSync(into, { recursive: true, force: true });
"""


def main():
    what, *rest = sys.argv[1:]
    if what == "setup":
        Path(f"{HERE}/rows.mjs").write_text(ROWS)
        os.chmod(f"{HERE}/rows.mjs", 0o644)
        setup(*rest)
        out = "ok"
    elif what == "again":
        again()
        out = "ok"
    elif what == "store":
        run = become()
        try:
            tree = ask(f"{run}/app/com.rougeos.Store/inspect.sock", {"op": "tree"})["ok"]
            out = [x for top in (tree if isinstance(tree, list) else [tree]) for x in flat(top)]
        except Exception as e:  # noqa: BLE001
            out = {"error": repr(e)}
    elif what == "facts":
        out = facts()
    elif what == "disk":
        out = disk()
    elif what == "mounts":
        out = mounts()
    elif what == "ui":
        out = ui()
    elif what == "sh":
        out = person(rest[0])
    elif what == "root":
        r = subprocess.run(["bash", "-c", rest[0]], capture_output=True, text=True, timeout=600)
        out = {"rc": r.returncode, "out": (r.stdout + r.stderr)[-6000:]}
    else:
        sys.exit(__doc__)
    packed = base64.b64encode(gzip.compress(json.dumps(out).encode())).decode()
    print("\n".join(["@@<"] + [packed[i:i + 120] for i in range(0, len(packed), 120)] + [">@@"]))


main()
