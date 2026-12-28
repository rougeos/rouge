#!/usr/bin/env python3
"""Guest side of TR1 to TR3 and F21 (task T783): the two layouts of a
folder's `user` volume. Runs as root inside the booted TEST image, standard
library only; it makes its own accounts. Copied beside fg.py and
flatpak-repo.sh (os/tests/accounts.py, part TR).

Nothing makes the second layout yet, so it is made here by hand, as
os/accounts/src/volume.rs describes it.

    trash-guest.py

Prints one JSON object on its last line: {test: {"checks": {name: bool},
"seen": ...}}.
"""
import ctypes
import errno
import importlib.util
import json
import os
import pwd
import subprocess
import time
import traceback

HERE = os.path.dirname(os.path.abspath(__file__))
spec = importlib.util.spec_from_file_location("fg", f"{HERE}/fg.py")
fg = importlib.util.module_from_spec(spec)
spec.loader.exec_module(fg)
sh, drop, as_user = fg.sh, fg.drop, fg.as_user

CLIENT = "/usr/bin/rouge-accounts"
TOP = "/run/tr/top"
MARK = "trusted.rouge.layout"
PW = {}
libc = ctypes.CDLL(None, use_errno=True)


def request(*args, user=None):
    env = dict(os.environ)
    if user:
        env["PASSWORD" if args[0] != "create" else "NEWPASSWORD"] = PW[user]
    r = subprocess.run([CLIENT, *args], env=env, capture_output=True, text=True, timeout=600)
    try:
        return json.loads(r.stdout.strip().splitlines()[-1])
    except (ValueError, IndexError):
        return {"ok": False, "error": (r.stdout + r.stderr)[-500:]}


def create(user):
    PW[user] = f"{user}-trash-test-password"
    r = request("create", user, "--size", "1G", user=user)
    assert r.get("ok"), r
    r = request("signin", user, user=user)
    assert r.get("ok"), r


def signin(user):
    return request("signin", user, user=user)


def signout(user):
    return request("signout", user)


def uid_of(user):
    return pwd.getpwnam(user).pw_uid


def second(user):
    return f"/home/.volume/{uid_of(user)}"


def mounts(user):
    """Every mount of the folder of `user`: where, which directory of the
    file system it shows, its options; and owner and mode of each."""
    home, out = f"/home/{user}", {}
    with open("/proc/self/mountinfo") as f:
        for line in f:
            x = line.split()
            point = x[4]
            if point == home or point.startswith(home + "/") or point == second(user):
                st = os.stat(point)
                name = "second" if point == second(user) else point[len(home):] or "/"
                out[name] = [x[3], x[5], f"{st.st_uid}:{st.st_gid}", oct(st.st_mode & 0o7777)]
    return out


def device(user):
    return sorted(n for n in os.listdir("/dev/mapper") if n == f"home-{user}" or n.startswith(f"home-{user}."))


def closed(user):
    return mounts(user) == {} and device(user) == [] and not os.path.exists(second(user))


def reshape(user):
    """The second layout, by hand, on a folder that is open."""
    uid = uid_of(user)
    os.makedirs(TOP, mode=0o700, exist_ok=True)
    rc, out = sh(f"mount -o nosuid,nodev /dev/mapper/{device(user)[0]} {TOP}")
    assert rc == 0, out
    try:
        v = f"{TOP}/home/user"
        names = os.listdir(v)
        os.mkdir(f"{v}/.new")
        for n in names:
            os.rename(f"{v}/{n}", f"{v}/.new/{n}")
        os.rename(f"{v}/.new", f"{v}/files")
        for d in ("files", "trash", "trash/files", "trash/info"):
            if d != "files":
                os.mkdir(f"{v}/{d}")
            os.chown(f"{v}/{d}", uid, uid)
            os.chmod(f"{v}/{d}", 0o700)
        os.chown(v, 0, uid)
        os.chmod(v, 0o750)
        os.setxattr(v, MARK, b"2")
    finally:
        sh(f"umount {TOP}")


