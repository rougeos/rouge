#!/usr/bin/env python3
"""Whether the pages of an open app with a web view are shut in (task T2783;
os/docs/web-engine-delivery.md): read from outside the app's sandbox, as root,
of each process that draws a page.

    web-walls.py APP FILE...   APP is open with a page drawn; each FILE is a
                               file of the person's that the app itself sees

The last line is JSON: the checks and what was seen. Ends with 1 when one of
them does not hold, or when no process draws a page. Each thing that a page's
process may not reach is first seen to be there for the app, so that a check
cannot hold only because it looked in the wrong place. Used by DL7
(web-delivery-guest.py), by G7's Cosmos (integrity_play.py) and by the trial
on a hosted runner (web-walls-hosted).
"""
import glob
import json
import os
import stat
import sys

PROGRAM = "kit-web-engine"


def read(path):
    try:
        with open(path, "rb") as f:
            return f.read()
    except OSError:
        return b""


def args(pid):
    return read(f"/proc/{pid}/cmdline").decode(errors="replace").rstrip("\0").split("\0")


def status(pid, field):
    for line in read(f"/proc/{pid}/status").decode(errors="replace").splitlines():
        if line.startswith(field + ":"):
            return line.split()[1:]
    return []


def threads(pid):
    return {read(path).decode(errors="replace").strip() for path in glob.glob(f"/proc/{pid}/task/*/comm")}


def of_app(app):
    """The processes whose sandbox says it is APP's, the smaller ones too."""
    found = []
    for name in os.listdir("/proc"):
        if name.isdigit() and f"\nname={app}\n" in read(f"/proc/{name}/root/.flatpak-info").decode(errors="replace"):
            found.append(int(name))
    return sorted(found)


def pages(app):
    """The processes that draw pages: the engine's, by the thread that only
    such a one has (as kit/crates/web/tests/walls.rs)."""
    return [p for p in of_app(app) if PROGRAM in " ".join(args(p)) and "Compositor" in threads(p)]


def engine(app):
    """The engine's own process, the one that the app started."""
    for p in of_app(app):
        a = args(p)
        if os.path.basename(a[0]) == PROGRAM and not any(one.startswith("--type=") for one in a):
            return p
    return None


def there(pid, path):
    """What `path` is in the process's own tree, its links followed there."""
    root, at = f"/proc/{pid}/root", path
    for _ in range(20):
        try:
            found = os.lstat(root + at)
        except OSError:
            # A folder on the way may be a link.
            head, tail = os.path.split(at)
            if head != "/" and os.path.islink(root + head):
                at = os.path.join(os.path.normpath(os.path.join(os.path.dirname(head), os.readlink(root + head))), tail)
                continue
            return None
        if not stat.S_ISLNK(found.st_mode):
            return found
        at = os.path.normpath(os.path.join(os.path.dirname(at), os.readlink(root + at)))
    return None


def buses(pid):
    """The sockets of a message bus that the process's tree holds."""
    names = ["/run/flatpak/bus", "/run/dbus/system_bus_socket", "/run/flatpak/Flatpak"]
    names += [f"/run/user/{os.path.basename(d)}/bus" for d in glob.glob(f"/proc/{pid}/root/run/user/*")]
    return [n for n in names if (s := there(pid, n)) is not None and stat.S_ISSOCK(s.st_mode)]


def interfaces(pid):
    return sorted(line.split(":")[0].strip() for line in read(f"/proc/{pid}/net/dev").decode().splitlines()[2:])


def seen_by(pid):
    """The command lines of every process that this one's /proc shows."""
    root = f"/proc/{pid}/root/proc"
    try:
        names = [n for n in os.listdir(root) if n.isdigit()]
    except OSError:
        return []
    return [read(f"{root}/{n}/cmdline") for n in names]


def namespace(pid, kind):
    try:
        return os.readlink(f"/proc/{pid}/ns/{kind}")
    except OSError:
        return None


def look(app, files):
    """(checks, evidence)."""
    drawing, main = pages(app), engine(app)
    checks = {"the engine runs, with a process that draws a page": bool(drawing) and main is not None}
    evidence = [f"the app's processes: " + "; ".join(f"{p} {' '.join(args(p))[:90]}" for p in of_app(app))]
    if not (drawing and main):
        return checks, "\n".join(evidence)
    parent = int(status(main, "PPid")[0])
    theirs = {read(f"/proc/{p}/cmdline") for p in (main, parent)}
    checks["the app sees the person's files, its own bus and its own processes"] = (
        bool(files) and all(there(main, f) is not None for f in files) and bool(buses(main))
        and theirs <= set(seen_by(main)))
    evidence.append(f"the engine {main}: buses {buses(main)}, network {interfaces(main)}, "
                    f"files seen {[f for f in files if there(main, f) is not None]}")

    def every(what):
        return all(what(p) for p in drawing)

    checks["a page's process has a filter on what it asks of the kernel, and can gain no rights"] = every(
        lambda p: status(p, "Seccomp") == ["2"] and status(p, "NoNewPrivs") == ["1"])
    checks["a page's process sees no file of the person's"] = every(
        lambda p: os.path.isdir(f"/proc/{p}/root/usr") and all(there(p, f) is None for f in files))
    checks["a page's process has no network of its own"] = every(
        lambda p: interfaces(p) == ["lo"] and namespace(p, "net") not in (None, namespace(main, "net"), namespace("self", "net")))
    checks["a page's process reaches no bus"] = every(lambda p: os.path.isdir(f"/proc/{p}/root/run") and not buses(p))
    checks["a page's process sees no other process of the app's"] = every(
        lambda p: namespace(p, "pid") not in (None, namespace(main, "pid")) and bool(seen_by(p))
        and not theirs & set(seen_by(p)))
    for p in drawing:
        evidence.append(f"page {p}: Seccomp {status(p, 'Seccomp')}, NoNewPrivs {status(p, 'NoNewPrivs')}, "
                        f"net {namespace(p, 'net')} {interfaces(p)}, buses {buses(p)}, "
                        f"files {[f for f in files if there(p, f) is not None]}, processes seen {len(seen_by(p))}")
    return checks, "\n".join(evidence)


def main(argv):
    if len(argv) < 2:
        print(__doc__, file=sys.stderr)
        return 2
    checks, evidence = look(argv[0], argv[1:])
    print(evidence)
    for name, ok in checks.items():
        print(f"{'ok' if ok else 'NOT OK'}: {name}")
    print(json.dumps({"checks": checks, "evidence": evidence}))
    return 0 if all(checks.values()) else 1


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
