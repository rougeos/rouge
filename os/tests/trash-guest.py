#!/usr/bin/env python3
"""Guest side of TR1 to TR4 and F21 (task T783, D577): a person's Home, one
mount, with the Trash in it beside their files (os/accounts/src/home.rs). Runs
as root inside the booted TEST image, standard library only; it makes its own
accounts. Copied beside fg.py and flatpak-repo.sh (os/tests/accounts.py, part
TR).

Prints one JSON object on its last line: {test: {"checks": {name: bool},
"seen": ...}}.
"""
import hashlib
import importlib.util
import json
import os
import pwd
import subprocess
import sys
import time
import traceback

HERE = os.path.dirname(os.path.abspath(__file__))
spec = importlib.util.spec_from_file_location("fg", f"{HERE}/fg.py")
fg = importlib.util.module_from_spec(spec)
spec.loader.exec_module(fg)
sh, drop, as_user = fg.sh, fg.drop, fg.as_user

CLIENT = "/usr/bin/rouge-accounts"
RECORDS = "/var/lib/rouge/area/accounts/users"
IMAGES = "/var/lib/rouge/homes"
MARK = "trusted.rouge.layout"
PW = {}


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


def mounts(user):
    """Every mount at or below the Home of `user`: which directory of the file
    system it shows, its options, owner and mode."""
    home, out = f"/home/{user}", {}
    with open("/proc/self/mountinfo") as f:
        for line in f:
            x = line.split()
            point = x[4]
            if point == home or point.startswith(home + "/"):
                st = os.stat(point)
                out[point[len(home):] or "/"] = [x[3], x[5], f"{st.st_uid}:{st.st_gid}", oct(st.st_mode & 0o7777)]
    return out


def owner(path):
    st = os.stat(path)
    return (st.st_uid, st.st_gid, st.st_mode & 0o7777)


def locked(user):
    """Whether Home and the Trash's own folder carry the immutable attribute."""
    return all("i" in sh(f"lsattr -d {p}")[1].split()[0] for p in (f"/home/{user}", f"/home/{user}/trash"))


def unlock(*paths):
    rc, out = sh(f"chattr -i {' '.join(paths)}")
    assert rc == 0, out


def device(user):
    return sorted(n for n in os.listdir("/dev/mapper") if n == f"home-{user}" or n.startswith(f"home-{user}."))


def closed(user):
    return mounts(user) == {} and device(user) == []


def person(user, code):
    """Python run as the person, with `home` (their Home) set; its output."""
    head = (f"import ctypes, errno, os\nlibc = ctypes.CDLL(None, use_errno=True)\nhome = '/home/{user}'\n"
            "def move(a, b):\n    r = libc.renameat2(-100, a.encode(), -100, b.encode(), 1)\n"
            "    print(0 if r == 0 else errno.errorcode[ctypes.get_errno()])\n")
    r = subprocess.run(drop(user) + ["python3", "-I", "-c", head + code], capture_output=True, text=True, timeout=60)
    return (r.stdout + r.stderr).split()


# What nobody is to be able to do in Home or in the Trash's own folder: each is
# tried, and what came of it said.
CHANGES = """
for what, f in (("add", lambda: os.mkdir(home + "/x")),
                ("rename", lambda: os.rename(home + "/files", home + "/files2")),
                ("remove", lambda: os.rmdir(home + "/trash")),
                ("add in trash", lambda: os.mkdir(home + "/trash/x")),
                ("rename in trash", lambda: os.rename(home + "/trash/files", home + "/trash/files2")),
                ("remove in trash", lambda: os.rmdir(home + "/trash/info"))):
    try:
        f()
        print("WROTE")
    except OSError as e:
        print(errno.errorcode[e.errno])
"""


def changes_refused(user):
    """As the person and as root."""
    by_person = person(user, CHANGES)
    r = subprocess.run(["python3", "-I", "-c", f"import errno, os\nhome = '/home/{user}'\n" + CHANGES],
                       capture_output=True, text=True, timeout=60)
    by_root = (r.stdout + r.stderr).split()
    return all(len(b) == 6 and set(b) <= {"EPERM", "EACCES"} for b in (by_person, by_root))


def journal(since, needle):
    return needle in sh(f"journalctl -u rouge-accounts --since @{since} -o cat")[1]


def new_account(seen):
    create("u1")
    uid = uid_of("u1")
    gid = os.stat("/home/u1/files").st_gid
    m = seen["mounts"] = mounts("u1")
    again = signin("u1")
    checks = {
        "one mount, Home": sorted(m) == ["/"] and m["/"][0] == "/home",
        "writable, nosuid, nodev": {"rw", "nosuid", "nodev"} <= set(m.get("/", ["", ""])[1].split(",")),
        "Home is root's, 0750, and locked": owner("/home/u1") == (0, gid, 0o750) and locked("u1"),
        "the files the person's, 0700": owner("/home/u1/files") == (uid, gid, 0o700),
        "with the standard folders": sorted(os.listdir("/home/u1/files")) == ["Documents", "Downloads", "Projects"],
        "a Trash": owner("/home/u1/trash") == (0, gid, 0o750)
                   and all(owner(f"/home/u1/trash/{d}") == (uid, gid, 0o700) for d in ("files", "info")),
        "a file goes there in one rename": person("u1", "open(home + '/files/x', 'w').close()\n"
                                                        "move(home + '/files/x', home + '/trash/files/x')") == ["0"],
        "a second sign-in changes nothing": again.get("already") is True and mounts("u1") == m,
    }
    out = signout("u1")
    checks["closed"] = out.get("ok") is True and closed("u1")
    return checks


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


