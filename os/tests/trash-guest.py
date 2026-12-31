#!/usr/bin/env python3
"""Guest side of TR1 to TR5 and F21 (task T783): the two layouts of a
folder's `user` volume (os/accounts/src/volume.rs). Runs as root inside the
booted TEST image, standard library only; it makes its own accounts. Copied
beside fg.py and flatpak-repo.sh (os/tests/accounts.py, part TR).

A new account has the second layout; one of the first is made here by hand
(`make_old`), since nothing makes it any more.

    trash-guest.py             TR1 to TR4, F21
    trash-guest.py cut N       an old account, its sign-in stopped after step
                               N of the move; the host then cuts the power
    trash-guest.py after N     what is left of it, at the next sign-in
    trash-guest.py back OLD    by hand: the account service at OLD, of the
                               version that the system can go back to, opens a
                               moved account and a new one

Prints one JSON object on its last line: {test: {"checks": {name: bool},
"seen": ...}}.
"""
import ctypes
import errno
import hashlib
import importlib.util
import json
import os
import pwd
import stat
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
TOP = "/run/tr/top"
MARK = "trusted.rouge.layout"
# The test hook's (the service of the TEST image has it).
PAUSE, PAUSED = "/run/rouge/accounts/test-pause", "/run/rouge/accounts/test-paused"
# Kept over a power cut: /var is memory on a TEST image, the users' partition
# is not.
KEPT = "/var/lib/rouge/homes/.trash-guest"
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


def told(needle):
    """How often the service has said it in this start. A count and no time: `journal` reads from the
    beginning of a second, and a line of the step before can stand in the same one."""
    return sh("journalctl -b -u rouge-accounts -o cat")[1].count(needle)


def on_top(user, fn):
    """`fn` with the btrfs top of the open folder of `user`."""
    os.makedirs(TOP, mode=0o700, exist_ok=True)
    rc, out = sh(f"mount -o nosuid,nodev /dev/mapper/{device(user)[0]} {TOP}")
    assert rc == 0, out
    try:
        return fn(TOP)
    finally:
        sh(f"umount {TOP}")


def copies(top):
    return os.listdir(f"{top}/rouge/move") if os.path.isdir(f"{top}/rouge/move") else []


def make_old(user):
    """The signed-in new account `user` made one from before the Trash: its
    `user` volume made again as the first layout had it, and signed out."""
    uid = uid_of(user)
    sh(f"umount -l /home/{user}/user; umount -l {second(user)}")

    def again(top):
        v = f"{top}/home/user"
        rc, out = sh(f"btrfs subvolume delete --recursive {v} && btrfs subvolume create {v}")
        assert rc == 0, out
        for d in ("", "/Documents", "/Downloads", "/Projects"):
            if d:
                os.mkdir(v + d)
            os.chown(v + d, uid, uid)
            os.chmod(v + d, 0o700)
    on_top(user, again)
    r = signout(user)
    assert r.get("ok"), r


def old_account(user, filled=True):
    """An account of the first layout, signed out; what it holds, if any."""
    create(user)
    make_old(user)
    # The sign-in that would move it is told to stop at its first step, so the
    # account is opened as it is and can be filled.
    with open(PAUSE, "w") as f:
        f.write(f"fail move {user} 1\n")
    r = signin(user)
    assert r.get("ok"), r
    if filled:
        fill(user)
    seen = manifest(f"/home/{user}/user")
    assert signout(user).get("ok")
    os.unlink(PAUSE)
    return seen


def fill(user):
    """What a person's folder can hold that a move could lose."""
    r = person(user, """
import socket, subprocess
os.chdir(home)
def put(n, data=b'x'):
    with open(n, 'wb') as f: f.write(data)
for d in ('files', 'trash', 'Documents/deep/er'): os.makedirs(d, exist_ok=True)
put('files/mine'); put('trash/mine'); put('Documents/deep/er/a', b'a' * 100000); put(b'not-utf8-\\xff'); put('empty', b'')
os.chmod('Documents/deep/er/a', 0o755)
with open('sparse', 'wb') as f: f.truncate(1 << 30); f.seek(1 << 29); f.write(b'middle')
put('large', os.urandom(1 << 20) * 100)
put('linked'); os.link('linked', 'Documents/linked-again')
os.symlink('/etc/passwd', 'link'); os.mkfifo('pipe'); socket.socket(socket.AF_UNIX).bind('sock')
os.setxattr('empty', 'user.note', b'kept'); os.setxattr('.', 'user.top', b'on the folder')
subprocess.run(['btrfs', '-q', 'subvolume', 'create', 'Documents/sub'], check=True)
put('Documents/sub/in', b'in a subvolume')
subprocess.run(['btrfs', '-q', 'subvolume', 'snapshot', '-r', 'Documents/sub', 'sub-kept'], check=True)
os.utime('Documents/deep', ns=(1000000001, 2000000002))
print('filled')
""")
    assert r == ["filled"], r
    os.sync()