def rename_new(a, b):
    """renameat2 with RENAME_NOREPLACE; 0 or the error's name."""
    r = libc.renameat2(-100, a.encode(), -100, b.encode(), 1)
    return 0 if r == 0 else errno.errorcode[ctypes.get_errno()]


def person(user, code):
    """Python run as the person, with `second` and `home` set; its output."""
    head = (f"import ctypes, errno, os\nlibc = ctypes.CDLL(None, use_errno=True)\n"
            f"second, home = {second(user)!r}, '/home/{user}/user'\n"
            "def move(a, b):\n    r = libc.renameat2(-100, a.encode(), -100, b.encode(), 1)\n"
            "    print(0 if r == 0 else errno.errorcode[ctypes.get_errno()])\n")
    r = subprocess.run(drop(user) + ["python3", "-I", "-c", head + code], capture_output=True, text=True, timeout=60)
    return (r.stdout + r.stderr).split()


def journal(since, needle):
    return needle in sh(f"journalctl -u rouge-accounts --since @{since} -o cat")[1]


def old_layout(seen):
    create("u1")
    m = seen["mounts"] = mounts("u1")
    uid = uid_of("u1")
    again = signin("u1")
    after = mounts("u1")
    out = signout("u1")
    return {
        "the four mounts and no other": sorted(m) == ["/", "/apps", "/config", "/user"],
        "~/user is the volume": m.get("/user", [""])[0] == "/home/user",
        "the person's, 0700": m.get("/user", ["", "", "", ""])[2:] == [f"{uid}:{uid}", "0o700"],
        "a second sign-in changes nothing": again.get("already") is True and after == m,
        "closed": out.get("ok") is True and closed("u1"),
    }


def wait_service():
    for _ in range(120):
        if request("ping").get("ok"):
            return True
        time.sleep(0.5)
    return False


def hardened(name):
    rc, out = sh(f"systemd-run --quiet --collect --unit=tr-{name} -p ProtectHome=yes sleep 900")
    assert rc == 0, out
    time.sleep(1)


def hidden(name, at, seen):
    """Whether the running unit, as root, sees nothing at `at`."""
    pid = sh(f"systemctl show -P MainPID tr-{name}.service")[1]
    rc, out = seen[f"unit {name}"] = sh(f"nsenter -t {pid} -m -- sh -c 'echo home=$(ls -A /home); ls -d {at}'")
    return pid != "0" and rc != 0 and out.startswith("home=\n")