def one_home(seen):
    create("u2")
    assert signout("u2").get("ok")
    # A hardened unit as root, one started before the sign-in that mounts Home
    # and one after: neither is to see it, or to hold the folder open.
    hardened("before")
    r = signin("u2")
    person("u2", "open(home + '/files/note', 'w').write('kept')")
    hardened("after")
    m = seen["mounts"] = mounts("u2")
    c = {
        "signed in": r.get("ok") is True and sorted(m) == ["/"] and locked("u2"),
        "nobody, root included, adds, renames or removes in Home or in the Trash's own folder": changes_refused("u2"),
        "another person cannot enter": sh(drop("u1") + ["ls", "/home/u2"])[0] != 0
                                       and sh(drop("u1") + ["ls", "/home/u2/trash/files"])[0] != 0,
    }
    for unit in ("before", "after"):
        c[f"a unit with ProtectHome started {unit} the sign-in sees nothing there"] = hidden(unit, "/home/u2", seen)
    r = seen["sign-out, units"] = signout("u2")
    c["and the sign-out with them running is ordinary"] = (r.get("ok") is True and r.get("shut_down") is False
                                                           and r.get("retired") is None and r.get("detached") == [] and closed("u2"))
    sh("systemctl stop tr-before.service tr-after.service")
    signin("u2")
    seen["moves"] = person("u2", "move(home + '/files/note', home + '/trash/files/note')\n"
                                 "print('note' in os.listdir(home + '/files'))\n"
                                 "move(home + '/trash/files/note', home + '/files/note')\n"
                                 "print(open(home + '/files/note').read())\n"
                                 "open(home + '/trash/files/note', 'w').close()\n"
                                 "move(home + '/files/note', home + '/trash/files/note')\n"
                                 "move(home + '/files/note', home + '/config/note')")
    c["to the Trash and back in one rename, never onto another, and to the settings a copy"] = (
        seen["moves"] == ["0", "False", "0", "kept", "EEXIST", "EXDEV"])
    m = mounts("u2")
    # The service killed and started again: the mount stays, and is still its
    # to take down.
    pid = "systemctl show -P MainPID rouge-accounts.service"
    before = sh(pid)[1]
    sh("systemctl kill -s KILL rouge-accounts.service")
    time.sleep(2)
    c["the service is back"] = wait_service()
    after = seen["pids"] = [before, sh(pid)[1]]
    c["as another process"] = "0" not in after and after[0] != after[1]
    c["a restart of a killed service changes no mount"] = mounts("u2") == m and locked("u2")
    # A program of the person's, its directory a folder in the Trash.
    person("u2", "os.mkdir(home + '/trash/files/held')")
    holder = subprocess.Popen(drop("u2") + ["sh", "-c", "cd /home/u2/trash/files/held && exec sleep 600"])
    time.sleep(1)
    c["the program holds the folder"] = holder.poll() is None
    r = seen["sign-out, held"] = signout("u2")
    c["closed with a program in the Trash"] = r.get("ok") is True and closed("u2") and holder.wait(timeout=30) != 0
    # An orderly restart signs everyone out.
    signin("u2")
    sh("systemctl restart rouge-accounts.service")
    c["an orderly restart closes"] = wait_service() and closed("u2")
    r = signin("u2")
    c["and it opens again"] = r.get("ok") is True and mounts("u2") == m and locked("u2")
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
    person("u2", "os.makedirs(home + '/files/shown/inner')\nos.makedirs(home + '/trash/files/CANARY-IN-TRASH')\n"
                 "open(home + '/trash/info/CANARY-RECORD', 'w').close()\nopen(home + '/config/CANARY-IN-CONFIG', 'w').close()")
    # Every grant the TEST image's ceiling gives, and the ones it does not.
    grants = ("--share=network --socket=wayland --socket=pulseaudio --device=dri --allow=per-app-dev-shm "
              "--filesystem=~/files --filesystem=~/trash --filesystem=~/config --filesystem=~/apps --filesystem=~ "
              "--filesystem=home --filesystem=host --filesystem=/home --filesystem=/run/rouge")
    # The runtime has bash and little else: the shell's own globs look, and
    # its standard input says when the folder has been moved.
    probe = ('shopt -s nullglob dotglob globstar; view=(/**/CANARY*); echo "view=${view[*]}"; '
             'beside=(~/trash* ~/config/CANARY*); echo "beside=${beside[*]}"; '
             'cd ~/files/shown/inner || exit; : > ~/files/ready; read -r go; '
             'up=(../*); upup=(../../*); echo "up=${up[*]}"; echo "upup=${upup[*]}"; '
             'echo "step=$(cd -P ../.. 2>/dev/null && pwd -P)"; found=(../**/CANARY* ../../**/CANARY*); echo "found=${found[*]}"; echo end=1')
    p = subprocess.Popen(["python3", "-I", "-c",
                          "import sys, importlib.util as u; "
                          "s = u.spec_from_file_location('fg', sys.argv[1] + '/fg.py'); m = u.module_from_spec(s); s.loader.exec_module(m); "
                          "print(m.as_user('u2', sys.argv[2], timeout=240)[1])", HERE,
                          f"flatpak run {grants} --command=bash {fg.APP} -c '{probe}'"],
                         stdin=subprocess.PIPE, stdout=subprocess.PIPE, text=True)
    for _ in range(600):
        if os.path.exists("/home/u2/files/ready") or p.poll() is not None:
            break
        time.sleep(0.2)
    moved = person("u2", "move(home + '/files/shown', home + '/trash/files/shown')")
    seen["moved"] = moved
    out = seen["app"] = p.communicate("go\n", timeout=300)[0][-3000:]
    said = fg.kv(out)
    return {
        "the app ran, holding the folder while it was moved": moved == ["0"] and said.get("end") == "1",
        "nothing of the Trash or the settings in its view": said.get("view") == "" and said.get("beside") == "",
        "no way up from the held folder": [said.get(k) for k in ("up", "upup", "step", "found")] == ["", "", "", ""],
    }