def manifest(at):
    """Everything a person could tell of the folder at `at`, as a digest a
    path: the same at the old `~/user` and at the new one."""
    out = {}

    def one(path):
        s = os.lstat(path)
        x = [oct(s.st_mode), s.st_uid, s.st_gid, s.st_mtime_ns, s.st_nlink]
        if path != at:
            x.append(s.st_ino)
        if stat.S_ISREG(s.st_mode):
            h = hashlib.sha256()
            with open(path, "rb") as f:
                while block := f.read(1 << 20):
                    h.update(block)
            x += [s.st_size, s.st_blocks, h.hexdigest()]
        if stat.S_ISLNK(s.st_mode):
            x.append(os.readlink(path))
        x.append(sorted((n, os.getxattr(path, n, follow_symlinks=False).hex())
                        for n in os.listxattr(path, follow_symlinks=False) if not n.startswith("trusted.")))
        out[os.path.relpath(path, at)] = repr(x)

    one(at)
    for root, dirs, files in os.walk(at):
        for n in dirs + files:
            one(os.path.join(root, n))
    return out


def differences(a, b):
    return [(k, a.get(k), b.get(k)) for k in sorted(set(a) | set(b)) if a.get(k) != b.get(k)][:8]


def moved(user, before, seen):
    """What must hold of an old account once it is moved and signed in."""
    uid = uid_of(user)
    m = seen["mounts"] = mounts(user)
    now = manifest(f"/home/{user}/user")
    seen["differences"] = differences(before, now)
    top = seen["top"] = on_top(user, lambda top: [sorted(os.listdir(f"{top}/home/user")),
                                                  copies(top)])
    return {
        "~/user is files": m.get("/user", [""])[0] == "/home/user/files",
        "the second mount is the volume": m.get("second", [""])[0] == "/home/user" and m["second"][2:] == [f"0:{uid}", "0o750"],
        "everything compares equal": bool(before) and now == before,
        "the volume holds the two and no copy is left": top == [["files", "trash"], []],
        "and a move to the Trash is one rename": person(user, "os.makedirs(home + '/away')\n"
                                                              "move(second + '/files/away', second + '/trash/files/away')") == ["0"],
    }


def move(seen):
    """TR4: an old account at a sign-in."""
    done, not_done = "u5: the folder has its Trash now", "failed move at step 2"
    before = old_account("u5")
    at_first = told(not_done)
    c = {}
    with open(PAUSE, "w") as f:
        f.write("fail move u5 2\n")
    r = signin("u5")
    m = seen["mounts, failed"] = mounts("u5")
    c["a move that fails signs in the old way"] = (r.get("ok") is True and sorted(m) == ["/", "/apps", "/config", "/user"]
                                                   and m["/user"][0] == "/home/user")
    c["with everything as it was"] = manifest("/home/u5/user") == before
    c["and no copy left"] = on_top("u5", copies) == []
    c["and a line in the journal"] = told(not_done) == at_first + 1 and told(done) == 0
    assert signout("u5").get("ok")
    os.unlink(PAUSE)
    r = seen["sign-in"] = signin("u5")
    c["the next sign-in moves it"] = r.get("ok") is True and told(done) == 1
    c.update(moved("u5", before, seen))
    assert signout("u5").get("ok")
    c["once"] = signin("u5").get("ok") is True and told(done) == 1
    assert signout("u5").get("ok") and closed("u5")
    return c


def cut(step):
    user = f"c{step}"
    before = old_account(user)
    os.makedirs(KEPT, mode=0o700, exist_ok=True)
    with open(f"{KEPT}/{user}.json", "w") as f:
        json.dump(before, f)
    os.sync()
    with open(PAUSE, "w") as f:
        f.write(f"move {user} {step}\n")
    subprocess.Popen([CLIENT, "signin", user], env=dict(os.environ, PASSWORD=PW[user]), stdin=subprocess.DEVNULL,
                     stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL, start_new_session=True)
    for _ in range(600):
        if os.path.exists(PAUSED):
            return True
        time.sleep(0.1)
    return False


