#!/usr/bin/env python3
"""Guest side of the Flatpak tests F1 to F3 (spec 03 sections 4 and 9, spec
04 section 9.3; T091). Runs as root inside the booted TEST image, standard
library only, with two users already created and signed in through the
account service (os/tests/accounts.py, part FP). The machine has no network
to the outside: the apps come from a small signed repository made here
(os/tests/flatpak-repo.sh, copied beside this file).

    fg.py all USER PASSWORD OTHER

Prints one JSON object on its last line: what each step saw. accounts.py
judges it. Every command run as a user goes through that user's systemd
manager (systemd-run --user), so it has the session's environment as a
sign-in gives it.
"""
import glob
import json
import os
import pwd
import re
import subprocess
import sys
import time
import traceback

HERE = os.path.dirname(os.path.abspath(__file__))
WORK = "/run/fg"
APP = "org.rouge.Test"
RUNTIME = "org.rouge.Test.Platform"
FOLDERS = ["apps", "config", "user"]
OUT = {}


def sh(cmd, timeout=600, env=None):
    r = subprocess.run(cmd, shell=isinstance(cmd, str), capture_output=True, text=True, timeout=timeout, env=env)
    return r.returncode, (r.stdout + r.stderr).strip()


def uid_of(user):
    return pwd.getpwnam(user).pw_uid


def as_user(user, cmd, timeout=600):
    """Run `cmd` (a shell command) as a service of the user's systemd
    manager: the session's environment, with its own scope."""
    uid = uid_of(user)
    env = {"PATH": "/usr/bin:/bin", "XDG_RUNTIME_DIR": f"/run/user/{uid}",
           "DBUS_SESSION_BUS_ADDRESS": f"unix:path=/run/user/{uid}/bus", "HOME": f"/home/{user}"}
    return sh(drop(user) + ["systemd-run", "--user", "--wait", "--pipe", "--quiet", "--collect",
                            "--", "sh", "-c", cmd], timeout=timeout, env=env)


def drop(user):
    """The user's IDs and groups, without PAM (setpriv, util-linux)."""
    uid = uid_of(user)
    return ["setpriv", f"--reuid={uid}", f"--regid={pwd.getpwnam(user).pw_gid}", "--init-groups", "--"]


def step(name, fn):
    t0 = time.time()
    try:
        OUT[name] = fn()
    except Exception:  # noqa: BLE001 - reported to the host
        OUT[name] = {"harness_error": traceback.format_exc()[-2000:]}
    if isinstance(OUT[name], dict):
        OUT[name]["seconds"] = round(time.time() - t0, 1)


def kv(text):
    return dict(l.split("=", 1) for l in text.splitlines() if "=" in l and not l.startswith(" "))


# --- F1: the session -----------------------------------------------------------

def manager(user):
    uid = uid_of(user)
    res = {"start": sh(f"systemctl start user@{uid}.service")}
    for _ in range(60):
        rc, st = sh(f"systemctl is-active user@{uid}.service")
        if st == "active":
            break
        time.sleep(0.5)
    res["state"] = st
    rc, out = as_user(user, "env")
    res["env_rc"] = rc
    res["env"] = kv(out)
    # The remotes the image names, added when the session started
    # (rouge-flatpak-remotes.service), and how that unit ended.
    for _ in range(60):
        rc, st = as_user(user, "systemctl --user show -P ActiveState -P Result rouge-flatpak-remotes.service")
        if st.split()[:1] in (["inactive"], ["failed"]):
            break
        time.sleep(0.5)
    res["remotes_unit"] = st
    res["remotes"] = as_user(user, "flatpak remotes --user --columns=name,url")
    home = f"/home/{user}"
    rc, res["cache"] = sh(f"stat -c '%U %a %i %F' {home}/config/cache; btrfs subvolume show {home}/config/cache | head -3")
    rc, res["flathub_key_from_usr"] = sh(f"cmp /usr/share/rouge/flatpak/remotes/flathub.flatpakrepo "
                                         f"/etc/flatpak/remotes.d/flathub.flatpakrepo && echo same-file-as-fdsdk; "
                                         f"ls -l {home}/config/cache/flatpak/repo/flathub.trustedkeys.gpg 2>&1")
    return res