def odd_accounts(seen):
    create("u2b")
    uid = uid_of("u2b")
    gid = os.stat("/home/u2b/files").st_gid
    unlock("/home/u2b", "/home/u2b/trash")
    sh("rm -rf /home/u2b/trash")
    signout("u2b")
    since = int(time.time())
    r = seen["missing trash"] = signin("u2b")
    c = {"a missing Trash is made again": r.get("ok") is True and locked("u2b") and owner("/home/u2b/trash") == (0, gid, 0o750)
                                          and all(owner(f"/home/u2b/trash/{d}") == (uid, gid, 0o700) for d in ("files", "info")),
         "and the journal says so": journal(since, "was missing and is made again")}

    def refused(user, change):
        create(user)
        unlock(f"/home/{user}")
        change(f"/home/{user}")
        assert signout(user).get("ok")
        since = int(time.time())
        r = seen[user] = signin(user)
        return r, since

    r, since = refused("u3", lambda at: os.setxattr(at, MARK, b"4"))
    c["an unknown mark refuses in words"] = (r.get("ok") is False and "newer version of the system" in r.get("error", "")
                                             and "4" not in r.get("error", "").replace("u3", ""))
    c["the mark is in the journal"] = journal(since, 'folder\'s mark is "4"')
    c["and nothing stays open"] = closed("u3")
    r, _ = refused("u4", lambda at: os.rename(f"{at}/files", f"{at}/elsewhere"))
    c["missing files refuses and says which"] = r.get("ok") is False and "(`files`)" in r.get("error", "") and closed("u4")
    return c


def image_of(user):
    with open(f"{IMAGES}/{user}.home", "rb") as f:
        h = hashlib.sha256()
        while block := f.read(1 << 20):
            h.update(block)
    return h.hexdigest()


def old_account(seen):
    """An account whose record says no layout is an earlier version's: listed
    so, refused by that name, and left byte for byte as it is."""
    create("u5")
    assert signout("u5").get("ok")
    path = f"{RECORDS}/u5.json"
    with open(path) as f:
        record = json.load(f)
    assert record.pop("folderLayout", None) == 3, record
    with open(path, "w") as f:
        json.dump(record, f)

    def now():
        with open(path, "rb") as f:
            return [f.read().hex(), image_of("u5")]
    before = now()
    listed = seen["list"] = next((u for u in request("list").get("users", []) if u.get("user") == "u5"), {})
    r = seen["sign-in"] = signin("u5")
    return {
        "listed with old_layout": listed.get("old_layout") is True,
        "the sign-in refused with that reason": r.get("ok") is False and "made by an earlier version" in r.get("error", ""),
        "nothing opened": closed("u5"),
        "record and image unchanged byte for byte": now() == before,
    }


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

    test("TR1", new_account)
    test("TR2", one_home)
    test("F21", sandbox)
    test("TR3", odd_accounts)
    test("TR4", old_account)

    def wipe(seen):
        r = seen["wipe"] = request("wipe", "u2")
        return {"wiped while signed in": r.get("ok") is True and device("u2") == []
                                         and "/home/u2 " not in open("/proc/self/mountinfo").read()}
    test("wipe", wipe)
    w = result.pop("wipe")
    result["TR2"]["checks"].update(w["checks"])
    result["TR2"]["seen"].update(w["seen"])
    print(json.dumps(result))


if __name__ == "__main__":
    main()
