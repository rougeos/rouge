#!/usr/bin/env python3
"""Guest side of the Flatpak tests F1 to F3 (spec 03 sections 4 and 9, spec
04 section 9.3; T091). Runs as root inside the booted TEST image, standard
library only, with two users already created and signed in through the
account service (os/tests/accounts.py, part FP). The machine has no network
to the outside: the apps come from a small signed repository made here
(os/tests/flatpak-repo.sh, copied beside this file).

    fg.py all USER PASSWORD OTHER THIRD THIRD_PASSWORD

THIRD is a signed-in user whose folder the repair tests change (review 1,
item C).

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
GREEDY = "org.rouge.Test.Greedy"
RUNTIME = "org.rouge.Test.Platform"
FE = "/usr/bin/rouge-accounts"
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
    for name in ("cache", "flatpak"):
        rc, res[f"subvolume_{name}"] = sh(f"stat -c '%U %a %i %F' {home}/config/{name}; "
                                          f"btrfs subvolume show {home}/config/{name} | head -3")
    rc, res["flathub_key_from_usr"] = sh(f"cmp /usr/share/rouge/flatpak/remotes/flathub.flatpakrepo "
                                         f"/etc/flatpak/remotes.d/flathub.flatpakrepo && echo same-file-as-fdsdk; "
                                         f"ls -l {home}/config/flatpak/repo/flathub.trustedkeys.gpg 2>&1")
    return res


def system_override():
    """The system's global override: there, resolving, its content, and the
    order that puts it there before any session (review 1, item A)."""
    res = {}
    rc, res["resolves"] = sh("readlink -e /var/lib/flatpak/overrides/global")
    rc, res["content"] = sh("cat /var/lib/flatpak/overrides/global")
    rc, res["tmpfiles_before"] = sh("systemctl show -P Before systemd-tmpfiles-setup.service")
    rc, res["tmpfiles_result"] = sh("systemctl show -P ActiveState -P Result systemd-tmpfiles-setup.service")
    rc, res["user_after"] = sh("systemctl show -P After user@.service")
    rc, res["accounts_after"] = sh("systemctl show -P After rouge-accounts.service")
    return res


def remotes(user):
    """rouge-flatpak-remotes leaves an existing remote alone, disabled and
    filtered included, and one bad file does not stop the others (review 1,
    item G)."""
    home = f"/home/{user}"
    res = {}
    cols = "flatpak remotes --user --show-disabled --columns=name,options,filter"
    # The run at session start first (it may wait a minute on the network).
    for _ in range(200):
        rc, st = as_user(user, "systemctl --user show -P ActiveState rouge-flatpak-remotes.service")
        if st.strip() != "activating":
            break
        time.sleep(1)
    rc, res["first"] = as_user(user, "systemctl --user show -P Result -P ActiveState rouge-flatpak-remotes.service")
    res["modify"] = as_user(user, f"printf 'deny *\\n' > {home}/user/fg-filter && "
                                  f"flatpak remote-modify --user --filter={home}/user/fg-filter flathub && "
                                  f"flatpak remote-modify --user --disable flathub")
    res["before"] = as_user(user, cols)
    res["rerun"] = as_user(user, "systemctl --user start rouge-flatpak-remotes.service; "
                                 "systemctl --user show -P Result rouge-flatpak-remotes.service")
    res["after"] = as_user(user, cols)
    key = sh(f"base64 -w0 {WORK}/repo-dir/key.gpg")[1]
    d = f"{home}/user/fg-remotes"
    res["files"] = as_user(user, f"mkdir -p {d} && printf 'not a remote file\\n' > {d}/a-bad.flatpakrepo && "
                                 f"printf '[Flatpak Repo]\\nUrl=file://{WORK}/repo-dir/repo\\nGPGKey={key}\\n' "
                                 f"> {d}/b-good.flatpakrepo")
    res["script"] = as_user(user, f"/usr/libexec/rouge/flatpak-remotes {d}; echo rc=$?")
    res["added"] = as_user(user, cols)
    res["restore"] = as_user(user, f"flatpak remote-delete --user b-good; flatpak remote-delete --user a-bad 2>/dev/null; "
                                   f"flatpak remote-modify --user --no-filter --enable flathub; rm -rf {d} {home}/user/fg-filter")
    res["restored"] = as_user(user, cols)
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
    # Other system services that may start during the test, with their own
    # state and private temporary folders (fwupd's refresh, for one).
    "/var/lib/fwupd", "/var/cache/fwupd", "/var/cache/fwupdmgr", "/run/motd.d",
    "/tmp/systemd-private-*", "/var/tmp/systemd-private-*",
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
    res["install_greedy"] = as_user(user, f"flatpak install --user -y --noninteractive rouge-test {GREEDY}", timeout=900)
    res["list"] = as_user(user, "flatpak list --user --columns=application,installation")
    rc, res["deploy"] = sh(f"ls -d {home}/config/flatpak/app/{APP}/*/stable/active/files "
                           f"{home}/config/flatpak/runtime/{RUNTIME}/*/1/active/files; "
                           f"du -sb {home}/config/flatpak | cut -f1; ls -A {home}/config/cache")
    rc, out = sh("find /var/lib/flatpak -mindepth 1 -printf '%p %y %l\\n'")
    res["system_installation"] = sorted(l.strip() for l in out.splitlines())
    res["var_tmp_flatpak_cache"] = glob.glob("/var/tmp/flatpak-cache-*")
    return res


def other_user(other, user):
    res = {"list": as_user(other, "flatpak list --user --columns=application"),
           "info": as_user(other, f"flatpak info {APP}"),
           "read_folder": sh(drop(other) + ["ls", f"/home/{user}"]),
           "read_installation": sh(drop(other) + ["ls", f"/home/{user}/config/flatpak/app"])}
    return res


# --- F3: run, with the patch, then remove ----------------------------------------

INSIDE = r'''
set -u
echo "HOME=$HOME"
echo "XDG_DATA_HOME=$XDG_DATA_HOME"
echo "XDG_CONFIG_HOME=$XDG_CONFIG_HOME"
for v in GNUPGHOME HISTFILE PYTHON_HISTORY SQLITE_HISTORY; do echo "passed_$v=${!v:-unset}"; done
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


# What the greedy app looks for: one marker file in each place its manifest
# asks for, made by the user or by root before it runs (MARKERS), and the
# places it must still reach. Then what it gets that the policy does not
# cover yet (the session bus, Flatpak's bus name, devices), recorded; and
# three requests to the Flatpak portal to start a sub-sandbox (review 1,
# item H), whose results land in the app's data folder.
INSIDE_GREEDY = r"""
set -u
for p in MARKERS; do
  [ -e "$p" ] && echo "reached=$p" || echo "hidden=$p"