PAM_HELPER = r'''
import ctypes, ctypes.util, json, sys
service, user, pw = sys.argv[1], sys.argv[2], sys.argv[3].encode()
pam = ctypes.CDLL(ctypes.util.find_library("pam") or "libpam.so.0")
libc = ctypes.CDLL(None)
libc.calloc.restype = ctypes.c_void_p
libc.strdup.restype = ctypes.c_void_p
libc.strdup.argtypes = [ctypes.c_char_p]
pam.pam_getenvlist.restype = ctypes.POINTER(ctypes.c_char_p)
class Msg(ctypes.Structure):
    _fields_ = [("style", ctypes.c_int), ("msg", ctypes.c_char_p)]
class Resp(ctypes.Structure):
    _fields_ = [("resp", ctypes.c_void_p), ("retcode", ctypes.c_int)]
CONV = ctypes.CFUNCTYPE(ctypes.c_int, ctypes.c_int, ctypes.POINTER(ctypes.POINTER(Msg)),
                        ctypes.POINTER(ctypes.POINTER(Resp)), ctypes.c_void_p)
def conv(n, msgs, resp, data):
    rs = ctypes.cast(libc.calloc(n, ctypes.sizeof(Resp)), ctypes.POINTER(Resp))
    for i in range(n):
        if msgs[i].contents.style in (1, 2):
            rs[i].resp = libc.strdup(pw)
    resp[0] = rs
    return 0
class Conv(ctypes.Structure):
    _fields_ = [("conv", CONV), ("data", ctypes.c_void_p)]
c = Conv(CONV(conv), None)
h = ctypes.c_void_p()
out = {"start": pam.pam_start(service.encode(), user.encode(), ctypes.byref(c), ctypes.byref(h))}
out["authenticate"] = pam.pam_authenticate(h, 0)
out["acct_mgmt"] = pam.pam_acct_mgmt(h, 0)
out["open_session"] = pam.pam_open_session(h, 0)
env = {}
lst = pam.pam_getenvlist(h)
i = 0
while lst and lst[i]:
    k, _, v = lst[i].decode().partition("=")
    env[k] = v
    i += 1
out["env"] = env
out["close_session"] = pam.pam_close_session(h, 0)
pam.pam_end(h, 0)
print(json.dumps(out))
'''


def pam_session(user, pw):
    with open(f"{WORK}/pam.py", "w") as f:
        f.write(PAM_HELPER)
    rc, out = sh(["python3", f"{WORK}/pam.py", "rouge-signin", user, pw], timeout=120)
    try:
        return json.loads(out.splitlines()[-1])
    except (ValueError, IndexError):
        return {"error": out[-1500:]}


# --- F2: install, and where every byte went -----------------------------------

def make_repo():
    rc, out = sh(f"bash {HERE}/flatpak-repo.sh {WORK}/repo-dir", timeout=300)
    return {"rc": rc, "out": out[-1500:]}


EXCLUDE = [
    # The folder itself, and the users' images (the folder as the partition sees it).
    "/home/{u}/apps", "/home/{u}/config", "/home/{u}/user", "/var/lib/rouge/homes",
    # The test's own files, and the users' runtime directories (memory, gone
    # at sign-out).
    WORK, "/run/ag", "/run/user/*",
    # The system's own records of what happens: the journal, service and
    # login state, devices, the account service's request log.
    "/var/log/journal", "/run/log", "/run/systemd", "/var/lib/systemd", "/run/udev", "/run/rouge/accounts",
    "/run/credentials", "/var/lib/private/systemd", "/var/log/audit",
]

ROOTS = "/etc /var /tmp /run /home"


def dirs_now():
    rc, out = sh(f"find {ROOTS} -xdev -type d 2>/dev/null", timeout=300)
    return set(out.splitlines())


def leaks(user, stamp, dirs_before):
    uid = uid_of(user)
    ex = [e.format(u=user, uid=uid) for e in EXCLUDE]
    prune = " -o ".join(f"-path '{p}'" for p in ex)
    rc, out = sh(f"find {ROOTS} -xdev \\( {prune} \\) -prune -o -newer {stamp} -print 2>/dev/null",
                 timeout=300)
    paths = sorted(set(l for l in out.splitlines() if l and l not in ex))
    # A directory whose only change is an excluded entry inside it (its
    # modification time moves) is not a write of the test's.
    parents = {os.path.dirname(e) for e in ex} | {"/run/user"}
    paths = [p for p in paths if p not in parents]
    # A directory that was there before and holds nothing new only had an
    # entry made and removed in it (a temporary file): recorded, not judged.
    touched = [p for p in paths if p in dirs_before and not any(q.startswith(p + "/") for q in paths)]
    return {"paths": [p for p in paths if p not in touched], "touched_dirs": touched}


def install(user):
    res = {}
    home = f"/home/{user}"
    res["root_before"] = sorted(os.listdir(home))
    res["remote_add"] = as_user(user, f"flatpak remote-add --user --gpg-import={WORK}/repo-dir/key.gpg rouge-test "
                                      f"file://{WORK}/repo-dir/repo")
    res["install"] = as_user(user, f"flatpak install --user -y --noninteractive rouge-test {APP}", timeout=900)
    res["list"] = as_user(user, "flatpak list --user --columns=application,installation")
    res["root_after"] = sorted(os.listdir(home))
    rc, res["deploy"] = sh(f"ls -d {home}/config/cache/flatpak/app/{APP}/*/stable/active/files "
                           f"{home}/config/cache/flatpak/runtime/{RUNTIME}/*/1/active/files; "
                           f"du -sb {home}/config/cache/flatpak | cut -f1")
    rc, out = sh("find /var/lib/flatpak -mindepth 1 -printf '%p %y %l\\n'")
    res["system_installation"] = sorted(l.strip() for l in out.splitlines())
    res["var_tmp_flatpak_cache"] = glob.glob("/var/tmp/flatpak-cache-*")
    return res