def after_cut(step):
    user, seen = f"c{step}", {}
    PW[user] = f"{user}-trash-test-password"
    with open(f"{KEPT}/{user}.json") as f:
        before = json.load(f)
    assert wait_service()
    r = seen["sign-in"] = signin(user)
    checks = {"the sign-in after the cut opens it": r.get("ok") is True}
    checks.update(moved(user, before, seen))
    assert signout(user).get("ok")
    return {"checks": checks, "seen": seen}


def back(old):
    """By hand (the version before is not on a TEST image of this one): its
    account service opens what this one made and moved."""
    before = old_account("b1")
    assert signin("b1").get("ok")
    create("b2")
    person("b2", "open(home + '/note', 'w').write('kept')")
    new = manifest("/home/b2/user")
    places = {user: second(user) for user in ("b1", "b2")}
    for user in ("b1", "b2"):
        person(user, "open(second + '/trash/files/gone', 'w').write('gone')")
        assert signout(user).get("ok")
    program = "/usr/libexec/rouge/rouge-accounts-test-hook"
    rc, out = sh(f"mount --bind {old} {program} && systemctl restart rouge-accounts")
    assert rc == 0 and wait_service(), out
    # The restart starts the greeter again, and on a small machine a password's
    # 512 MiB at the same moment has the kernel kill the service.
    time.sleep(30)
    seen, checks = {}, {}
    try:
        for user, was in (("b1", before), ("b2", new)):
            r = seen[user] = signin(user)
            now = manifest(f"/home/{user}/user")
            seen[f"{user} differences"] = differences(was, now)
            checks[f"{user} opens with everything"] = r.get("ok") is True and now == was
            with open("/proc/self/mountinfo") as f:
                shown = {x.split()[4]: x.split()[3] for x in f}
            checks[f"{user} has its Trash"] = (os.path.isfile(f"{places[user]}/trash/files/gone")
                                               and shown.get(places[user]) == "/home/user"
                                               and shown.get(f"/home/{user}/user") == "/home/user/files")
            assert signout(user).get("ok")
    finally:
        sh(f"systemctl stop rouge-accounts; umount {program}; systemctl start rouge-accounts")
    return {"checks": checks, "seen": seen}


def new_account(seen):
    create("u1")
    uid = uid_of("u1")
    m = seen["mounts"] = mounts("u1")
    at = second("u1")
    again = signin("u1")
    after = mounts("u1")
    checks = {
        "the four mounts and the Trash's": sorted(m) == ["/", "/apps", "/config", "/user", "second"],
        "~/user is files": m.get("/user", [""])[0] == "/home/user/files",
        "the person's, 0700": m.get("/user", ["", "", "", ""])[2:] == [f"{uid}:{uid}", "0o700"],
        "with the standard folders": sorted(os.listdir("/home/u1/user")) == ["Documents", "Downloads", "Projects"],
        "a Trash": all(os.path.isdir(f"{at}/trash/{d}") for d in ("files", "info")),
        "a file goes there in one rename": person("u1", "open(home + '/x', 'w').close()\n"
                                                        "move(second + '/files/x', second + '/trash/files/x')") == ["0"],
        "a second sign-in changes nothing": again.get("already") is True and after == m,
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


def new_layout(seen):
    create("u2")
    uid = uid_of("u2")
    assert signout("u2").get("ok")
    # A hardened unit as root, one started before the sign-in that mounts the
    # Trash and one after: neither is to see it, or to hold the folder open.
    hardened("before")
    r = signin("u2")
    person("u2", "open(home + '/note', 'w').write('kept')")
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
    if sys.argv[1:2] == ["cut"]:
        print(json.dumps({"paused": cut(int(sys.argv[2]))}))
        return
    if sys.argv[1:2] == ["after"]:
        print(json.dumps(after_cut(int(sys.argv[2]))))
        return
    if sys.argv[1:2] == ["back"]:
        print(json.dumps(back(sys.argv[2])))
        return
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
    test("TR2", new_layout)
    test("F21", sandbox)
    test("TR3", odd_accounts)
    test("TR4", move)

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