def new_layout(seen):
    create("u2")
    uid = uid_of("u2")
    assert signout("u2").get("ok")
    # A hardened unit as root, one started before the sign-in that mounts the
    # Trash and one after: neither is to see it, or to hold the folder open.
    hardened("before")
    assert signin("u2").get("ok")
    person("u2", "open(home + '/note', 'w').write('kept')")
    reshape("u2")
    assert signout("u2").get("ok")
    r = signin("u2")
    hardened("after")
    m = seen["mounts"] = mounts("u2")
    at = second("u2")
    c = {
        "signed in": r.get("ok") is True,
        "~/user is files": m.get("/user", [""])[0] == "/home/user/files" and "note" in os.listdir("/home/u2/user")
                           and not {"files", "trash"} & set(os.listdir("/home/u2/user")),
        "the second mount is the volume": m.get("second", [""])[0] == "/home/user"
                                          and m["second"][2:] == [f"0:{uid}", "0o750"],
        "nosuid, nodev, writable": {"rw", "nosuid", "nodev"} <= set(m.get("second", ["", ""])[1].split(",")),
        "another person cannot enter": sh(drop("u1") + ["ls", at])[0] != 0 and sh(drop("u1") + ["ls", f"{at}/files"])[0] != 0,
        "nothing beside the two": person("u2", "try:\n    os.mkdir(second + '/x')\nexcept PermissionError:\n    print('refused')") == ["refused"],
    }
    for unit in ("before", "after"):
        c[f"a unit with ProtectHome started {unit} the sign-in sees nothing there"] = hidden(unit, at, seen)
    r = seen["sign-out, units"] = signout("u2")
    c["and the sign-out with them running is ordinary"] = (r.get("ok") is True and r.get("shut_down") is False
                                                           and r.get("retired") is None and r.get("detached") == [] and closed("u2"))
    sh("systemctl stop tr-before.service tr-after.service")
    signin("u2")
    seen["moves"] = person("u2", "move(second + '/files/note', second + '/trash/files/note')\n"
                                 "print('note' in os.listdir(home))\n"
                                 "move(second + '/trash/files/note', second + '/files/note')\n"
                                 "print(open(home + '/note').read())\n"
                                 "open(second + '/trash/files/note', 'w').close()\n"
                                 "move(second + '/files/note', second + '/trash/files/note')")
    c["to the Trash and back, never onto another"] = seen["moves"] == ["0", "False", "0", "kept", "EEXIST"]
    # The service killed and started again: the mounts stay, and are still its
    # to take down.
    pid = "systemctl show -P MainPID rouge-accounts.service"
    before = sh(pid)[1]
    sh("systemctl kill -s KILL rouge-accounts.service")
    time.sleep(2)
    c["the service is back"] = wait_service()
    after = seen["pids"] = [before, sh(pid)[1]]
    c["as another process"] = "0" not in after and after[0] != after[1]
    c["a restart of a killed service changes no mount"] = mounts("u2") == m
    # A repair cut short: ~/user not bound. (Lazily: the service holds the
    # directory open, to watch the folder's space.)
    rc, seen["unbind"] = sh("umount -l /home/u2/user")
    c["~/user was unbound"] = rc == 0 and "/user" not in mounts("u2")
    r = signin("u2")
    c["~/user is bound again"] = r.get("already") is True and mounts("u2") == m
    # A program of the person's, its directory a folder in the Trash.
    person("u2", "os.mkdir(second + '/trash/files/held')")
    holder = subprocess.Popen(drop("u2") + ["sh", "-c", f"cd {at}/trash/files/held && exec sleep 600"])
    time.sleep(1)
    c["the program holds the folder"] = holder.poll() is None
    r = seen["sign-out, held"] = signout("u2")
    c["closed with a program in the Trash"] = r.get("ok") is True and closed("u2") and holder.wait(timeout=30) != 0
    # An orderly restart signs everyone out.
    signin("u2")
    sh("systemctl restart rouge-accounts.service")
    c["an orderly restart closes"] = wait_service() and closed("u2")
    r = signin("u2")
    c["and it opens again"] = r.get("ok") is True and mounts("u2") == m
    return c


def sandbox(seen):
    """F21: a sandboxed app and the Trash, as u2, signed in."""
    uid = uid_of("u2")
    sh(f"systemctl start user@{uid}.service")
    os.makedirs(fg.WORK, exist_ok=True)
    fg.make_repo()
    r = as_user("u2", f"flatpak remote-add --user --gpg-import={fg.WORK}/repo-dir/key.gpg rouge-test "
                      f"file://{fg.WORK}/repo-dir/repo && flatpak install --user -y --noninteractive rouge-test {fg.APP}",
                timeout=900)
    assert r[0] == 0, r
    fg.allow("u2", fg.APP)
    person("u2", "os.makedirs(home + '/shown/inner')\nos.makedirs(second + '/trash/files/CANARY-IN-TRASH')\n"
                 "open(second + '/trash/info/CANARY-RECORD', 'w').close()")
    # Every grant the TEST image's ceiling gives, and the ones it does not.
    grants = ("--share=network --socket=wayland --socket=pulseaudio --device=dri --allow=per-app-dev-shm "
              "--filesystem=~/user --filesystem=home --filesystem=host --filesystem=/home --filesystem=/run/rouge")
    # The runtime has bash and little else: the shell's own globs look, and
    # its standard input says when the folder has been moved.
    probe = ('shopt -s nullglob dotglob globstar; view=(/**/CANARY*); echo "view=${view[*]}"; '
             f'second=({second("u2")}*); echo "second=${{second[*]}}"; '
             'cd ~/user/shown/inner || exit; : > ~/user/ready; read -r go; '
             'up=(../*); upup=(../../*); echo "up=${up[*]}"; echo "upup=${upup[*]}"; '
             'echo "step=$(cd -P ../.. 2>/dev/null && pwd -P)"; found=(../**/CANARY* ../../**/CANARY*); echo "found=${found[*]}"; echo end=1')
    home = "/home/u2/user"
    p = subprocess.Popen(["python3", "-I", "-c",
                          "import sys, importlib.util as u; "
                          "s = u.spec_from_file_location('fg', sys.argv[1] + '/fg.py'); m = u.module_from_spec(s); s.loader.exec_module(m); "
                          "print(m.as_user('u2', sys.argv[2], timeout=240)[1])", HERE,
                          f"flatpak run {grants} --command=bash {fg.APP} -c '{probe}'"],
                         stdin=subprocess.PIPE, stdout=subprocess.PIPE, text=True)
    for _ in range(600):
        if os.path.exists(f"{home}/ready") or p.poll() is not None:
            break
        time.sleep(0.2)
    moved = person("u2", "move(second + '/files/shown', second + '/trash/files/shown')")
    seen["moved"] = moved
    out = seen["app"] = p.communicate("go\n", timeout=300)[0][-3000:]
    said = fg.kv(out)
    return {
        "the app ran, holding the folder while it was moved": moved == ["0"] and said.get("end") == "1",
        "nothing of the Trash in its view": said.get("view") == "" and said.get("second") == "",
        "no way up from the held folder": [said.get(k) for k in ("up", "upup", "step", "found")] == ["", "", "", ""],
    }