done
for p in "$HOME/user" "$XDG_DATA_HOME"; do
  [ -e "$p" ] && echo "visible=$p" || echo "missing=$p"
done
echo from-greedy > "$HOME/user/fg-greedy" && echo "wrote_user=yes" || echo "wrote_user=no"
shopt -s nullglob dotglob
for f in "$HOME"/*; do echo "home_entry=$f"; done
for f in /home/*; do echo "slash_home_entry=$f"; done
echo "bus_address=${DBUS_SESSION_BUS_ADDRESS:-}"
n=0; for f in /dev/*; do n=$((n+1)); done; echo "dev_entries=$n"
for d in /dev/vda /dev/vdb /dev/sda /dev/nvme0n1 /dev/dri /dev/kvm /dev/tpm0 /dev/tpmrm0; do [ -e "$d" ] && echo "dev=$d"; done
if command -v gdbus >/dev/null; then
  gdbus introspect --session --dest org.freedesktop.Flatpak --object-path /org/freedesktop/Flatpak/Development >/dev/null 2>&1 \
    && echo "flatpak_session_helper=reachable" || echo "flatpak_session_helper=unreachable"
else
  echo "gdbus=absent"
fi
"""

# One request to the Flatpak portal to start a sub-sandbox, of the kind
# given as $1 (plain, clear-env, or --sandbox with a folder exposed); the
# sub-sandbox writes what it sees into the app's data folder. One at a
# time: three at once once gave "bwrap: Can't chdir to 0" for one of them.
SPAWN = r"""
set -u
app_dir=${XDG_DATA_HOME%/*}
P='--dest org.freedesktop.portal.Flatpak --object-path /org/freedesktop/portal/Flatpak --method org.freedesktop.portal.Flatpak.Spawn'
W='echo "XDG_DATA_HOME=${XDG_DATA_HOME:-unset}" > '
case "$1" in
  plain) gdbus call --session $P "b'/'" "[b'bash', b'-c', b'$W\"\$XDG_DATA_HOME/fg-spawn-plain\"']" '{}' '{}' 0 '{}' ;;
  clear) gdbus call --session $P "b'/'" "[b'bash', b'-c', b'$W\"$app_dir/data/fg-spawn-clear\"']" '{}' '{}' 1 '{}' ;;
  sandbox) gdbus call --session $P "b'/'" "[b'bash', b'-c', b'$W\"$app_dir/sandbox/sub/fg-spawn-sandbox\"']" '{}' '{}' 2 "{'sandbox-expose': <['sub']>}" ;;
esac
"""

# Values of FLATPAK_APP_DATA_DIR that must be refused (review 1, item D):
# each is ignored with a warning, and the default (~/.var/app) cannot be
# made under the folder's read-only root, so the run fails.
BAD_TEMPLATES = ["HOME/apps//{id}/data", "HOME/apps/{id}/data/", "HOME/apps/./{id}/data", "HOME/apps/{id}/../data",
                 "HOME/../HOME_NAME/apps/{id}/data", "HOME/x{id}/{id}/data", "HOME/apps/{id}/{id}", "HOME/apps/{id}x/data",
                 "/{id}/data", "apps/{id}/data", "HOME/apps/data"]


def greedy(user):
    res = {}
    home = f"/home/{user}"
    markers = {f"{home}/config/fg-marker": user, f"{home}/config/cache/fg-marker": user,
               f"{home}/config/flatpak/fg-marker": user, f"{home}/config/xdg/config/fg-marker": user,
               f"{home}/config/xdg/data/fg-marker": user, f"{home}/config/xdg/state/fg-marker": user,
               f"{home}/apps/fg-other-app/data/fg-marker": user, f"{home}/apps/{APP}/data/fg-marker": user,
               "/var/lib/fg-marker": "root", "/etc/fg-marker": "root"}
    for path, owner in markers.items():
        if owner == "root":
            sh(f"echo marker > {path} && chmod 644 {path}")
        else:
            as_user(user, f"mkdir -p {os.path.dirname(path)} && echo marker > {path}")
    script = INSIDE_GREEDY.replace("MARKERS", " ".join(f'"{m}"' for m in markers))
    with open(f"{WORK}/greedy.sh", "w") as f:
        f.write(script)
    os.chmod(f"{WORK}/greedy.sh", 0o644)
    res["permissions"] = as_user(user, f"flatpak info --show-permissions {GREEDY}")
    # The folder the third sub-sandbox is given (the runtime has no mkdir).
    as_user(user, f"mkdir -p {home}/apps/{GREEDY}/data/sandbox/sub")
    res["run"] = as_user(user, f"flatpak run --command=bash {GREEDY} -c \"$(cat {WORK}/greedy.sh)\"", timeout=300)
    data = f"{home}/apps/{GREEDY}/data"
    with open(f"{WORK}/spawn.sh", "w") as f:
        f.write(SPAWN)
    os.chmod(f"{WORK}/spawn.sh", 0o644)
    res["spawn_calls"] = {}
    want = {"plain": f"{data}/data/fg-spawn-plain", "clear": f"{data}/data/fg-spawn-clear",
            "sandbox": f"{data}/sandbox/sub/fg-spawn-sandbox"}
    for kind, w in want.items():
        res["spawn_calls"][kind] = as_user(user, f"flatpak run --command=bash {GREEDY} -c \"$(cat {WORK}/spawn.sh)\" spawn {kind}",
                                           timeout=120)
        for _ in range(40):
            if os.path.exists(w):
                break
            time.sleep(0.5)
    rc, res["spawned"] = sh(" ; ".join(f"echo {w}: $(cat {w} 2>&1)" for w in want.values()))
    for path in markers:
        sh(["rm", "-f", path])
    sh(f"rm -f {home}/user/fg-greedy")
    # The parser: each bad value refused, nothing made anywhere.
    res["bad_templates"] = {}
    for t in BAD_TEMPLATES:
        v = t.replace("HOME_NAME", user).replace("HOME", home)
        res["bad_templates"][v] = as_user(user, f"FLATPAK_APP_DATA_DIR='{v}' flatpak run --command=true {APP}; echo rc=$?",
                                          timeout=120)
    res["root_after"] = sorted(os.listdir(home))
    rc, res["apps_after"] = sh(f"ls -A {home}/apps")
    return res


def delete_data(user):
    """flatpak uninstall --delete-data with our layout (review 1, item E):
    an app's emptied folder goes, a folder that holds the app's record
    stays, and an entry in apps/ with no data folder is not data."""
    home = f"/home/{user}"
    res = {}
    as_user(user, f"rm -rf {home}/apps/fg-other-app/data")
    # The greedy app's folder holds only its data: all of it goes.
    res["one"] = as_user(user, f"flatpak uninstall --user -y --noninteractive --delete-data {GREEDY}")
    res["greedy_folder_left"] = os.path.exists(f"{home}/apps/{GREEDY}")
    # Data of an app that is not installed, beside its record; and folders
    # in apps/ with no data folder (fg-other-app, fg-no-data).
    as_user(user, f"mkdir -p {home}/apps/org.rouge.Gone/data/data {home}/apps/fg-no-data && "
                  f"echo x > {home}/apps/org.rouge.Gone/data/data/x && echo id=org.rouge.Gone > {home}/apps/org.rouge.Gone/app.toml && "
                  f"echo keep > {home}/apps/fg-no-data/keep")
    res["all"] = as_user(user, "flatpak uninstall --user -y --noninteractive --delete-data")
    res["again"] = as_user(user, "flatpak uninstall --user -y --noninteractive --delete-data")
    rc, res["after"] = sh(f"cd {home}/apps && find . -mindepth 1 | sort")
    as_user(user, f"rm -rf {home}/apps/org.rouge.Gone {home}/apps/fg-no-data")
    return res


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


# --- The account service's subvolumes (review 1, item C) -------------------------

def fe(*args, pw=None):
    env = {"PATH": "/usr/bin:/bin"}
    if pw is not None:
        env["PASSWORD"] = pw
    rc, out = sh([FE, *args], timeout=300, env=env)
    try:
        return rc, json.loads(out.splitlines()[-1])
    except (ValueError, IndexError):
        return rc, {"raw": out[-800:]}


def cycle(user, pw):
    """Sign the user out and in again; the sign-in's reply says what the
    service did with config/flatpak and config/cache."""
    out_rc, out = fe("signout", user)
    in_rc, rep = fe("signin", user, pw=pw)
    return {"signout": out_rc, "signin": in_rc, "ok": rep.get("ok"), "session": rep.get("session"),
            "error": rep.get("error")}


def look(path):
    rc, out = sh(f"stat -c '%U %a %i %F' {path}; readlink {path} || true")
    return out


def repair(user, pw):
    home = f"/home/{user}"
    p = f"{home}/config/flatpak"
    res = {"start": look(p)}
    # 1. A plain directory of root's, empty: an earlier build's leftover.
    sh(f"btrfs subvolume delete {p} && mkdir {p}")
    res["root_dir_planted"] = look(p)
    res["root_dir"] = cycle(user, pw)
    res["root_dir_after"] = look(p)
    # 2. An empty subvolume of root's: the earlier build's other leftover.
    sh(f"btrfs subvolume delete {p} && btrfs subvolume create {p}")
    res["root_subvolume_planted"] = look(p)
    res["root_subvolume"] = cycle(user, pw)
    res["root_subvolume_after"] = look(p)
    # 3. A plain directory of the user's: left, reported.
    sh(f"btrfs subvolume delete {p} && mkdir {p} && chown {user}: {p}")
    res["user_dir"] = cycle(user, pw)
    res["user_dir_after"] = look(p)
    # 4. A link to a directory outside: not followed, the target untouched.
    sh(f"rmdir {p} && mkdir -m 755 /run/fg-target && ln -s /run/fg-target {p}")
    res["link"] = cycle(user, pw)
    res["link_after"] = look(p)
    rc, res["target_after"] = sh("stat -c '%U %a' /run/fg-target; ls -A /run/fg-target | wc -l")
    # Back to normal: the link removed, made again at the next sign-in.
    sh(f"rm {p}; rmdir /run/fg-target")
    res["restore"] = cycle(user, pw)
    res["restore_after"] = look(p)
    # What a snapshot shows in place of a nested subvolume, on this kernel,
    # and whether it can be removed (the service's repair of case 1 removes
    # it the same way).
    t = f"{home}/user/.fg-snap"
    rc, res["placeholder"] = sh(f"btrfs -q subvolume create {t} && btrfs -q subvolume create {t}/inner && "
                                f"chown {user}: {t}/inner && btrfs -q subvolume snapshot {t} {t}2 && "
                                f"stat -c '%U %a %i %F' {t}2/inner && ls -A {t}2/inner | wc -l && "
                                f"rmdir {t}2/inner && echo removed; uname -r")
    sh(f"btrfs -q subvolume delete {t}/inner {t} {t}2")
    return res


def main():
    os.makedirs(WORK, exist_ok=True)
    cmd, user, pw, other, third, third_pw = sys.argv[1:7]
    assert cmd == "all"
    step("manager", lambda: manager(user))
    step("manager_other", lambda: manager(other))
    step("system_override", system_override)
    step("pam", lambda: pam_session(user, pw))
    step("repo", make_repo)
    step("remotes", lambda: remotes(user))
    stamp = f"{WORK}/stamp"
    dirs_before = dirs_now()
    open(stamp, "w").close()
    time.sleep(1.1)
    step("install", lambda: install(user))
    step("other", lambda: other_user(other, user))
    step("run", lambda: run(user))
    step("greedy", lambda: greedy(user))
    step("leaks", lambda: leaks(user, stamp, dirs_before))
    step("delete_data", lambda: delete_data(user))
    step("remove", lambda: remove(user))
    step("repair", lambda: repair(third, third_pw))
    print(json.dumps(OUT))


if __name__ == "__main__":
    main()