def other_user(other, user):
    res = {"list": as_user(other, "flatpak list --user --columns=application"),
           "info": as_user(other, f"flatpak info {APP}"),
           "read_folder": sh(drop(other) + ["ls", f"/home/{user}"]),
           "read_installation": sh(drop(other) + ["ls", f"/home/{user}/config/cache/flatpak/app"])}
    return res


# --- F3: run, with the patch, then remove ----------------------------------------

INSIDE = r'''
set -u
echo "HOME=$HOME"
echo "XDG_DATA_HOME=$XDG_DATA_HOME"
echo "XDG_CONFIG_HOME=$XDG_CONFIG_HOME"
echo from-the-app > "$XDG_DATA_HOME/proof" && echo "wrote_data=yes" || echo "wrote_data=no"
echo from-the-app > "$HOME/user/fg-from-app" && echo "wrote_user=yes" || echo "wrote_user=no"
for p in "$HOME/config" "$HOME/config/xdg" "$HOME/apps/APP/app.toml" "$HOME/apps/fg-other-app" "$HOME/.var" "$HOME/user" "$HOME/apps/APP/data"; do
  [ -e "$p" ] && echo "visible=$p" || echo "hidden=$p"
done
shopt -s globstar dotglob nullglob
for f in "$HOME"/config/**; do [ -f "$f" ] && echo "config_file=$f"; done
for f in "$HOME"/apps/*; do echo "apps_entry=$f"; done
for f in "$HOME"/*; do echo "home_entry=$f"; done
'''


def run(user):
    res = {}
    home = f"/home/{user}"
    # An app record beside the data folder, and another app's folder: the
    # app must see neither (spec 03 section 4.2).
    as_user(user, f"mkdir -p {home}/apps/{APP} {home}/apps/fg-other-app && echo id={APP} > {home}/apps/{APP}/app.toml "
                  f"&& echo other > {home}/apps/fg-other-app/secret")
    script = INSIDE.replace("APP", APP)
    with open(f"{WORK}/inside.sh", "w") as f:
        f.write(script)
    os.chmod(f"{WORK}/inside.sh", 0o644)
    res["permissions"] = as_user(user, f"flatpak info --show-permissions {APP}")
    res["run"] = as_user(user, f"flatpak run --command=bash {APP} -c \"$(cat {WORK}/inside.sh)\"", timeout=300)
    res["hello"] = as_user(user, f"flatpak run {APP}", timeout=300)
    res["root_after"] = sorted(os.listdir(home))
    rc, res["data_on_host"] = sh(f"stat -c '%U %n' {home}/apps/{APP}/data/data/proof && cat {home}/apps/{APP}/data/data/proof; "
                                 f"cat {home}/user/fg-from-app; ls -A {home}/apps/{APP}")
    return res


def remove(user):
    """Spec 03 section 9: kill, delete the folder, uninstall, unused,
    permissions; then look for anything left that names the app."""
    home = f"/home/{user}"
    res = {"kill": as_user(user, f"flatpak kill {APP}"),
           "rm": as_user(user, f"rm -rf {home}/apps/{APP} {home}/apps/fg-other-app {home}/user/fg-from-app"),
           "uninstall": as_user(user, f"flatpak uninstall --user -y --noninteractive {APP}"),
           "unused": as_user(user, "flatpak uninstall --user -y --noninteractive --unused"),
           "permission_reset": as_user(user, f"flatpak permission-reset {APP}")}
    rc, out = sh(f"find {home} -name '*{APP}*' -printf '%y %p\\n'")
    res["left"] = out.splitlines()
    res["left_files"] = [l for l in res["left"] if not l.startswith("d ")]
    res["list"] = as_user(user, "flatpak list --user --columns=application")
    return res


def main():
    os.makedirs(WORK, exist_ok=True)
    cmd, user, pw, other = sys.argv[1], sys.argv[2], sys.argv[3], sys.argv[4]
    assert cmd == "all"
    step("manager", lambda: manager(user))
    step("manager_other", lambda: manager(other))
    step("pam", lambda: pam_session(user, pw))
    step("repo", make_repo)
    stamp = f"{WORK}/stamp"
    dirs_before = dirs_now()
    open(stamp, "w").close()
    time.sleep(1.1)
    step("install", lambda: install(user))
    step("other", lambda: other_user(other, user))
    step("run", lambda: run(user))
    step("leaks", lambda: leaks(user, stamp, dirs_before))
    step("remove", lambda: remove(user))
    print(json.dumps(OUT))


if __name__ == "__main__":
    main()
