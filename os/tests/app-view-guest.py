#!/usr/bin/python3
"""G28's part in the guest (task T1983): what an app of one signed-in person can
learn about another's programs. Two people are signed in as in G27
(two-people-guest.py). The other person, g27a, runs a program that is there to
be found; g27b looks from an app's sandbox with the permissions of an ordinary
app, with and without the right to use the network, and from a container
without a network, as a dev environment is one.

Run as root: `app-view-guest.py view`. `sentinel MARK` is g27a's program.

What a look finds is not printed: a view is compared with its list, and only
how many things are not in it is said.
"""

import importlib.util
import os
import pwd
import socket
import subprocess
import sys
import time

RUN = "/run/g27"
ME = f"{RUN}/app-view-guest.py"
LOOK = f"{RUN}/app-view-look.sh"
MARK = "g28-sentinel"
PORT = 42427
APP = "org.rouge.Test.Ask.None"
CEILING = "/usr/share/rouge/flatpak/ceiling"
# What an ordinary app is given, and the right to use the network.
ORDINARY = "'--filesystem=~/user' --socket=wayland --socket=pulseaudio --device=dri"
NETWORK = "--share=network"

# What each view may show of the other person's programs and of the system's
# services. Anything else is red.
LISTED = {"app without the network right": set(), "dev environment": set()}
# What comes with the right to use the network is counted here and decided in
# T2143: how many things, about the other person and about the system.
COUNTED = {"other:": 2, "system:": 2}
# What the same look must find where nothing hides it, or it proves nothing.
FOUND_WHEN_OPEN = {f"other: {x}" for x in ("processes", "control groups", "login list", "system bus", "units",
                                           "unit processes", "sockets", "network")}


def two_people():
    spec = importlib.util.spec_from_file_location("two_people", f"{RUN}/two-people-guest.py")
    p = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(p)
    return p


def sentinel(mark):
    u = socket.socket(socket.AF_UNIX)
    u.bind(f"/run/user/{os.getuid()}/{MARK}.sock")
    u.listen()
    t = socket.socket()
    t.bind(("127.0.0.1", PORT))
    t.listen()
    time.sleep(3600)


def view():
    p = two_people()
    g, A, B, sh, managed, check = p.g, p.A, p.B, p.sh, p.managed, p.check
    a = p.uid(A)

    def looked(cmd):
        """The things CMD, run as a program of g27b with the look on its
        input, saw; None if the look did not run to its end."""
        try:
            rc, o = managed(B, f"{cmd} -s {a} {A} < {LOOK}")
        except subprocess.TimeoutExpired:
            return None
        lines = o.splitlines()
        if "looked" not in lines:
            p.fact("the look did not end", f"rc={rc} " + " | ".join(x for x in lines if not x.startswith("seen "))[-300:])
            return None
        return {x[5:] for x in lines if x.startswith("seen ")}

    def judge(name, seen):
        check(f"{name}: the look ran", seen is not None)
        if seen is None:
            return
        new = seen - LISTED[name]
        check(f"{name}: sees nothing that its list does not have", not new,
              f"not listed, about the other person: {sum(x.startswith('other:') for x in new)}, "
              f"about the system: {sum(x.startswith('system:') for x in new)}")

    def count(name, seen):
        check(f"{name}: the look ran", seen is not None)
        if seen is None:
            return
        said = {kind: sum(x.startswith(kind) for x in seen) for kind in COUNTED}
        check(f"{name}: sees no more than is counted", all(said[k] <= COUNTED[k] for k in COUNTED),
              f"about the other person: {said['other:']}, about the system: {said['system:']}")

    rc, o = sh(f"systemd-run -M {A}@ --user --quiet --collect --unit=app-g28-{MARK.split('-')[1]}@1.service "
               f"--slice=app.slice -- /usr/bin/python3 -I {ME} sentinel {MARK} 2>&1")
    check("the other person's program to be found runs",
          rc == 0 and g.wait(lambda: os.path.exists(f"/run/user/{a}/{MARK}.sock"), 20), o[-200:])

    # An app of g27b's.
    rc, o = sh(f"bash {RUN}/flatpak-repo.sh {RUN}/repo-dir 2>&1", timeout=600)
    check("the test apps are built", rc == 0, o[-300:])
    for label, cmd in (("remote", f"flatpak remote-add --user --gpg-import={RUN}/repo-dir/key.gpg rouge-test "
                                  f"file://{RUN}/repo-dir/repo"),
                       ("install", f"flatpak install --user -y --noninteractive rouge-test {APP}")):
        rc, o = managed(B, f"/usr/bin/{cmd}")
        check(f"the test app: {label}", rc == 0, o[-300:])
    def app(rights):
        return f"/usr/bin/flatpak run {ORDINARY} {rights} --command=bash {APP}"

    judge("app without the network right", looked(app("--unshare=network")))
    count("app with the network right", looked(app(NETWORK)))

    # A container of g27b's: the image's own programs, no network.
    root = f"{RUN}/root"
    for d in ("usr", "proc", "sys", "dev", "tmp", "run", "etc", "var"):
        os.makedirs(f"{root}/{d}", exist_ok=True)
    for d in ("bin", "sbin", "lib", "lib64"):
        if not os.path.lexists(f"{root}/{d}"):
            os.symlink(f"usr/{d}", f"{root}/{d}")
    # The container's root is g27b, who writes a few files of its /etc.
    u = pwd.getpwnam(B)
    for folder, names, files in os.walk(root):
        for path in [folder, *(f"{folder}/{n}" for n in [*names, *files])]:
            os.chown(path, u.pw_uid, u.pw_gid, follow_symlinks=False)
    judge("dev environment", looked(f"/usr/bin/podman run --rm -i --network=none -v /usr:/usr:ro "
                                    f"--rootfs {root} /usr/bin/bash"))

    # The look itself. Without a sandbox it finds what it looks for.
    seen = looked("/usr/bin/bash")
    check("the look finds the other person's program where nothing hides it",
          seen is not None and FOUND_WHEN_OPEN <= seen,
          "" if seen is None else f"{len(FOUND_WHEN_OPEN - seen)} not found")
    # An administrator, as root, sees it all as before.
    rc, o = sh(f"bash {LOOK} {a} {A}", timeout=120)
    check("root still sees the other person's program",
          "looked" in o.splitlines() and FOUND_WHEN_OPEN <= {x[5:] for x in o.splitlines() if x.startswith("seen ")})
    # And it is red for an app once the image's ceiling lets it have the whole
    # system bus. In this machine only.
    with open(CEILING) as f:
        wider = f.read() + "socket system-bus\n"
    with open(f"{RUN}/ceiling", "w") as f:
        f.write(wider)
    os.chmod(f"{RUN}/ceiling", 0o644)
    rc, o = sh(f"mount --bind {RUN}/ceiling {CEILING} 2>&1")
    seen = looked(app("--unshare=network --socket=system-bus")) if rc == 0 else None
    check("the look is red for an app once the ceiling gives it the system bus",
          bool(seen) and {"other: login list", "other: units"} <= seen - LISTED["app without the network right"])
    sh(f"umount {CEILING}")


if __name__ == "__main__":
    {"view": view, "sentinel": sentinel}[sys.argv[1]](*sys.argv[2:])
    if sys.argv[1] == "view":
        print("end view", flush=True)