def odd_accounts(seen):
    create("u2b")
    reshape("u2b")
    assert signout("u2b").get("ok") and signin("u2b").get("ok")
    uid = uid_of("u2b")
    at = second("u2b")
    person("u2b", "os.rmdir(second + '/trash/info')")
    sh(f"rm -rf {at}/trash")
    signout("u2b")
    since = int(time.time())
    r = seen["missing trash"] = signin("u2b")
    made = [os.stat(f"{at}/{d}") for d in ("trash", "trash/files", "trash/info") if os.path.isdir(f"{at}/{d}")]
    c = {"a missing Trash is made again": r.get("ok") is True and len(made) == 3
                                          and all((s.st_uid, s.st_gid, s.st_mode & 0o7777) == (uid, uid, 0o700) for s in made),
         "and the journal says so": journal(since, "was missing and is made again")}

    def refused(user, change):
        create(user)
        reshape(user)
        assert signout(user).get("ok") and signin(user).get("ok")
        change(second(user))
        assert signout(user).get("ok")
        since = int(time.time())
        r = seen[user] = signin(user)
        return r, since

    r, since = refused("u3", lambda at: os.setxattr(at, MARK, b"3"))
    c["an unknown mark refuses in words"] = (r.get("ok") is False and "newer version of the system" in r.get("error", "")
                                             and "3" not in r.get("error", "").replace("u3", ""))
    c["the mark is in the journal"] = journal(since, 'layout mark is "3"')
    c["and nothing stays open"] = closed("u3")
    r, _ = refused("u4", lambda at: os.rename(f"{at}/files", f"{at}/elsewhere"))
    c["missing files refuses and says which"] = r.get("ok") is False and "(`files`)" in r.get("error", "") and closed("u4")
    return c


def main():
    result = {}

    def test(tid, fn):
        seen = {}
        try:
            checks = fn(seen)
        except Exception:  # noqa: BLE001 - reported to the host
            checks = {"ran to the end": False}
            seen["error"] = traceback.format_exc()[-2000:]
        result[tid] = {"checks": checks, "seen": seen}

    test("TR1", old_layout)
    test("TR2", new_layout)
    test("F21", sandbox)
    test("TR3", odd_accounts)

    def wipe(seen):
        at = second("u2")
        r = seen["wipe"] = request("wipe", "u2")
        return {"wiped while signed in": r.get("ok") is True and device("u2") == [] and not os.path.exists(at)
                                         and at not in open("/proc/self/mountinfo").read()
                                         and "/home/u2 " not in open("/proc/self/mountinfo").read()}
    test("wipe", wipe)
    w = result.pop("wipe")
    result["TR2"]["checks"].update(w["checks"])
    result["TR2"]["seen"].update(w["seen"])
    print(json.dumps(result))


if __name__ == "__main__":
    main()
