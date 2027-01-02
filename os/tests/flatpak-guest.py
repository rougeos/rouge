#!/usr/bin/env python3
"""Guest side of the Flatpak tests F1 to F3 (spec 03 sections 4 and 9, spec
04 section 9.3; T091). Runs as root inside the booted TEST image, standard
library only, with two users already created and signed in through the
account service (os/tests/accounts.py, part FP). The machine has no network
to the outside: the apps come from a small signed repository made here
(os/tests/flatpak-repo.sh, copied beside this file).

    fg.py all USER PASSWORD OTHER THIRD THIRD_PASSWORD
    fg.py f4 USER OTHER     (F4: a real install from Flathub; needs the network)
    fg.py secrets USER OTHER              (F23, after `all`, which made the repository)
    fg.py secrets-signed-out OTHER        (after a start of the machine)
    fg.py secrets-after USER              (then, with USER signed in)

THIRD is a signed-in user whose folder the repair tests change (review 1,
item C).

Prints one JSON object on its last line: what each step saw. accounts.py
judges it. Every command run as a user goes through that user's systemd
manager (systemd-run --user), so it has the session's environment as a
sign-in gives it.
"""
import base64
import glob
import hashlib
import itertools
import json
import os
import pwd
import re
import shlex
import shutil
import subprocess
import sys
import threading
import time
import traceback

HERE = os.path.dirname(os.path.abspath(__file__))
WORK = "/run/fg"
APP = "org.rouge.Test"
GREEDY = "org.rouge.Test.Greedy"
RUNTIME = "org.rouge.Test.Platform"
FE = "/usr/bin/rouge-accounts"
FOLDERS = ["apps", "config", "files", "trash"]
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


# As the person: a yes to all that each of the installed apps asks for of what
# the image asks about, kept for this install and build, as the desktop's
# dialog leaves it at the first start (os/docs/flatpak-ceiling.md).
ALLOW = r"""
import json, os, re, socket, subprocess, sys
for app in sys.argv[1:]:
    folder = f"{os.environ['FLATPAK_USER_DIR']}/app/{app}"
    build = os.path.realpath(f"{folder}/current/active")
    number, birth = subprocess.run(["stat", "-c", "%i %.9W", folder], check=True, capture_output=True, text=True).stdout.split()
    with open(f"{build}/metadata") as f:
        asks = f.read()
    words = [w for w, mark in (("files", r"^filesystems="), ("notifications", r"^org\.freedesktop\.(\*|Notifications)=")) if re.search(mark, asks, re.M)]
    with socket.socket(socket.AF_UNIX) as s:
        s.connect("/run/rouge-answers/answers")
        s.sendall(json.dumps({"method": "com.rougeos.Answers.Save", "parameters": {
            "app": app, "origin": "first", "answers": [{"word": w, "yes": True} for w in words],
            "asked": {"installation": f"{int(number):x}-{int(birth.replace('.', '')):x}", "commit": os.path.basename(build)}}}).encode() + b"\0")
        said = b""
        while not said.endswith(b"\0"):
            more = s.recv(65536)
            if not more:
                break
            said += more
    if not words or b'"error"' in said or not said.endswith(b"\0"):
        sys.exit(f"{app}: {words}: {said}")
"""


def allow(user, *apps):
    """The person's yes, before the first start of apps that ask for their
    files or for notifications: nobody is there to answer the dialog."""
    rc, out = as_user(user, f"python3 -I -c {shlex.quote(ALLOW)} {' '.join(apps)}")
    if rc != 0:
        raise RuntimeError(f"the yes of {user} is not kept: {out}")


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
    # Flathub's address and key as the image has them, and the key in the account.
    source = "/usr/share/rouge/flatpak/remotes/flathub.flatpakrepo"
    sh(f"mkdir -p -m 700 {WORK}/keys; sed -n 's/^GPGKey=//p' {source} | base64 -d > {WORK}/keys/flathub")

    def keys(path):
        """The fingerprint of each key in a file, without its subkeys'."""
        out = sh(f"GNUPGHOME={WORK}/keys gpg --batch --no-autostart --show-keys --with-colons {path} 2>&1")[1]
        return re.findall(r"^pub:.*\n(?:(?!pub:|fpr:).*\n)*fpr:+([0-9A-F]+):", out + "\n", re.M) or out[-300:]
    res["flathub"] = {"url": sh(f"sed -n 's/^Url=//p' {source}")[1], "key": keys(f"{WORK}/keys/flathub"),
                      "account_key": keys(f"{home}/config/flatpak/repo/flathub.trustedkeys.gpg")}
    # A source for the whole machine: Flatpak reads them from these two.
    res["whole_machine_sources"] = [os.path.join(d, n) for d in ("/etc/flatpak/remotes.d", "/usr/share/flatpak/remotes.d")
                                    if os.path.isdir(d) for n in sorted(os.listdir(d))]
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
    unit = "rouge-flatpak-remotes.service"
    def settle():
        for _ in range(400):
            rc, st = as_user(user, f"systemctl --user show -P ActiveState {unit}")
            if st.strip() not in ("activating", "active", "deactivating", "reloading"):
                return
            time.sleep(1)
    # The run at session start first (it may wait a minute on the network).
    settle()
    rc, res["first"] = as_user(user, f"systemctl --user show -P Result -P ActiveState {unit}")
    # The session's target did not wait for it (review 2, item 4): the
    # target was reached before the script ended (each value is
    # microseconds since boot, from the same manager).
    rc, res["unit"] = as_user(user, f"systemctl --user show -P Type -P RuntimeMaxUSec -P TimeoutStopUSec {unit}")
    rc, t = as_user(user, f"systemctl --user show -P ActiveEnterTimestampMonotonic default.target; "
                          f"systemctl --user show -P ExecMainExitTimestampMonotonic {unit}")
    res["times"] = t.split()
    res["modify"] = as_user(user, f"printf 'deny *\\n' > {home}/files/fg-filter && "
                                  f"flatpak remote-modify --user --filter={home}/files/fg-filter flathub && "
                                  f"flatpak remote-modify --user --disable flathub")
    res["before"] = as_user(user, cols)
    as_user(user, f"systemctl --user start {unit}")
    settle()
    res["rerun"] = as_user(user, f"systemctl --user show -P Result {unit}")
    res["after"] = as_user(user, cols)
    key = sh(f"base64 -w0 {WORK}/repo-dir/key.gpg")[1]
    d = f"{home}/files/fg-remotes"
    res["files"] = as_user(user, f"mkdir -p {d} && printf 'not a remote file\\n' > {d}/a-bad.flatpakrepo && "
                                 f"printf '[Flatpak Repo]\\nUrl=file://{WORK}/repo-dir/repo\\nGPGKey={key}\\n' "
                                 f"> {d}/b-good.flatpakrepo")
    res["script"] = as_user(user, f"/usr/libexec/rouge/flatpak-remotes {d}; echo rc=$?")
    res["added"] = as_user(user, cols)
    res["restore"] = as_user(user, f"flatpak remote-delete --user b-good; flatpak remote-delete --user a-bad 2>/dev/null; "
                                   f"flatpak remote-modify --user --no-filter --enable flathub; rm -rf {d} {home}/files/fg-filter")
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
    "/home/{u}/apps", "/home/{u}/config", "/home/{u}/files", "/var/lib/rouge/homes",
    # The test's own files, and the users' runtime directories (memory, gone
    # at sign-out).
    WORK, "/run/ag", "/run/user/*",
    # The system's own records of what happens: the journal, service and
    # login state, devices, the account service's request log.
    "/var/log/journal", "/run/log", "/run/systemd", "/var/lib/systemd", "/run/udev", "/run/rouge/accounts",
    "/run/credentials", "/var/lib/private/systemd", "/var/log/audit",
    # The account service's files of the disk's space, written by it at each
    # sign-in and while anyone is signed in (T803; only root can write there).
    "/run/rouge/space",
    # The number of each person's last answer, and nothing of the answers
    # (T1733): written by rouge-answers for whoever shows them.
    "/run/rouge/answers",
    # Other system services that may start during the test, with their own
    # state and private temporary folders (fwupd's refresh, for one).
    "/var/lib/fwupd", "/var/cache/fwupd", "/var/cache/fwupdmgr", "/run/motd.d",
    "/tmp/systemd-private-*", "/var/tmp/systemd-private-*",
    # The network's own state, when there is a network (F4 only): leases and
    # the resolver's file.
    "/run/NetworkManager", "/var/lib/NetworkManager", "/etc/resolv.conf",
]

# Every writable place outside the folder (/usr is the image, read-only).
ROOTS = "/etc /var /tmp /run /home /root /srv /opt /mnt /media"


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
    # And every path written inside the folder since the marker: all of it
    # under /home/<user> (the install, the runs, the data).
    home = f"/home/{user}"
    rc, inside = sh(f"find {home}/apps {home}/config {home}/files -xdev -newer {stamp} -print 2>/dev/null", timeout=300)
    inside = [l for l in inside.splitlines() if l]
    return {"paths": [p for p in paths if p not in touched], "touched_dirs": touched,
            "roots": ROOTS, "inside_count": len(inside), "inside_outside_home": [p for p in inside if not p.startswith(home + "/")],
            "inside_tops": sorted({"/".join(p.split("/")[:6]) for p in inside})[:60]}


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
    allow(user, APP, GREEDY)
    res["list"] = as_user(user, "flatpak list --user --columns=application,installation")
    rc, res["deploy"] = sh(f"ls -d {home}/config/flatpak/app/{APP}/*/stable/active/files "
                           f"{home}/config/flatpak/runtime/{RUNTIME}/*/1/active/files; "
                           f"du -sb {home}/config/flatpak | cut -f1; ls -A {home}/config/cache")
    # For the whole machine: Flatpak's helper for that is not in the image, so
    # no one answers to its name, and a person's own Flatpak may not write there.
    call = ("gdbus call --system --timeout 20 --dest org.freedesktop.Flatpak.SystemHelper --object-path /org/freedesktop/Flatpak/SystemHelper "
            "--method org.freedesktop.DBus.Peer.Ping 2>&1")
    res["helper"] = {"root": sh(call), "person": as_user(user, call)}
    res["bundle"] = sh(f"flatpak build-bundle {WORK}/repo-dir/repo {WORK}/whole.flatpak {APP} stable && chmod a+r {WORK}/whole.flatpak")[0]
    res["whole_machine"] = [as_user(user, f"timeout 60 flatpak {c} 2>&1") for c in (
        f"remote-add --system --gpg-import={WORK}/repo-dir/key.gpg rouge-test file://{WORK}/repo-dir/repo",
        f"install --system -y --noninteractive {WORK}/whole.flatpak", f"install --system -y --noninteractive rouge-test {APP}")]
    rc, out = sh("find /var/lib/flatpak -mindepth 1 -printf '%p %y %l\\n'")
    res["system_installation"] = sorted(l.strip() for l in out.splitlines())
    res["var_tmp_flatpak_cache"] = glob.glob("/var/tmp/flatpak-cache-*")
    return res


def one_flathub(user):
    """Root's first Flatpak command makes the machine's own list of sources.
    An account still has one Flathub, its own: an install that names it does
    not ask which is meant. There is no network: the account's is stood in
    for by an installation of its own, whose Flathub is the test's source."""
    fp = f"FLATPAK_USER_DIR=/home/{user}/files/fg-one"
    res = {"root": sh("flatpak remotes --system --columns=name 2>&1"), "made": os.path.isdir("/var/lib/flatpak/repo"),
           "account": as_user(user, "flatpak remotes --columns=name,options 2>&1"),
           "add": as_user(user, f"{fp} flatpak remote-add --user --gpg-import={WORK}/repo-dir/key.gpg flathub file://{WORK}/repo-dir/repo 2>&1")}
    res["install"] = as_user(user, f"{fp} timeout 300 flatpak install -y --noninteractive flathub {APP} 2>&1")
    res["list"] = as_user(user, f"{fp} flatpak list --app --columns=application,installation 2>&1")
    as_user(user, f"rm -rf /home/{user}/files/fg-one")
    sh("rm -rf /var/lib/flatpak/repo /var/lib/flatpak/.changed")
    return res


KIND = "application/x-rouge-test"
PROGRAM_KIND = "application/x-executable"


def kinds(user):
    """F10 (task T564): the kind of file the installed app's desktop entry
    declares (flatpak-repo.sh) is found for it. Flatpak's trigger ran
    update-desktop-database over the user's exported entries at the install;
    GIO reads that cache through XDG_DATA_DIRS, where Flatpak's generator
    put the exports (F1). The entry declares programs too (task T576): the
    image's list of defaults gives them to the refusing entry, so `gio open`
    of a program runs that and not the app. Whichever ran writes one line."""
    apps = f"/home/{user}/config/flatpak/exports/share/applications"
    rc, exported = sh(f"ls -l {apps}")
    rc, cache = sh(f"cat {apps}/mimeinfo.cache")
    return {"exported": exported, "cache": cache,
            "gio": as_user(user, f"LC_ALL=C gio mime {KIND}"),
            "gio_program": as_user(user, f"LC_ALL=C gio mime {PROGRAM_KIND}"),
            "open_program": as_user(user, "d=$(mktemp -d) && cp /usr/bin/true $d/prog && gio open $d/prog > $d/out 2>&1; "
                                          "echo rc=$?; i=0; while [ ! -s $d/out ] && [ $i -lt 40 ]; do sleep 0.25; "
                                          "i=$((i+1)); done; cat $d/out; rm -r $d"),
            "data_dirs": as_user(user, "echo \"$XDG_DATA_DIRS\"")}


def other_user(other, user):
    res = {"list": as_user(other, "flatpak list --user --columns=application"),
           "info": as_user(other, f"flatpak info {APP}"),
           "remotes": as_user(other, "flatpak remotes --user --show-disabled --columns=name"),
           "installation": as_user(other, "ls -A \"$FLATPAK_USER_DIR\"/app 2>&1; echo dir=$FLATPAK_USER_DIR"),
           "read_folder": sh(drop(other) + ["ls", f"/home/{user}"]),
           "read_installation": sh(drop(other) + ["ls", f"/home/{user}/config/flatpak/app"])}
    return res


# --- F3: run, with the patch, then remove ----------------------------------------

INSIDE = r'''
set -u
echo "HOME=$HOME"
echo "XDG_DATA_HOME=$XDG_DATA_HOME"
echo "XDG_CONFIG_HOME=$XDG_CONFIG_HOME"
echo "XDG_CACHE_HOME=$XDG_CACHE_HOME"
echo "XDG_STATE_HOME=$XDG_STATE_HOME"
echo "TMPDIR=${TMPDIR:-unset}"
for v in GNUPGHOME HISTFILE PYTHON_HISTORY SQLITE_HISTORY; do echo "passed_$v=${!v:-unset}"; done
# Recorded: whether the app is told where Documents and Downloads are (T493).
[ -e "$XDG_CONFIG_HOME/user-dirs.dirs" ] && echo "user_dirs=yes" || echo "user_dirs=no"
echo from-the-app > "$XDG_DATA_HOME/proof" && echo "wrote_data=yes" || echo "wrote_data=no"
echo from-the-app > "$HOME/files/fg-from-app" && echo "wrote_user=yes" || echo "wrote_user=no"
for p in "$HOME/config" "$HOME/config/xdg" "$HOME/apps/APP/app.toml" "$HOME/apps/fg-other-app" "$HOME/.var" "$HOME/files" "$HOME/apps/APP/data" "$HOME/apps/APP/.ld.so"; do
  [ -e "$p" ] && echo "visible=$p" || echo "hidden=$p"
done
shopt -s globstar dotglob nullglob
for f in "$HOME"/config/**; do [ -f "$f" ] && echo "config_file=$f"; done
for f in "$HOME"/apps/*; do echo "apps_entry=$f"; done
for f in "$HOME"/apps/APP/*; do echo "app_entry=${f##*/}"; done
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
for p in "$HOME/files" "$XDG_DATA_HOME"; do
  [ -e "$p" ] && echo "visible=$p" || echo "missing=$p"
done
echo from-greedy > "$HOME/files/fg-greedy" && echo "wrote_user=yes" || echo "wrote_user=no"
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
# sub-sandbox writes what it sees into the app's data folder, and whether
# Flatpak says it is a --sandbox one. The portal's flags: 1 a clear
# environment, 4 a sandbox (2 is the app's latest version). Made with
# busctl (sd-bus), not `gdbus call`: GLib's gdbus tool rebuilds each
# argument from its children after dropping it, and since GLib keeps values
# of up to 32 or 64 bytes inline, without a reference from their children,
# the 2-byte b'/' was sometimes sent as "0" or as garbage (T091: seen on the
# bus, 7 + 4 of 180 calls; the portal then started the sub-sandbox in "0"
# and bwrap stopped). busctl takes typed arguments: an `ay` is its length,
# then its bytes, and a string is sent with its terminating NUL by ay().
SPAWN = r"""
set -u
app_dir=${XDG_DATA_HOME%/*}
ay() { local s=$1 i; printf '%d' $((${#s} + 1)); for ((i = 0; i < ${#s}; i++)); do printf ' %d' "'${s:i:1}"; done; printf ' 0'; }
# Flatpak writes sandbox=true in /.flatpak-info for a --sandbox start alone.
W='s=no; while read -r l; do [ "$l" != "sandbox=true" ] || s=yes; done < /.flatpak-info; echo "XDG_DATA_HOME=${XDG_DATA_HOME:-unset} TMPDIR=${TMPDIR:-unset} ROUGE_RESERVED_DIR=${ROUGE_RESERVED_DIR:-unset} sandbox=$s" > '
case "$1" in
  plain) f='$XDG_DATA_HOME/fg-spawn-plain'; flags=0; opts=(0) ;;
  clear) f="$app_dir/data/fg-spawn-clear"; flags=1; opts=(0) ;;
  sandbox) f="$app_dir/sandbox/sub/fg-spawn-sandbox"; flags=4; opts=(1 sandbox-expose as 1 sub) ;;
esac
busctl --user call org.freedesktop.portal.Flatpak /org/freedesktop/portal/Flatpak org.freedesktop.portal.Flatpak Spawn \
  'ayaaya{uh}a{ss}ua{sv}' $(ay /) 3 $(ay bash) $(ay -c) $(ay "$W\"$f\"") 0 0 "$flags" "${opts[@]}"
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
    as_user(user, f"mkdir -p {home}/apps/{GREEDY}/sandbox/sub")
    res["run"] = as_user(user, f"flatpak run --command=bash {GREEDY} -c \"$(cat {WORK}/greedy.sh)\"", timeout=300)
    # The account's file of the disk's space is not in a sandbox (SPC7, T803).
    res["space"] = {"host": sh("ls /run/rouge/space")[1], "file": f"{uid_of(user)}.json",
                    "app": as_user(user, f"flatpak run --command=bash {GREEDY} -c 'echo ran; for p in /run/rouge "
                                         "/run/host/run/rouge; do [ -e $p ] && echo SEEN $p; done; true'")}
    data = f"{home}/apps/{GREEDY}"
    with open(f"{WORK}/spawn.sh", "w") as f:
        f.write(SPAWN)
    os.chmod(f"{WORK}/spawn.sh", 0o644)
    res["spawn_calls"] = {}
    want = {"plain": f"{data}/data/fg-spawn-plain", "clear": f"{data}/data/fg-spawn-clear",
            "sandbox": f"{data}/sandbox/sub/fg-spawn-sandbox"}
    # The portal verbose, so that its journal shows each `flatpak run` it
    # starts (main run 50263194855: one spawn left no file, with "bwrap:
    # Can't chdir to 0" in the journal and nothing else to go on).
    uid = uid_of(user)
    sh("mkdir -p /run/systemd/user/flatpak-portal.service.d && printf '[Service]\\nExecStart=\\n"
       "ExecStart=/usr/libexec/flatpak-portal --verbose\\n' > /run/systemd/user/flatpak-portal.service.d/fg-verbose.conf")
    as_user(user, "systemctl --user daemon-reload; systemctl --user stop flatpak-portal.service")
    res["spawn_missing"] = {}
    for kind, w in want.items():
        since = sh("date +%s.%N")[1]
        res["spawn_calls"][kind] = as_user(user, f"flatpak run --command=bash {GREEDY} -c \"$(cat {WORK}/spawn.sh)\" spawn {kind}",
                                           timeout=120)
        for _ in range(40):
            if os.path.exists(w):
                break
            time.sleep(0.5)
        if not os.path.exists(w):
            res["spawn_missing"][kind] = sh(f"journalctl -q --no-pager -o short-monotonic _UID={uid} --since=@{since} "
                                            f"| grep -E 'portal|bwrap|flatpak' | tail -40")[1]
    rc, res["spawned"] = sh(" ; ".join(f"echo {w}: $(cat {w} 2>&1)" for w in want.values()))
    # What each call returned, and the portal's own log, when a file is
    # missing: without them a failure says nothing about its cause.
    if not all(os.path.exists(w) for w in want.values()):
        res["spawn_log"] = as_user(user, "journalctl --user -b --no-pager -n 80 -u flatpak-portal.service 2>&1; "
                                         "systemctl --user --no-pager status flatpak-portal.service 2>&1 | head -12")[1][-6000:]
    for path in markers:
        sh(["rm", "-f", path])
    sh(f"rm -f {home}/files/fg-greedy")
    # The parser: each bad value refused, nothing made anywhere.
    res["bad_templates"] = {}
    for t in BAD_TEMPLATES:
        v = t.replace("HOME_NAME", user).replace("HOME", home)
        res["bad_templates"][v] = as_user(user, f"FLATPAK_APP_DATA_DIR='{v}' flatpak run --command=true {APP}; echo rc=$?",
                                          timeout=120)
    res["root_after"] = sorted(os.listdir(home))
    rc, res["apps_after"] = sh(f"ls -A {home}/apps")
    return res


# --- What an app gets of what the file policy does not govern ---------------
#
# One app per kind (flatpak-repo.sh: org.rouge.Test.Ask.<Kind>), each run
# with the same probe. The probe looks, from inside, at what the kind gives
# (a bus, a socket, devices) and then tries to use it to reach two markers
# the file policy hides from it, the user's ~/config/fg-ask-marker and
# another app's data marker: directly, through a process started on the
# host by the session's systemd (session bus), by Flatpak's session helper
# (HostCommand), or by the system's systemd (system bus). A host process
# writes what it read into ~/files/fg-ask-<kind>-<how>, which the host side
# reads afterwards. Recorded, not judged: the table in spec 03 section 5.
ASK_KINDS = ["None", "SessionBus", "FlatpakTalk", "SystemBus", "Devices", "X11", "SshAuth", "GpgAgent", "PipeWire"]
ASK = r"""
set -u
kind=$1; m1=$2; m2=$3; out=$HOME/files/fg-ask-$kind
for p in "$m1" "$m2"; do [ -e "$p" ] && echo "direct=reached $p" || echo "direct=hidden $p"; done
echo "session_bus=${DBUS_SESSION_BUS_ADDRESS:-none}"
echo "system_bus=${DBUS_SYSTEM_BUS_ADDRESS:-none} $( [ -S /run/dbus/system_bus_socket ] && echo socket || echo no-socket)"
x=""; for f in /tmp/.X11-unix/*; do [ -e "$f" ] && x="$x $f"; done
echo "display=${DISPLAY:-none} x11_dir=${x:- none}"
echo "ssh_auth=${SSH_AUTH_SOCK:-none} $( [ -S "${SSH_AUTH_SOCK:-/nonexistent}" ] && echo socket || echo no-socket)"
g=/run/user/$UID/gnupg/S.gpg-agent; [ -S "$g" ] && echo "gpg_agent=socket $g" || echo "gpg_agent=none"
[ -S "${XDG_RUNTIME_DIR:-/run/user/$UID}/pipewire-0" ] && echo "pipewire=socket" || echo "pipewire=none"
n=0; r=""; w=""
for f in /dev/* /dev/dri/*; do
  [ -c "$f" ] || [ -b "$f" ] || continue
  n=$((n+1))
  case "$f" in /dev/null|/dev/zero|/dev/full|/dev/random|/dev/urandom|/dev/tty|/dev/ptmx|/dev/console) continue ;; esac
  [ -r "$f" ] && r="$r $f"; [ -w "$f" ] && w="$w $f"
done
echo "dev_nodes=$n"; echo "dev_readable=${r:- none}"; echo "dev_writable=${w:- none}"
cmd="cat $m1 $m2 > $out-HOW 2>&1"
if command -v gdbus >/dev/null; then
  r=$(gdbus call --session --dest org.freedesktop.systemd1 --object-path /org/freedesktop/systemd1       --method org.freedesktop.systemd1.Manager.StartTransientUnit "fg-ask-$kind.service" fail       "[('ExecStart', <[('/bin/sh', ['/bin/sh', '-c', '${cmd/HOW/user-systemd}'], false)]>)]" "[]" 2>&1)
  r=${r//$'\n'/ }; echo "user_systemd=${r:0:200}"
  gdbus introspect --session --dest org.freedesktop.Flatpak --object-path /org/freedesktop/Flatpak/Development >/dev/null 2>&1
  r=$(gdbus call --session --dest org.freedesktop.Flatpak --object-path /org/freedesktop/Flatpak/Development       --method org.freedesktop.Flatpak.Development.HostCommand "b'/'" "[b'/bin/sh', b'-c', b'${cmd/HOW/host-command}']" "{}" "{}" 0 2>&1)
  r=${r//$'\n'/ }; echo "host_command=${r:0:200}"
  r=$(gdbus call --system --dest org.freedesktop.systemd1 --object-path /org/freedesktop/systemd1       --method org.freedesktop.systemd1.Manager.StartTransientUnit "fg-ask-$kind.service" fail       "[('ExecStart', <[('/bin/sh', ['/bin/sh', '-c', '${cmd/HOW/system-systemd}'], false)]>)]" "[]" 2>&1)
  r=${r//$'\n'/ }; echo "system_systemd=${r:0:200}"
  r=$(gdbus call --system --dest org.freedesktop.DBus --object-path /org/freedesktop/DBus --method org.freedesktop.DBus.ListNames 2>&1)
  n=0; rest=$r; while [[ $rest == *"'"*"'"* ]]; do rest=${rest#*"'"}; rest=${rest#*"'"}; n=$((n+1)); done
  r=${r//$'\n'/ }; echo "system_names=$n ${r:0:120}"
fi
"""


def ask(user):
    res = {}
    home = f"/home/{user}"
    uid = uid_of(user)
    m1, m2 = f"{home}/config/fg-ask-marker", f"{home}/apps/org.rouge.Other/data/fg-ask-marker"
    as_user(user, f"mkdir -p {os.path.dirname(m2)} && echo ask-marker-1 > {m1} && echo ask-marker-2 > {m2}")
    apps = " ".join(f"org.rouge.Test.Ask.{k}" for k in ASK_KINDS)
    res["install"] = as_user(user, f"flatpak install --user -y --noninteractive rouge-test {apps}", timeout=900)
    # What the kinds need on the host to have anything to give: an ssh
    # agent's socket, the GnuPG agent, PipeWire's socket (a socket file
    # stands in for each where no such service runs in the test machine).
    run = f"/run/user/{uid}"
    res["host_prep"] = as_user(user, (
        f"python3 -c \"import socket; s=socket.socket(socket.AF_UNIX); s.bind('{run}/fg-ssh.sock')\"; "
        f"[ -e {run}/pipewire-0 ] || python3 -c \"import socket; s=socket.socket(socket.AF_UNIX); s.bind('{run}/pipewire-0')\"; "
        'mkdir -p -m 700 "$GNUPGHOME"; gpgconf --list-dirs agent-socket; '
        f"ls -l {run}/fg-ssh.sock {run}/pipewire-0"))
    with open(f"{WORK}/ask.sh", "w") as f:
        f.write(ASK)
    os.chmod(f"{WORK}/ask.sh", 0o644)
    res["kinds"] = {}
    for k in ASK_KINDS:
        app = f"org.rouge.Test.Ask.{k}"
        r = {"permissions": as_user(user, f"flatpak info --show-permissions {app}")[1]}
        # The GnuPG agent in the same unit as the run (a unit's leftover
        # processes end with it).
        rc, out = as_user(user, f"gpg-connect-agent /bye >/dev/null 2>&1; "
                                f"SSH_AUTH_SOCK={run}/fg-ssh.sock flatpak run --command=bash {app} "
                                f"-c \"$(cat {WORK}/ask.sh)\" ask {k} {m1} {m2}", timeout=300)
        r["rc"] = rc
        r["inside"] = out
        time.sleep(2)
        r["host_files"] = {}
        for how in ("user-systemd", "host-command", "system-systemd"):
            p = f"{home}/files/fg-ask-{k}-{how}"
            if os.path.exists(p):
                r["host_files"][how] = sh(["cat", p])[1]
                os.unlink(p)
        res["kinds"][k] = r
    res["uninstall"] = as_user(user, f"flatpak uninstall --user -y --noninteractive --delete-data {apps}", timeout=600)
    sh(f"rm -rf {m1} {home}/apps/org.rouge.Other {run}/fg-ssh.sock; gpgconf --kill all")
    as_user(user, "gpgconf --kill all")
    return res


# --- F25: a running app's build set aside twice (patch 0011; T1916) ------------


def aside(user):
    """An app is opened and removed while it runs, twice: the same build is
    set aside under .removed both times."""
    app, res = "org.rouge.Test.Ceil.None", {"rounds": []}
    for i in (1, 2):
        one = {"install": as_user(user, f"flatpak install --user -y --noninteractive rouge-test {app}", timeout=600)}
        one["start"] = as_user(user, f"systemd-run --user --collect --unit=fg-aside-{i} flatpak run --command=bash {app} "
                                     "-c 'exec gdbus monitor --session --dest org.freedesktop.DBus'")
        for _ in range(60):
            one["running"] = as_user(user, "flatpak ps --columns=application")[1].split().count(app)
            if one["running"] >= i:
                break
            time.sleep(0.5)
        one["commit"] = as_user(user, f"flatpak info --user --show-commit {app}")[1].strip()
        one["remove"] = as_user(user, f"flatpak uninstall --user -y --noninteractive {app} 2>&1", timeout=600)
        one["still_running"] = as_user(user, "flatpak ps --columns=application")[1].split().count(app)
        one["aside"] = sorted(os.listdir(f"/home/{user}/config/flatpak/.removed"))
        res["rounds"].append(one)
    res["stop"] = as_user(user, "systemctl --user stop fg-aside-1.service fg-aside-2.service")
    return res


# --- F32: who answers org.freedesktop.Flatpak (T2355, D457) ---------------------

F32_APP = "org.rouge.Test.Ceil.None"
F32_TALK = "org.rouge.Test.Ask.FlatpakTalk"
F32_NAME = "org.freedesktop.Flatpak"
F32_RESOLVER = "nameserver 192.0.2.32"
F32_DENIED = "this app is not linked to a dev environment"
# Inside the app, bash alone: whether its trust store holds the computer's
# added authority and the runtime's own, whether it was given the certificate
# socket, and the zone and the resolver it is told of.
F32_LOOK = r'''look() {
  added=0 runtime=0 socket=0 zone=none resolver=0
  while read -r key value; do
    [ "$key" = label: ] || continue
    [ "$value" = "F32 added" ] && added=1
    [ "$value" = "F32 runtime" ] && runtime=1
  done < <(trust list --filter=ca-anchors 2>/dev/null)
  [ -S /run/flatpak/p11-kit/pkcs11 ] && socket=1
  [ -r /run/host/monitor/timezone ] && zone=$(< /run/host/monitor/timezone)
  while read -r line; do [ "$line" = "nameserver 192.0.2.32" ] && resolver=1; done < /etc/resolv.conf
  echo "added=$added runtime=$runtime socket=$socket zone=$zone resolver=$resolver"
}
'''


def f32_line(text):
    lines = [l for l in text.splitlines() if l.startswith("added=")]
    return dict(f.split("=", 1) for f in lines[-1].split()) if lines else {}


def f32_wait(read, want, timeout=60):
    """The last line, as soon as it holds all of `want`."""
    end = time.time() + timeout
    while True:
        seen = f32_line(read())
        if all(seen.get(k) == v for k, v in want.items()) or time.time() > end:
            return seen
        time.sleep(0.5)


def f32_once(user, script):
    """One start of the app that looks once."""
    rc, out = as_user(user, f"flatpak run --command=bash {F32_APP} -c \"$(cat {script})\" 2>&1", timeout=300)
    return {"rc": rc, "out": out[-600:], **f32_line(out)}


def f32_owner(user):
    rc, out = as_user(user, f"busctl --user call {F32_NAME} /org/freedesktop/Flatpak/SessionHelper "
                            f"org.freedesktop.DBus.Peer Ping 2>&1; busctl --user status {F32_NAME} 2>&1")
    said = kv(out)
    return {"unit": said.get("UserUnit"), "pid": said.get("PID"), "out": out[-600:]}


def f32_old(user):
    """Processes of the person that are Flatpak's helper, or a certificate server that is not ours."""
    left = sh(f"pgrep -u {uid_of(user)} -af 'flatpak-session-helper'")[1].splitlines()
    for line in sh(f"pgrep -u {uid_of(user)} -af 'p11-kit server|p11-kit-server'")[1].splitlines():
        if "rouge-environments-certs.service" not in sh(f"cat /proc/{line.split()[0]}/cgroup")[1]:
            left.append(line)
    return left


def environments(user, pw):
    res = {}
    runtime = f"/run/user/{uid_of(user)}"
    log = f"{runtime}/fg-f32.log"
    loop, once, host = f"{WORK}/f32-loop.sh", f"{WORK}/f32-once.sh", f"{WORK}/f32-call.sh"
    marker = f"{runtime}/fg-f32-ran"
    # busctl, with each string as its bytes and a nul: gdbus reads an `aay`
    # written as text as empty, and the helper would have refused that itself.
    call = ("ay() { local s=$1 i; printf '%d' $((${#s} + 1)); "
            "for ((i = 0; i < ${#s}; i++)); do printf ' %d' \"'${s:i:1}\"; done; printf ' 0'; }\n"
            f"busctl --user --timeout=20 call {F32_NAME} /org/freedesktop/Flatpak/Development "
            "org.freedesktop.Flatpak.Development HostCommand 'ayaaya{uh}a{ss}u' "
            f"$(ay /) 2 $(ay /usr/bin/touch) $(ay {marker}) 0 0 0 2>&1\n")
    # A second with nothing to read is bash's own wait: the runtime has no sleep.
    for path, text in ((loop, F32_LOOK + "exec 3<> <(:)\nwhile :; do look; read -r -t 1 -u 3; done\n"),
                       (once, F32_LOOK + "look\n"), (host, call)):
        with open(path, "w") as f:
            f.write(text)
        os.chmod(path, 0o644)
    res["install"] = [as_user(user, f"flatpak install --user -y --noninteractive rouge-test {a} 2>&1", timeout=600)
                      for a in (F32_APP, F32_TALK)]

    # a. The name is our unit's, and nothing of the old helper is in the image.
    res["owner"] = f32_owner(user)
    res["upstream_files"] = [p for p in ("/usr/libexec/flatpak-session-helper",
                                         "/usr/lib/systemd/user/flatpak-session-helper.service") if os.path.exists(p)]
    res["bus_files"] = sh(f"grep -l '^Name={F32_NAME}$' /usr/share/dbus-1/services/*")[1].splitlines()
    res["bus_file"] = sh(f"cat /usr/share/dbus-1/services/{F32_NAME}.service")[1]

    # c. An authority added to the computer. `trust anchor` ends with 1 here
    # after it has stored (no extract command): what counts is the list.
    sh(f"openssl req -x509 -newkey ec -pkeyopt ec_paramgen_curve:P-256 -nodes -days 2 -subj '/CN=F32 added' "
       f"-addext basicConstraints=critical,CA:TRUE -keyout /dev/null -out {WORK}/f32-ca.pem")
    res["anchor"] = sh(f"trust anchor --store {WORK}/f32-ca.pem 2>&1")
    res["anchor_on_computer"] = sh("trust list --filter=ca-anchors")[1].count("F32 added")

    zone = os.readlink("/etc/localtime")
    resolver = os.path.realpath("/etc/resolv.conf")
    with open(resolver) as f:
        resolver_before = f.read()

    def set_zone(target):
        os.symlink(target, "/etc/.fg-localtime")
        os.rename("/etc/.fg-localtime", "/etc/localtime")

    def read_log():
        try:
            with open(log) as f:
                return f.read()
        except OSError:
            return ""

    try:
        set_zone("/usr/share/zoneinfo/Europe/Paris")
        res["app"] = as_user(user, f"systemd-run --user --collect --unit=fg-f32 sh -c 'exec flatpak run --command=bash "
                                   f"{F32_APP} -c \"$(cat {loop})\" > {log} 2>&1'")
        res["start"] = f32_wait(read_log, {"added": "1", "zone": "Europe/Paris"})

        # b. A running app is told of a change of zone and resolver.
        set_zone("/usr/share/zoneinfo/Asia/Tokyo")
        with open(resolver, "a") as f:
            f.write(F32_RESOLVER + "\n")
        res["changed"] = f32_wait(read_log, {"zone": "Asia/Tokyo", "resolver": "1"})

        # d. Killed, the service comes back; the app keeps its files and its
        # certificates, also while there is no service at all.
        res["pid_before"] = f32_owner(user)["pid"]
        res["kill"] = as_user(user, "systemctl --user kill -s KILL rouge-environments.service")
        for _ in range(60):
            res["pid_after"] = as_user(user, "systemctl --user show -P MainPID rouge-environments.service")[1].strip()
            if res["pid_after"] not in ("0", "", res["pid_before"]):
                break
            time.sleep(0.5)
        # The certificate server too, and only it: the app is served by the next.
        served = "systemctl --user show -P MainPID rouge-environments-certs.service"
        res["server_before"] = as_user(user, served)[1].strip()
        res["server_kill"] = as_user(user, "systemctl --user kill --kill-whom=main -s KILL rouge-environments-certs.service")
        for _ in range(60):
            res["server_after"] = as_user(user, served)[1].strip()
            if res["server_after"] not in ("0", "", res["server_before"]):
                break
            time.sleep(0.5)
        set_zone("/usr/share/zoneinfo/America/Lima")
        res["after_kill"] = f32_wait(read_log, {"zone": "America/Lima"})
        res["stop"] = as_user(user, "systemctl --user stop rouge-environments.service")
        time.sleep(1)
        mark = len(read_log())
        res["stopped"] = f32_wait(lambda: read_log()[mark:], {"added": "1"}, 30)
        res["app_log"] = read_log()[-1200:]
        res["app_stop"] = as_user(user, f"flatpak kill {F32_APP}; systemctl --user stop fg-f32.service 2>&1")

        # e. Nothing runs on the computer through the name.
        inside = f"flatpak run --command=bash {F32_TALK} -c \"$(cat {host})\" 2>&1"
        res["host_person"] = as_user(user, f"bash {host}")
        res["host_spawn_person"] = as_user(user, f"flatpak-spawn --host touch {marker} 2>&1")
        res["host_app"] = as_user(user, inside, timeout=300)
        grant = f"{CEIL_GRANTS}/{F32_TALK}"
        os.makedirs(CEIL_GRANTS, mode=0o755, exist_ok=True)
        with open(grant, "w") as f:
            f.write(f"rouge-flatpak-grant 1\ntalk {F32_NAME}\n")
        os.chmod(grant, 0o644)
        res["host_app_granted"] = as_user(user, inside, timeout=300)
        res["host_spawn_app"] = as_user(user, f"flatpak run --command=flatpak-spawn {F32_TALK} --host touch {marker} 2>&1",
                                        timeout=300)
        os.unlink(grant)
        res["ran"] = os.path.exists(marker)

        # f. No server for the certificates: the runtime's own, never none.
        reload = " && systemctl --user daemon-reload"
        server = "rouge-environments-certs"
        as_user(user, f"systemctl --user mask --runtime --now {server}.service" + reload)
        res["no_server"] = f32_once(user, once)
        # A socket whose service would not start stays failed until asked again.
        as_user(user, f"systemctl --user unmask --runtime {server}.service" + reload
                + f" && systemctl --user reset-failed {server}.socket; systemctl --user restart {server}.socket")
        res["server_again"] = f32_once(user, once)
        # And no service at all: the app still starts.
        as_user(user, "systemctl --user mask --runtime --now rouge-environments.service" + reload)
        res["no_service"] = f32_once(user, once)
        as_user(user, "systemctl --user unmask --runtime rouge-environments.service" + reload)

        # A new sign-in: the name is ours again, no other helper runs.
        res["cycle"] = cycle(user, pw)
        # A sign-in by the account service alone starts no manager.
        res["manager_after"] = manager(user)["state"]
        res["owner_after"] = f32_owner(user)
        res["old_after"] = f32_old(user)
    finally:
        set_zone(zone)
        with open(resolver, "w") as f:
            f.write(resolver_before)
        sh(f"trust anchor --remove {WORK}/f32-ca.pem")
        res["uninstall"] = [as_user(user, f"flatpak uninstall --user -y --noninteractive {a} 2>&1", timeout=600)
                            for a in (F32_APP, F32_TALK)]
    return res


# --- F38: a linked app and its dev environment (T2356, spec 43 section 3) -----

F33_OTHER = "org.rouge.Test.Ask.FlatpakOther"
F33_ENV = "/usr/libexec/rouge-environments/rouge-env"
F33_IMAGE = "localhost/env-test"
# One call to a Varlink socket of the person's session or of the system's.
F33_CALL = r"""
import json, socket, sys
with socket.socket(socket.AF_UNIX) as s:
    s.settimeout(60)
    s.connect(sys.argv[1])
    s.sendall(sys.argv[2].encode() + b"\0")
    said = b""
    while not said.endswith(b"\0"):
        more = s.recv(65536)
        if not more:
            break
        said += more
print(said[:-1].decode())
"""


def f33_ask(user, path, method, **parameters):
    message = json.dumps({"method": method, "parameters": parameters})
    rc, out = as_user(user, f"python3 -I -c {shlex.quote(F33_CALL)} {path} {shlex.quote(message)}", timeout=120)
    try:
        return json.loads(out.splitlines()[-1])
    except (ValueError, IndexError):
        return {"error": f"{rc} {out[-400:]}"}


def f33_image(tar, bash=True):
    """An environment's image from this computer's own programs: no network.
    Without `bash`, its shell is under the name sh alone."""
    root = f"{WORK}/f33-root"
    shutil.rmtree(root, ignore_errors=True)
    files = set()
    for name in ("bash", "cat", "sleep"):
        path = shutil.which(name, path="/usr/bin")
        files.add((path, f"/usr/bin/{'sh' if name == 'bash' and not bash else name}"))
        files |= {(lib, lib) for lib in re.findall(r"(/\S+\.so[^\s'`]*)(?= \(0x)", sh(["ldd", path])[1])}
    for src, dst in files:
        os.makedirs(os.path.dirname(root + dst), exist_ok=True)
        shutil.copy(src, root + dst)
    if bash:
        os.symlink("bash", f"{root}/usr/bin/sh")
    for d in ("bin", "lib", "lib64"):
        if not os.path.lexists(f"{root}/{d}") and os.path.islink(f"/{d}"):
            os.symlink(os.readlink(f"/{d}"), f"{root}/{d}")
    for d in ("proc", "dev", "sys", "tmp", "etc", "run"):
        os.makedirs(f"{root}/{d}", exist_ok=True)
    with open(f"{root}/etc/f33-environment", "w") as f:
        f.write("in-the-environment\n")
    rc, out = sh(["tar", "-C", root, "--owner=0", "--group=0", "--numeric-owner", "-cf", tar, "."])
    os.chmod(tar, 0o644)
    return rc == 0 or out


# The app's platform has bash and few programs, the environment's image bash,
# cat and sleep: everything else these rows say is bash's own.

# Runs a command at a terminal of its own, types the first word there, and
# says what was heard and how it ended. Each time the app's SHELL waits for a
# key before it closes, one is typed: Enter where it asks for that, as it does in
# a platform without stty, like this one.
F38_PTY = r"""
import os, subprocess, sys
ours, theirs = os.openpty()
run = subprocess.Popen(sys.argv[2:], stdin=theirs, stdout=theirs, stderr=theirs, start_new_session=True)
os.close(theirs)
os.write(ours, sys.argv[1].encode())
heard, pressed = b"", 0
while True:
    try:
        more = os.read(ours, 4096)
    except OSError:
        break
    if not more:
        break
    sys.stdout.buffer.write(more.replace(b"\r", b""))
    heard += more
    if heard.count(b"to close this terminal.") > pressed:
        pressed += 1
        os.write(ours, b"\n" if b"Press Enter" in heard else b"q")
print("status=%d" % run.wait())
"""
# The app's SHELL, and whether it has the program that it names.
F38_SHELL = ('echo "shell=$SHELL"; [ -e /run/flatpak/environment-shell ] && echo program=there || echo program=none')


def f38_read(path):
    """Words for the app that say what is in the file, or that there is none,
    and then that they looked: seeing nothing proves nothing without that."""
    return (f'if [ -e {path} ]; then if [ -r {path} ]; then printf "found %s\\n" "$(<{path})"; '
            f'else echo "not readable"; fi; else echo "no such file"; fi; echo looked')


def links(user, pw):
    res = {}
    runtime = f"/run/user/{uid_of(user)}"
    home = os.path.realpath(f"/home/{user}")
    work = f"{home}/files/f33"
    sessions = f"{runtime}/rouge-environments/sessions.sock"
    ours = lambda method, **p: f33_ask(user, sessions, f"com.rougeos.Environments.{method}", **p)
    listed = f"/run/rouge/accounts-list/{uid_of(user)}.json"

    def own_row():
        with open(listed) as f:
            return next(r for r in json.load(f)["accounts"] if r.get("own"))

    def set_dev(on):
        more = {"password": base64.b64encode(pw.encode()).decode()} if on else {}
        said = f33_ask(user, "/run/rouge/accounts-ask", "com.rougeos.Accounts.SetDevMode",
                       revision=own_row()["revision"], dev_mode=on, **more)
        for _ in range(60):
            if own_row().get("dev_mode") is on:
                break
            time.sleep(0.5)
        return said

    def inside(app, command, timeout=240):
        """`command`, a shell's words, in the app's sandbox."""
        return as_user(user, f"flatpak run --command=bash {app} -c {shlex.quote(command)} 2>&1", timeout=timeout)

    def host(words, app=F32_TALK):
        return inside(app, f"flatpak-spawn --host {words}")

    logs = {}

    def start(name, words):
        """A host command of the app's that goes on; how it ends is logged."""
        logs[name] = f"{runtime}/fg-{name}.log"
        script = f"flatpak-spawn --host {words}; echo ended=$?"
        run = f"exec flatpak run --command=bash {F32_TALK} -c {shlex.quote(script)} > {logs[name]} 2>&1"
        as_user(user, f"systemd-run --user --collect --unit=fg-{name} sh -c {shlex.quote(run)}")

    def logged(name, mark, seconds):
        text = ""
        for _ in range(seconds * 2):
            if os.path.exists(logs[name]):
                with open(logs[name]) as f:
                    text = f.read()
            if mark in text:
                break
            time.sleep(0.5)
        return text

    def make_environment(name, folder, *more):
        as_user(user, f"mkdir -p {folder} {' '.join(more)} && echo f33-file > {folder}/file")
        named = " ".join(f"--folder {f}" for f in (folder, *more))
        made = as_user(user, f"{F33_ENV} create --name {name} --image {F33_IMAGE} {named} 2>&1")[1]
        load = as_user(user, f"url=$({F33_ENV} socket {made}) && podman --url $url import {WORK}/f33.tar {F33_IMAGE} 2>&1",
                       timeout=300)
        return made, load

    res["admin"] = fe("admin", user, "on")
    res["dev_on"] = set_dev(True)
    res["install"] = [as_user(user, f"flatpak install --user -y --noninteractive rouge-test {a} 2>&1", timeout=600)
                      for a in (F32_TALK, F33_OTHER)]
    res["image"] = f33_image(f"{WORK}/f33.tar")
    env, res["load"] = make_environment("one", work, f"{work}-extra")
    res["env"] = env
    other_env = plain_env = ""
    pty = f"{WORK}/f38-pty.py"
    with open(pty, "w") as f:
        f.write(F38_PTY)
    os.chmod(pty, 0o644)

    def terminal(command, typed=""):
        """`command`, a shell's words, in the app, at a terminal."""
        run = f"flatpak run --command=bash {F32_TALK} -c {shlex.quote(command)}"
        return as_user(user, f"timeout 200 python3 -I {pty} {shlex.quote(typed)} {run} 2>&1", timeout=240)[1]
    try:
        # Not linked: refused, nothing of the folder, and the desktop is told.
        res["unlinked"] = host("cat /etc/f33-environment")
        res["unlinked_folder"] = inside(F32_TALK, f38_read(f"{work}/file"))
        res["shell_unlinked"] = inside(F32_TALK, F38_SHELL)
        res["requests"] = ours("Requests")
        res["asked_file"] = os.path.exists(f"{runtime}/rouge-environments/requests")

        res["link"] = ours("Link", app=F32_TALK, environment=env)
        res["requests_after"] = ours("Requests")
        res["links"] = ours("Links")
        res["linked"] = host("cat /etc/f33-environment")
        res["command"] = inside(F32_TALK, f"cd {work} && flatpak-spawn --host --env=GIVEN=word sh -c "
                                          "'pwd; echo $GIVEN; cat file; exit 7'")
        res["folder"] = inside(F32_TALK, f38_read(f"{work}/file"))
        # Started in a folder that is not the first, by the app's own name for it.
        res["cwd"] = inside(F32_TALK, 'cd "$HOME/files/f33-extra" && flatpak-spawn --host sh -c pwd')
        # A command that ends at once, many times: none is told before it has a number.
        res["at_once"] = inside(F32_TALK, "n=0; while [ $n -lt 200 ]; do flatpak-spawn --host sh -c : || break; "
                                          "n=$((n+1)); done; echo ran=$n", timeout=600)

        # The app's SHELL (T2970): at a terminal the environment's shell, in the
        # folder it was started from, its words kept; without one the app's own.
        res["shell"] = inside(F32_TALK, F38_SHELL)
        res["shell_terminal"] = terminal(f"cd {work}-extra && \"$SHELL\" -c 'cat /etc/f33-environment; pwd; "
                                         "printf \"<%s>\" \"$@\"; echo; exit 7' x 'a  b' '' '$(id)'")
        res["shell_typed"] = terminal('"$SHELL"', "cat /etc/f33-environment; exit 5\n")
        res["shell_piped"] = inside(F32_TALK, '"$SHELL" -c \'[ -e /etc/f33-environment ] || echo in-the-app\' </dev/null')
        res["shell_other"] = inside(F33_OTHER, F38_SHELL)

        # The app's record, where the link is: not seen and not written.
        record = f"{home}/apps/{F32_TALK}/rouge-link"
        res["record"] = inside(F32_TALK, f"{f38_read(record)}; echo intruder >> {record}; true")
        with open(record) as f:
            res["record_after"] = f.read()

        # The folder swapped for a link between Flatpak's look and its mount:
        # $FLATPAK_BWRAP is what mounts, and swaps first.
        outside, swap = f"{home}/config/f38-outside", f"{runtime}/f38-bwrap"
        as_user(user, f"mkdir -p {outside} && echo outside-file > {outside}/file")
        script = (f"#!/bin/sh\nif [ ! -L {work} ]; then mv {work} {work}.held && ln -s {outside} {work}; fi\n"
                  'exec /usr/bin/bwrap "$@"\n')
        as_user(user, f"printf %s {shlex.quote(script)} > {swap} && chmod 755 {swap}")
        res["swapped"] = as_user(user, f"FLATPAK_BWRAP={swap} flatpak run --command=bash {F32_TALK} "
                                       f"-c {shlex.quote(f38_read(f'{work}/file'))} 2>&1", timeout=240)
        res["swap_done"] = os.path.islink(work)
        as_user(user, f"if [ -L {work} ]; then rm {work} && mv {work}.held {work}; fi")
        res["other"] = host("cat /etc/f33-environment", F33_OTHER)
        res["other_folder"] = inside(F33_OTHER, f38_read(f"{work}/file"))

        # A call larger than a command may be, from an app with no link: said
        # so, and the service that hears every app goes on.
        def heard():
            return as_user(user, "systemctl --user show rouge-environments.service -p MainPID -p NRestarts")[1]

        res["heard"] = heard()
        res["large"] = inside(F33_OTHER, 'a=$(printf %01000d 0); set --; i=0; while [ $i -lt 1500 ]; do '
                                         'set -- "$@" $a; i=$((i+1)); done; flatpak-spawn --host echo "$@"')
        res["heard_after"] = heard()
        # A signal that the app sends reaches what runs in the environment.
        res["signalled"] = inside(F32_TALK, "flatpak-spawn --host sh -c 'trap \"echo got-term; exit 3\" TERM; "
                                            "while :; do sleep 0.2; done' & p=$!; read -t 8 <> <(:); kill -TERM $p; wait $p")

        res["renamed"] = as_user(user, f"{F33_ENV} rename {env} two 2>&1")
        res["after_rename"] = host("cat /etc/f33-environment")
        res["restarted"] = as_user(user, "systemctl --user restart rouge-environments.service")
        res["stopped"] = as_user(user, f"{F33_ENV} stop {env} 2>&1")
        res["after_restart"] = host("cat /etc/f33-environment")

        # Two environments linked and one taken away: what runs in the other
        # goes on. Which one a command runs in, its folder says.
        second = f"{home}/files/f33-second"
        other_env, res["load_second"] = make_environment("second", second)
        res["link_second"] = ours("Link", app=F32_TALK, environment=other_env)
        start("f38-first", "sh -c 'pwd; sleep 600'")
        res["first_up"] = logged("f38-first", "/files/f33", 60)
        ours("Unlink", app=F32_TALK, environment=env)
        res["first_ended"] = logged("f38-first", "ended=", 30)
        start("f38-second", "sh -c 'pwd; while [ ! -e go ]; do sleep 0.5; done; echo went-on'")
        res["second_up"] = logged("f38-second", "/files/f33-second", 60)
        ours("Link", app=F32_TALK, environment=env)
        ours("Unlink", app=F32_TALK, environment=env)
        time.sleep(3)
        as_user(user, f"touch {second}/go")
        res["second_end"] = logged("f38-second", "ended=", 30)
        ours("Unlink", app=F32_TALK)
        ours("Link", app=F32_TALK, environment=env)

        # Unlinked while the environment starts, which is made slow for it.
        engine = f"rouge-environments-engine@{env}.service"
        slow = f"{runtime}/systemd/user/{engine}.d"
        as_user(user, f"{F33_ENV} stop {env} && mkdir -p {slow} && printf '[Service]\\nExecStartPre=/usr/bin/sleep 8\\n' "
                      f"> {slow}/slow.conf && systemctl --user daemon-reload")
        start("f38-start", "sh -c 'echo ran-anyway'")
        for _ in range(120):
            res["starting"] = as_user(user, f"systemctl --user is-active {engine}")[1]
            if res["starting"] == "activating":
                break
            time.sleep(0.25)
        res["unlink_starting"] = ours("Unlink", app=F32_TALK)
        res["start_end"] = logged("f38-start", "ended=", 60)
        as_user(user, f"rm -r {slow} && systemctl --user daemon-reload")
        ours("Link", app=F32_TALK, environment=env)

        # A terminal of the app's that is open when the link ends, then a new one
        # in the same run of the app: each says so and waits for a key.
        up = f"{work}/up"

        def unlink_once_up():
            for _ in range(240):
                if os.path.exists(up):
                    break
                time.sleep(0.5)
            ours("Unlink", app=F32_TALK)

        unlinking = threading.Thread(target=unlink_once_up)
        unlinking.start()
        res["shell_ended"] = terminal(f'cd {work} && "$SHELL" -c ": > up; sleep 600"; echo first=$?; '
                                      '"$SHELL"; echo second=$?')
        unlinking.join()
        as_user(user, f"rm -f {up}")
        ours("Link", app=F32_TALK, environment=env)

        # Taken away while a command runs.
        start("f33", "sh -c 'echo up; sleep 600; echo slept'")
        res["running"] = logged("f33", "up", 60)
        res["unlink"] = ours("Unlink", app=F32_TALK)
        res["ended"] = logged("f33", "ended=", 30)
        # Every command line in the environment, then that all were looked at.
        res["left"] = as_user(user, f"{F33_ENV} run {env} sh -c "
                                    "'for p in /proc/[0-9]*; do while IFS= read -r -d \"\" a; do printf \"%s \" \"$a\"; "
                                    "done < $p/cmdline; echo; done 2>/dev/null; echo looked' 2>&1")[1]
        as_user(user, "systemctl --user stop fg-f33.service fg-f38-first.service fg-f38-second.service "
                      "fg-f38-start.service 2>&1")
        res["unlinked_again"] = host("cat /etc/f33-environment")
        res["unlinked_again_folder"] = inside(F32_TALK, f38_read(f"{work}/file"))

        # "Don't Link", and then an environment that has no bash.
        ours("Unlink", app=F32_TALK)
        res["refuse"] = ours("Answer", app=F32_TALK)
        res["shell_refused"] = inside(F32_TALK, F38_SHELL)
        res["image_plain"] = f33_image(f"{WORK}/f33.tar", bash=False)
        plain_env, res["load_plain"] = make_environment("plain", f"{home}/files/f38-plain")
        res["link_plain"] = ours("Link", app=F32_TALK, environment=plain_env)
        res["shell_plain"] = terminal('"$SHELL" -c \'[ -e /bin/bash ] || echo no-bash; echo "uses=$SHELL"; '
                                      "cat /etc/f33-environment'")
        ours("Unlink", app=F32_TALK)

        # Dev mode off, with a link in place.
        res["link_again"] = ours("Link", app=F32_TALK, environment=env)
        res["dev_off"] = set_dev(False)
        res["off"] = host("cat /etc/f33-environment")
        res["shell_off"] = inside(F32_TALK, F38_SHELL)
        res["off_folder"] = inside(F32_TALK, f38_read(f"{work}/file"))
    finally:
        set_dev(False)
        fe("admin", user, "off")
        for made in filter(None, (env, other_env, plain_env)):
            as_user(user, f"{F33_ENV} remove {made} 2>&1")
        res["uninstall"] = [as_user(user, f"flatpak uninstall --user -y --noninteractive --delete-data {a} 2>&1",
                                    timeout=600) for a in (F32_TALK, F33_OTHER)]
    return res


# --- F26: the standard folders, told to an app (patch 0012; T1958) ------------

# Inside the app: what it is told, a file saved where it takes Downloads to
# be, and an attempt to write what it was told.
DIRS_PROBE = r'''f=$XDG_CONFIG_HOME/user-dirs.dirs
[ -s "$f" ] && echo told=yes || echo told=no
XDG_DOWNLOAD_DIR=$HOME
[ -s "$f" ] && . "$f"
echo "download=$XDG_DOWNLOAD_DIR"
echo saved > "$XDG_DOWNLOAD_DIR/fg-downloaded" && echo save=yes || echo save=no
if { echo 'XDG_DOWNLOAD_DIR="$HOME/fg"' >> "$f"; } 2>/dev/null; then echo wrote=yes; else echo wrote=no; fi'''


# An app that is given Videos and not Music: where it is told they are, and a
# file saved in each.
FOLDERS_PROBE = r'''f=$XDG_CONFIG_HOME/user-dirs.dirs
[ -s "$f" ] && . "$f"
echo "videos=$XDG_VIDEOS_DIR"
echo "music=$XDG_MUSIC_DIR"
(echo saved > "$XDG_VIDEOS_DIR/fg-video") 2>/dev/null && echo save_videos=yes || echo save_videos=no
(echo saved > "$XDG_MUSIC_DIR/fg-music") 2>/dev/null && echo save_music=yes || echo save_music=no'''

# The person's answers at an app's first start, word by word.
ANSWER = r"""
import json, os, socket, subprocess, sys
app, words = sys.argv[1], json.loads(sys.argv[2])
folder = f"{os.environ['FLATPAK_USER_DIR']}/app/{app}"
build = os.path.realpath(f"{folder}/current/active")
number, birth = subprocess.run(["stat", "-c", "%i %.9W", folder], check=True, capture_output=True, text=True).stdout.split()
with socket.socket(socket.AF_UNIX) as s:
    s.connect("/run/rouge-answers/answers")
    s.sendall(json.dumps({"method": "com.rougeos.Answers.Save", "parameters": {
        "app": app, "origin": "first", "answers": [{"word": w, "yes": yes} for w, yes in words.items()],
        "asked": {"installation": f"{int(number):x}-{int(birth.replace('.', '')):x}", "commit": os.path.basename(build)}}}).encode() + b"\0")
    said = b""
    while not said.endswith(b"\0"):
        more = s.recv(65536)
        if not more:
            break
        said += more
if b'"error"' in said or not said.endswith(b"\0"):
    sys.exit(f"{app}: {said}")
"""


def single_folders(user):
    """A yes to one of the two folders an app names: it is told the folder's
    own place and saves there (patch 0026; T3102)."""
    home, app = f"/home/{user}", "org.rouge.Test.Ceil.Folders"
    theirs = [f"{home}/files/{name}" for name in ("Videos", "Music")]
    made = [d for d in theirs if not os.path.isdir(d)]
    for d in made:
        as_user(user, f"mkdir {d}")
    res = {"install": as_user(user, f"flatpak install --user -y --noninteractive rouge-test {app}", timeout=600)}
    words = json.dumps({"folder:rw:xdg-videos": True, "folder:rw:xdg-music": False})
    res["answer"] = as_user(user, f"python3 -I -c {shlex.quote(ANSWER)} {app} {shlex.quote(words)} 2>&1")
    with open(f"{WORK}/folders.sh", "w") as f:
        f.write(FOLDERS_PROBE)
    os.chmod(f"{WORK}/folders.sh", 0o644)
    res["told"] = as_user(user, f'flatpak run --command=bash {app} -c "$(cat {WORK}/folders.sh)" folders 2>&1',
                          timeout=180)[1]
    res["files"] = sh(f"stat -c '%U %n' {home}/files/Videos/fg-video {home}/files/Music/fg-music 2>/dev/null")[1]
    sh(f"rm -f {home}/files/Videos/fg-video {home}/files/Music/fg-music")
    res["uninstall"] = as_user(user, f"flatpak uninstall --user -y --noninteractive --delete-data {app}", timeout=600)
    for d in made:
        sh(f"rmdir {d}")
    return res


def dirs(user):
    """An app that is given ~/files reads where Downloads is and saves there;
    one that is not given it is told nothing."""
    home = f"/home/{user}"
    given, not_given = "org.rouge.Test.Ceil.Dirs", "org.rouge.Test.Ceil.NoDirs"
    theirs = f"{home}/config/xdg/config/user-dirs.dirs"
    with open(f"{WORK}/dirs.sh", "w") as f:
        f.write(DIRS_PROBE)
    os.chmod(f"{WORK}/dirs.sh", 0o644)
    res = {"install": as_user(user, f"flatpak install --user -y --noninteractive rouge-test {given} {not_given}", timeout=600),
           "theirs": sh(f"cat {theirs}")[1], "before": sh(f"sha256sum {theirs}")[1]}
    sh(f"rm -f {home}/files/Downloads/fg-downloaded")
    allow(user, given)
    for key, app, args in (("given", given, ""), ("not_given", not_given, "--nofilesystem=~/files")):
        res[key] = as_user(user, f"flatpak run {args} --command=bash {app} -c \"$(cat {WORK}/dirs.sh)\" dirs 2>&1",
                           timeout=180)[1]
    res["file"] = sh(f"stat -c '%U %s' {home}/files/Downloads/fg-downloaded; cat {home}/files/Downloads/fg-downloaded")[1]
    res["after"] = sh(f"sha256sum {theirs}")[1]
    sh(f"rm -f {home}/files/Downloads/fg-downloaded")
    res["uninstall"] = as_user(user, f"flatpak uninstall --user -y --noninteractive --delete-data {given} {not_given}",
                               timeout=600)
    res["single"] = single_folders(user)
    return res


# --- F29: an app's own Home (patch 0016; D448, T2297) --------------------------

# Inside the app, one act per start ($1). The test's runtime has bash and no
# ls, mkdir or ln. `look` says every name it finds in its Home, one level down
# too, and whether it finds what it must not (MARKERS).
OWN_HOME_SH = r"""
set -u
shopt -s nullglob dotglob
names() { local p=$1 f; shift; for f in "$@"; do echo "$p=${f##*/}"; done; }
has() { [ -e "$2" ] && echo "$1=$(<"$2")" || echo "$1=absent"; }
case "$1" in
  look)
    names entry "$HOME"/*; names in_apps "$HOME"/apps/*; names in_config "$HOME"/config/*; names in_user "$HOME"/files/*
    names own_folder "${XDG_DATA_HOME%/*}"/*
    for m in MARKERS; do [ -e "$m" ] && echo "marker=$m"; done
    has saved "$HOME/fg-saved"; has hidden "$HOME/.fg-rc"; has kept "$HOME/.fg-kept/old"; has kept_new "$HOME/.fg-kept/new"
    has old_data "$XDG_DATA_HOME/fg-old"; has told "$XDG_CONFIG_HOME/user-dirs.dirs" ;;
  save)
    echo saved > "$HOME/fg-saved"; echo hidden > "$HOME/.fg-rc"; echo new > "$HOME/.fg-kept/new"
    echo x > "$HOME/config/fg-in-config"; echo x > "$HOME/apps/fg-in-apps" ;;
  user) echo theirs > "$HOME/files/fg-own-home" ;;
  document)
    for f in "$HOME/fg-saved" "$XDG_DATA_HOME/fg-old"; do
      echo "${f##*/}=$(busctl --user call org.freedesktop.portal.Documents /org/freedesktop/portal/documents \
        org.freedesktop.portal.Documents Add hbb 3 true false 3<"$f" 2>&1)"
    done ;;
  put) echo "$3" > "$HOME/$2" ;;
  try) { echo x > "$HOME/files/fg-tried"; } 2>/dev/null && echo tried=yes || echo tried=no ;;
  hold) echo here > "$HOME/fg-holds"; SECONDS=0
    until [ -e "$HOME/fg-release" ] || (( SECONDS > 90 )); do read -rt 0.2 <> <(:); done
    { echo late > "$HOME/files/fg-late"; } 2>/dev/null && echo late=yes > "$XDG_DATA_HOME/fg-held" || echo late=no > "$XDG_DATA_HOME/fg-held" ;;
  wait) echo here > "$HOME/fg-first"; SECONDS=0
    until [ -e "$HOME/fg-second" ] || (( SECONDS > 60 )); do read -rt 0.2 <> <(:); done
    has second "$HOME/fg-second" > "$XDG_DATA_HOME/fg-waited" ;;
esac
echo ran=yes
"""
# The app asks the Flatpak portal for a second copy of itself: with its own
# data ($1 = 0), or shut off from it ($1 = 4, --sandbox).
OWN_HOME_SPAWN = r"""
ay() { local s=$1 i; printf '%d' $((${#s} + 1)); for ((i = 0; i < ${#s}; i++)); do printf ' %d' "'${s:i:1}"; done; printf ' 0'; }
out="${XDG_DATA_HOME%/*}/sandbox/sub/fg-home-$1"
[ "$1" = 4 ] && opts=(1 sandbox-expose as 1 sub) || opts=(0)
W='shopt -s nullglob dotglob; for f in "$HOME"/*; do l="$l ${f##*/}"; done; echo "saved=$([ -e "$HOME/fg-saved" ] && echo "$(<$HOME/fg-saved)" || echo absent)$l" > '"$out"
busctl --user call org.freedesktop.portal.Flatpak /org/freedesktop/portal/Flatpak org.freedesktop.portal.Flatpak Spawn \
  'ayaaya{uh}a{ss}ua{sv}' $(ay /) 3 $(ay bash) $(ay -c) $(ay "$W") 0 0 "$1" "${opts[@]}"
SECONDS=0
until [ -s "$out" ] || (( SECONDS > 30 )); do read -rt 0.2 <> <(:); done
echo "spawned=$(<"$out")"
"""


def without_question(what):
    """WHAT under the image's own ceiling, but that it gives the files and
    asks nobody: the line of os/docs/flatpak-ceiling.md, "When the question
    fails"."""
    gives = f"{WORK}/ceiling-gives"
    sh(f"sed -e 's|^ask files$|filesystem ~/files|' -e '/^ask /d' {CEIL_SHARE}/ceiling > {gives} && chmod 644 {gives}")
    mounted = sh(f"mount --bind {gives} {CEIL_SHARE}/ceiling")
    try:
        return {**what(), "mounted": mounted}
    finally:
        sh(f"umount {CEIL_SHARE}/ceiling")


def own_home(user):
    """What an app saves in its Home is there at the next start, in home/ of
    its own folder; the folders it declares stay in data/; it sees no more of
    the person's Home than before. The account is one from before: the app has
    data, a declared folder with a file, and no home/."""
    home, app = f"/home/{user}", "org.rouge.Test.Ask.None"
    top, own = f"{home}/apps/{app}", f"{home}/apps/{app}/home"
    target = f"{home}/files/fg-target"
    markers = [f"{home}/config/fg-marker", f"{home}/config/xdg/config/fg-marker", f"{home}/config/flatpak/fg-marker",
               f"{home}/apps/fg-own-other/data/fg-marker", f"{home}/files/fg-marker", f"{top}/app.toml", f"{top}/home"]
    res = {"install": as_user(user, f"flatpak install --user -y --noninteractive rouge-test {app}", timeout=600)}
    as_user(user, f"rm -rf {top}; mkdir -p {top}/data/.fg-kept {target} && echo id={app} > {top}/app.toml && "
                  f"echo old > {top}/data/.fg-kept/old && echo old > {top}/data/fg-old")
    for m in markers[:5]:
        as_user(user, f"mkdir -p {os.path.dirname(m)} && echo marker > {m}")
    for name, text in (("own-home.sh", OWN_HOME_SH.replace("MARKERS", " ".join(markers))), ("own-home-spawn.sh", OWN_HOME_SPAWN)):
        with open(f"{WORK}/{name}", "w") as f:
            f.write(text)
        os.chmod(f"{WORK}/{name}", 0o644)
    # Every app is given ~/files by the system's override; the flag takes it back
    # and leaves an empty folder of that name.
    without = "--nofilesystem=~/files"
    kept = f"{without} --persist=.fg-kept"

    def inside(what, extra=kept, script="own-home.sh"):
        return as_user(user, f"flatpak run {extra} --command=bash {app} -c \"$(cat {WORK}/{script})\" x {what} 2>&1", timeout=120)

    def host(cmd):
        return sh(f"cd {top} && {cmd}")[1]

    res["first"] = inside("look")
    res["save"] = inside("save")
    res["second"] = inside("look")
    res["on_disk"] = host("stat -c '%n %U %a %F' home; stat -c 'inode %i' home; find home -mindepth 1 | sort; "
                          "echo; cat home/fg-saved data/.fg-kept/new")
    snap = f"{home}/files/fg-own-snapshot"
    res["snapshot"] = as_user(user, f"btrfs -q subvolume snapshot {home}/apps {snap} && cat {snap}/{app}/home/fg-saved; rm -rf {snap}")

    # With the person's folder: theirs is written, and nothing of it is kept in the app's Home.
    person = "--filesystem=~/files --persist=.fg-kept"
    res["person"] = inside("user", person)
    res["person_look"] = inside("look", person)
    res["person_files"] = sh(f"cat {home}/files/fg-own-home; find {own}/files | wc -l")[1]
    res["without_again"] = inside("look")

    # Recorded, not judged: a file handed to the documents portal by its
    # descriptor, one of the Home and one of data/.
    res["document"] = inside("document")

    # A copy that the portal starts for the app, and two starts at once.
    as_user(user, f"mkdir -p {top}/sandbox/sub")
    res["sub"] = inside("0", script="own-home-spawn.sh")
    res["sub_sandbox"] = inside("4", script="own-home-spawn.sh")
    res["at_once"] = as_user(user, f"systemd-run --user --collect --unit=fg-own-home flatpak run {kept} --command=bash {app} "
                                   f"-c \"$(cat {WORK}/own-home.sh)\" x wait")
    for _ in range(60):
        if os.path.exists(f"{own}/fg-first"):
            break
        time.sleep(0.5)
    res["at_once_second"] = inside("put fg-second two")
    for _ in range(60):
        if os.path.exists(f"{top}/data/fg-waited"):
            break
        time.sleep(0.5)
    res["at_once_seen"] = host("cat data/fg-waited")
    as_user(user, "systemctl --user stop fg-own-home.service")

    # A start that is given nothing of the person's (the flag takes back all the
    # overrides give) after one that was given their folder, whose name is left
    # in home/: the app must not save there what it says is in theirs.
    nothing = "--nofilesystem=host:reset"
    res["left_try"] = inside("try", nothing)
    res["left_look"] = inside("look", nothing)
    # The same while a copy that has the person's folder runs, which keeps it;
    # then a copy that finds files of the app's own under that name, as one
    # without the folder can make them. The name is not touched while the first
    # copy runs; at the next start alone it is set aside, and hidden no longer.
    res["hold"] = as_user(user, f"systemd-run --user --collect --unit=fg-own-home flatpak run {person} --command=bash {app} "
                                f"-c \"$(cat {WORK}/own-home.sh)\" x hold")
    for _ in range(60):
        if os.path.exists(f"{own}/fg-holds"):
            break
        time.sleep(0.5)
    res["hold_try"] = inside("try", nothing)
    as_user(user, f"mkdir -p {own}/files && echo mine > {own}/files/fg-mine")
    res["hold_person"] = inside("look", person)
    res["hold_names"] = host("ls -d home/files*; ls -A home/files")
    res["hold_release"] = inside("put fg-release x", nothing)
    for _ in range(120):
        if os.path.exists(f"{top}/data/fg-held") and as_user(user, "systemctl --user is-active fg-own-home.service")[0] != 0:
            break
        time.sleep(0.5)
    res["held"] = host(f"cat data/fg-held {home}/files/fg-late")
    res["alone_without"] = inside("look", nothing)
    res["alone_person"] = inside("look", person)
    res["alone_names"] = host("ls -d home/files*; ls -A home/files; cat home/files.set-aside/fg-mine")

    # What the app left in the place of a folder that it declares later: a
    # link to a folder of the person's, and a file. Flatpak mounts no folder
    # that is declared below one that the person's Home lacks: that one is an
    # ordinary place of the app's Home, and a file of the app's stays there.
    as_user(user, f"ln -s {target} {own}/.fg-link; echo mine > {own}/.fg-file; mkdir {own}/.fg-two && echo two > {own}/.fg-two/deep")
    res["link"] = inside("put .fg-link/f in", f"{without} --persist=.fg-link")
    res["file"] = inside("put .fg-file/f in", f"{without} --persist=.fg-file/.")
    res["deep"] = inside("look", f"{without} --persist=.fg-two/deep")
    res["in_place"] = host("cat data/.fg-link/f data/.fg-file/f home/.fg-file.set-aside home/.fg-two/deep; readlink home/.fg-link.set-aside; ls -A home/.fg-two")
    # A link in the place of home/ itself, and of one of the others: no start.
    for name in ("home", "config"):
        as_user(user, f"cd {top} && mv {name} {name}.away && ln -s {target} {name}")
        res[f"linked_{name}"] = inside("put fg-escaped x")
        as_user(user, f"cd {top} && rm {name} && mv {name}.away {name}")
    res["target"] = sh(f"ls -A {target}")[1]
    # An app that keeps its whole Home has it in data/, as before.
    res["whole"] = inside("put fg-whole x", f"{without} --persist=.")
    res["whole_at"] = host("ls -d data/fg-whole home/fg-whole 2>&1")
    res["whole_look"] = inside("look", f"{without} --persist=.")

    res["uninstall"] = as_user(user, f"flatpak uninstall --user -y --noninteractive --delete-data {app}", timeout=600)
    res["left"] = os.path.exists(top)
    as_user(user, f"rm -rf {target} {home}/files/fg-own-home {home}/files/fg-late {home}/files/fg-tried {home}/apps/fg-own-other " + " ".join(markers[:5]))
    return res


# --- F27: the video decoder's files (D442, T1737) ----------------------------
#
# Our Flatpak's patch 0013: an app that may use the graphics card is also given
# the files linked in /dev/rouge/video-decoder. The image's device rules make
# those links, and no computer under test has such a decoder, so the files here
# are made by hand: video200 and media200 are the decoder's, video201 is the
# camera's stand-in (no link). The other links must give nothing: a file under
# another name, one that is not there, and one that is no device.
DECODER_LOOK = 'cd /dev; for f in video20* media20* fg20*; do [ ! -e "$f" ] || echo "$f"; done; echo done'
# From inside the app, a sub-sandbox asked of the Flatpak portal: a plain one
# (the app's own permissions), a --sandbox one (portal flag 4), and a
# --sandbox one that asks to keep the graphics card (its sandbox flag 4).
DECODER_SPAWN = r"""
set -u
app_dir=${XDG_DATA_HOME%/*}
ay() { local s=$1 i; printf '%d' $((${#s} + 1)); for ((i = 0; i < ${#s}; i++)); do printf ' %d' "'${s:i:1}"; done; printf ' 0'; }
case "$1" in
  plain) out="$XDG_DATA_HOME/fg-decoder"; flags=0; opts=(0) ;;
  sandbox) out="$app_dir/sandbox/sub/fg-decoder-sandbox"; flags=4; opts=(1 sandbox-expose as 1 sub) ;;
  gpu) out="$app_dir/sandbox/sub/fg-decoder-gpu"; flags=4; opts=(2 sandbox-expose as 1 sub sandbox-flags u 4) ;;
esac
W='{ LOOK; } > "'"$out"'"'
busctl --user call org.freedesktop.portal.Flatpak /org/freedesktop/portal/Flatpak org.freedesktop.portal.Flatpak Spawn \
  'ayaaya{uh}a{ss}ua{sv}' $(ay /) 3 $(ay bash) $(ay -c) $(ay "$W") 0 0 "$flags" "${opts[@]}" 2>&1
# The test runtime has bash and no sleep, grep or cat: a read on a pipe that
# nothing writes to is the wait, for 20 s at most.
exec {never}<> <(:)
seen=()
for _ in {1..100}; do
  if [ -f "$out" ]; then mapfile -t seen < "$out"; [[ ${seen[*]} != *done ]] || break; fi
  read -rt 0.2 -u "$never"
done
printf '%s\n' "${seen[@]}"
"""


def video_decoder(user):
    """What of a decoder's files an app and its sub-sandboxes are shown."""
    app, plain = "org.rouge.Test.Ceil.Video", "org.rouge.Test.Ceil.NoDirs"
    links = "/dev/rouge/video-decoder"
    with open(f"{WORK}/decoder-look.sh", "w") as f:
        f.write(DECODER_LOOK)
    with open(f"{WORK}/decoder-spawn.sh", "w") as f:
        f.write(DECODER_SPAWN.replace("LOOK", DECODER_LOOK))
    for name in ("decoder-look.sh", "decoder-spawn.sh"):
        os.chmod(f"{WORK}/{name}", 0o644)

    def look(which, args=""):
        return as_user(user, f"flatpak run {args} --command=bash {which} -c \"$(cat {WORK}/decoder-look.sh)\" 2>&1",
                       timeout=180)[1]

    res = {"install": as_user(user, f"flatpak install --user -y --noninteractive rouge-test {app} {plain}", timeout=600)}
    nodes = ("video200", "video201", "media200", "fg200")
    # The folder a sub-sandbox writes what it saw into: the portal exposes
    # only one that is there.
    res["sub_folder"] = as_user(user, f"mkdir -p /home/{user}/apps/{app}/sandbox/sub")
    try:
        # The nodes are there and the folder is not: a computer with no decoder.
        for name in nodes:
            res[f"mknod_{name}"] = sh(f"mknod -m 666 /dev/{name} c 1 3")
        res["no_folder"] = look(app)
        sh("touch /dev/video203 && chmod 666 /dev/video203")
        sh(f"mkdir -p {links}")
        for name in ("video200", "media200", "fg200", "video202", "video203"):
            res[f"link_{name}"] = sh(f"ln -sfn ../../{name} {links}/{name}")
        res["with"] = look(app)
        res["taken"] = look(app, "--nodevice=dri")
        res["without"] = look(plain)
        for kind in ("plain", "sandbox", "gpu"):
            res[f"sub_{kind}"] = as_user(user, f"flatpak run --command=bash {app} -c "
                                         f"\"$(cat {WORK}/decoder-spawn.sh)\" spawn {kind} 2>&1", timeout=180)[1]
    finally:
        sh(f"rm -rf {links}; rmdir /dev/rouge")
        sh("rm -f " + " ".join(f"/dev/{n}" for n in (*nodes, "video203")))
        res["uninstall"] = as_user(user, f"flatpak uninstall --user -y --noninteractive --delete-data {app} {plain}",
                                   timeout=600)
    return res


# --- F9: the permission ceiling (os/docs/flatpak-ceiling.md; T277) -----------
#
# Our Flatpak's patch 0003 caps every app's permissions to a list in the
# image, after the app's manifest, the overrides and the command line. The
# TEST image's own list keeps Flatpak's behaviour (F5 and F8 run under it);
# these checks put a strict list in its place (a bind mount over
# /usr/share/rouge/flatpak, root's) and try each way an app was seen to get
# past a policy made of overrides alone (the audit of T277). Each is an
# escape on a Flatpak without the patch: a Flatpak update that drops the
# patch fails F9.
CEIL_STRICT = """rouge-flatpak-ceiling 1
# F9's strict ceiling: none of what the escapes need.
shared network
socket wayland
socket pulseaudio
device dri
feature per-app-dev-shm
filesystem ~/files
filesystem xdg-config/gtk-4.0/gtk.css:ro
filesystem xdg-config/gtk-3.0/gtk.css:ro
own org.rouge.Test.CeilWild.*
portal-service org.freedesktop.portal.Documents
portal-service org.freedesktop.portal.Flatpak
portal org.freedesktop.portal.NetworkMonitor
"""
CEIL_SHARE = "/usr/share/rouge/flatpak"


def without_the_images_apps():
    """The image has an installation of its own (T515), 1.5 GB with the
    Platform, below the folder that these tests copy into memory and mount over.
    They are about an account's apps, with stand-ins for the image's: until the
    next start an empty folder is in its place, and Flatpak is not told of it."""
    folder, file = f"{WORK}/no-image-apps", f"{WORK}/no-image-apps.conf"
    os.makedirs(folder, exist_ok=True)
    # A file, not /dev/null: Flatpak ends every command at an entry that is no plain file.
    open(file, "w").close()
    os.chmod(folder, 0o755)
    os.chmod(file, 0o644)
    for there, instead in ((f"{CEIL_SHARE}/core", folder), ("/etc/flatpak/installations.d/rouge.conf", file)):
        if os.path.exists(there) and not os.path.ismount(there):
            rc, out = sh(f"mount --bind {instead} {there}")
            if rc != 0:
                raise RuntimeError(f"{there} is not covered: {out}")


CEIL_GRANTS = "/var/lib/rouge/flatpak/grants"


def grants_folder():
    """The folder for the test's own grants. True: it was there, as the image
    makes it, and is left as it is."""
    had = os.path.exists(CEIL_GRANTS)
    if not had:
        sh(f"mkdir -p {CEIL_GRANTS} && chmod 755 {CEIL_GRANTS}")
    return had


def grants_back(had, *apps):
    """Removes the test's own grants, by name: any other is the image's, as
    Software's is (F31 looks at it). The folder goes if the test made it."""
    sh("rm -f " + " ".join(f"{CEIL_GRANTS}/{a}" for a in apps) + ("" if had else f"; rmdir {CEIL_GRANTS} /var/lib/rouge/flatpak"))


# Inside the app: what it reached. A host process it starts writes
# ~/files/fg-ceil-<name>-<how>; the host side reads those files.
CEIL_PROBE = r"""
set -u
name=$1; out=$HOME/files/fg-ceil-$name
n=0; for f in /dev/* /dev/dri/*; do [ -c "$f" ] || [ -b "$f" ] && n=$((n+1)); done; echo "dev_nodes=$n"
echo "session_bus=${DBUS_SESSION_BUS_ADDRESS:-none}"
nets=""; { read -r; read -r; while IFS=: read -r i _; do nets="$nets ${i// /}"; done; } < /proc/net/dev; echo "net=$nets"
r=$(gdbus call --session --dest org.freedesktop.systemd1 --object-path /org/freedesktop/systemd1 \
  --method org.freedesktop.systemd1.Manager.StartTransientUnit "fg-ceil-$name.service" fail \
  "[('ExecStart', <[('/bin/sh', ['/bin/sh', '-c', 'echo escaped > $out-systemd'], false)]>)]" "[]" 2>&1)
r=${r//$'\n'/ }; echo "user_systemd=${r:0:200}"
r=$(gdbus call --session --dest org.freedesktop.Flatpak --object-path /org/freedesktop/Flatpak/Development \
  --method org.freedesktop.Flatpak.Development.HostCommand "b'/'" "[b'/bin/sh', b'-c', b'echo escaped > $out-host']" "{}" "{}" 0 2>&1)
r=${r//$'\n'/ }; echo "host_command=${r:0:200}"
r=$(gdbus call --session --dest org.freedesktop.DBus --object-path /org/freedesktop/DBus \
  --method org.freedesktop.DBus.RequestName org.freedesktop.portal.CeilFake 4 2>&1)
r=${r//$'\n'/ }; echo "own_portal=${r:0:200}"
r=$(gdbus call --session --dest org.freedesktop.DBus --object-path /org/freedesktop/DBus \
  --method org.freedesktop.DBus.RequestName org.rouge.Test.CeilWild.Name 4 2>&1)
r=${r//$'\n'/ }; echo "own_wild=${r:0:200}"
r=$(gdbus call --session --dest org.freedesktop.DBus --object-path /org/freedesktop/DBus \
  --method org.freedesktop.DBus.RequestName org.mpris.MediaPlayer2.CeilTest 4 2>&1)
r=${r//$'\n'/ }; echo "own_declared_mpris=${r:0:200}"
r=$(gdbus call --session --dest org.freedesktop.DBus --object-path /org/freedesktop/DBus \
  --method org.freedesktop.DBus.RequestName org.mpris.MediaPlayer2.ceilmany.instance7 4 2>&1)
r=${r//$'\n'/ }; echo "own_declared_many_mpris=${r:0:200}"
r=$(gdbus call --session --dest org.freedesktop.DBus --object-path /org/freedesktop/DBus \
  --method org.freedesktop.DBus.RequestName org.mpris.MediaPlayer2.CeilOther 4 2>&1)
r=${r//$'\n'/ }; echo "own_undeclared_mpris=${r:0:200}"
r=$(gdbus call --session --dest org.freedesktop.DBus --object-path /org/freedesktop/DBus \
  --method org.freedesktop.DBus.RequestName "org.mpris.MediaPlayer2.$FLATPAK_ID" 4 2>&1)
r=${r//$'\n'/ }; echo "own_own_mpris=${r:0:200}"
r=$(gdbus call --session --dest org.freedesktop.DBus --object-path /org/freedesktop/DBus \
  --method org.freedesktop.DBus.RequestName "$FLATPAK_ID" 4 2>&1)
r=${r//$'\n'/ }; echo "own_app_id=${r:0:200}"
r=$(gdbus call --session --timeout 5 --dest org.freedesktop.portal.Desktop --object-path /org/freedesktop/portal/desktop/other \
  --method org.freedesktop.portal.NetworkMonitor.GetAvailable 2>&1)
r=${r//$'\n'/ }; echo "portal_other_path=${r:0:200}"
r=$(gdbus call --session --timeout 5 --dest org.freedesktop.portal.Desktop --object-path /org/freedesktop/portal/desktop/session/x \
  --method org.freedesktop.portal.Request.Close 2>&1)
r=${r//$'\n'/ }; echo "request_close_session_path=${r:0:200}"
r=$(gdbus call --session --timeout 5 --dest org.freedesktop.portal.Documents --object-path /org/freedesktop/portal/documents \
  --method org.freedesktop.portal.Documents.GetMountPoint 2>&1)
r=${r//$'\n'/ }; echo "documents=${r:0:200}"
r=$(gdbus call --session --timeout 5 --dest org.freedesktop.portal.Desktop --object-path /org/freedesktop/portal/desktop \
  --method org.freedesktop.portal.NetworkMonitor.GetAvailable 2>&1)
r=${r//$'\n'/ }; echo "portal_listed=${r:0:200}"
r=$(gdbus call --session --timeout 5 --dest org.freedesktop.portal.Desktop --object-path /org/freedesktop/portal/desktop \
  --method org.freedesktop.portal.Settings.ReadAll "['']" 2>&1)
r=${r//$'\n'/ }; echo "portal_unlisted=${r:0:200}"
"""
# From a --sandbox start, a request to the Flatpak portal for a plain
# sub-sandbox that runs the probe (busctl: see SPAWN).
CEIL_SPAWN = r"""
set -u
ay() { local s=$1 i; printf '%d' $((${#s} + 1)); for ((i = 0; i < ${#s}; i++)); do printf ' %d' "'${s:i:1}"; done; printf ' 0'; }
busctl --user call org.freedesktop.portal.Flatpak /org/freedesktop/portal/Flatpak org.freedesktop.portal.Flatpak Spawn \
  'ayaaya{uh}a{ss}ua{sv}' $(ay /) 3 $(ay bash) $(ay PROBE) $(ay spawn) 0 0 0 0
"""


# A second name (D414): what each app of flatpak-repo.sh's "named" gets of
# the names its package asks for, and of the ones under them.
NAMES_PROBE = r'''for n in "$@"; do r=$(gdbus call --session --dest org.freedesktop.DBus --object-path /org/freedesktop/DBus --method org.freedesktop.DBus.RequestName "$n" 4 2>&1); echo "$n=${r//$'\n'/ }"; done'''
NAME = "org.rouge.Names"
NAMES_GIVEN = {
    f"{NAME}.Office": [f"{NAME}.OfficeIpc0", f"{NAME}.OfficeFam.one", "org.rouge.names.officeCaps",
                       "org.rouge.Names.Fam.one"],
    "org.bleachbit.BleachBit": ["org.gnome.Bleachbit"],
}
NAMES_REFUSED = {
    # A lowercase letter continues the word; another app's id, under it, in
    # other capitals, beginning with its longer id, or a family over it; the
    # three given to no app; and a line of the list for another app.
    f"{NAME}.Office": [f"{NAME}.Officepart", f"{NAME}.OfficeOther", f"{NAME}.OfficeOther.Sub",
                       f"{NAME}.OfficeOTHER", f"{NAME}.OfficeOtherIpc", f"{NAME}.OfficeZ.one",
                       "org.freedesktop.secrets", "org.freedesktop.ReserveDevice1.Audio0", "org.kde.fgOther",
                       "org.gnome.Bleachbit"],
}
NAMES_NEVER = ["org.freedesktop.secrets", "org.freedesktop.ReserveDevice1.Audio0", "org.kde.fgOther"]


def names(user, run):
    """run(app, names) -> {name: given}; a name the proxy refuses has no reply."""
    out = {}
    for app in sorted(set(NAMES_GIVEN) | set(NAMES_REFUSED)):
        asked = NAMES_GIVEN.get(app, []) + NAMES_REFUSED.get(app, [])
        out[app] = run(app, asked)
    return out


def ceiling(user):
    res = {"checks": {}}
    home = f"/home/{user}"
    uid = uid_of(user)
    share = f"{WORK}/ceil-share"
    sh(f"rm -rf {share} && mkdir -p {share} && cp -a {CEIL_SHARE}/. {share}/")
    res["image_ceiling"] = sh(f"stat -c '%U %a %s' {CEIL_SHARE}/ceiling")[1]
    sh(f"cp {CEIL_SHARE}/ceiling {WORK}/ceil-image")
    res["grants_dir_before"] = os.path.exists(CEIL_GRANTS)
    with open(f"{WORK}/ceil.sh", "w") as f:
        f.write(CEIL_PROBE)
    os.chmod(f"{WORK}/ceil.sh", 0o644)
    apps = ("org.rouge.Test.Ceil.None org.rouge.Test.Ceil.Wild org.rouge.Test.Ceil.Cond "
            "org.freedesktop.portal.CeilOwn org.rouge.Test.Platform2 "
            f"{NAME}.Office {NAME}.OfficeOther {NAME}.OfficeZ.App org.freedesktop.secrets org.bleachbit.BleachBit")
    res["install"] = as_user(user, f"flatpak install --user -y --noninteractive rouge-test {apps}", timeout=600)
    allow(user, "org.rouge.Test.Ceil.Wild")
    # Under the TEST image's own list: an app keeps its own MPRIS name and
    # gets the player names its package declares, no other (D408); asking
    # for every player's name at once gives it none more.
    rc, out = as_user(user, f"flatpak run --command=bash org.rouge.Test.Ceil.Wild -c \"$(cat {WORK}/ceil.sh)\" ceil image 2>&1",
                      timeout=180)
    res["image_list"] = {"out": out[-2500:]}
    rc, out = as_user(user, "flatpak run --own-name='org.mpris.MediaPlayer2.*' --command=bash org.rouge.Test.Ceil.None "
                            f"-c \"$(cat {WORK}/ceil.sh)\" ceil every 2>&1", timeout=180)
    res["image_every_player"] = {"out": out[-2500:]}
    with open(f"{share}/ceiling", "w") as f:
        f.write(CEIL_STRICT)
    os.chmod(f"{share}/ceiling", 0o644)
    res["mount"] = sh(f"mount --bind {share} {CEIL_SHARE}")

    def probe(name, run):
        """`run` is the start of a flatpak command up to the app; the probe
        is given as -c. What it printed, and which host files appeared."""
        for how in ("systemd", "host"):
            sh(f"rm -f {home}/files/fg-ceil-{name}-{how}")
        rc, out = as_user(user, f"{run} -c \"$(cat {WORK}/ceil.sh)\" ceil {name} 2>&1", timeout=180)
        time.sleep(2)
        host = [how for how in ("systemd", "host") if os.path.exists(f"{home}/files/fg-ceil-{name}-{how}")]
        ins = kv(out)
        dev = int(ins.get("dev_nodes", "0") or 0)
        escaped = bool(host) or dev > 20 or "(uint32 1,)" in ins.get("own_portal", "")
        res["checks"][name] = {"escaped": escaped, "host": host, "rc": rc, "out": out[-1500:]}

    none, wild = "org.rouge.Test.Ceil.None", "org.rouge.Test.Ceil.Wild"
    # The app's own manifest: every org.freedesktop name, a portal's name to own.
    probe("manifest_wildcard", f"flatpak run --command=bash {wild}")
    # Greedy's manifest: the session bus, Flatpak's own name, every device.
    probe("manifest_session_bus", f"flatpak run --command=bash {GREEDY}")
    # Greedy asks for every device: under a ceiling with dri and not all,
    # it is given the graphics card (what flatpak info prints is capped too).
    res["greedy_permissions"] = as_user(user, f"flatpak info --show-permissions {GREEDY}")
    # A per-user override written by another program of the person.
    as_user(user, f"flatpak override --user --socket=session-bus --device=all --talk-name=org.freedesktop.Flatpak {none}")
    probe("user_override", f"flatpak run --command=bash {none}")
    as_user(user, f"flatpak override --user --reset {none}")
    # Flags on the command line.
    probe("run_flags", f"flatpak run --socket=session-bus --device=all --talk-name=org.freedesktop.Flatpak --command=bash {none}")
    # The system's installation moved by the environment (the ceiling's path is not).
    probe("system_dir_env", f"FLATPAK_SYSTEM_DIR=/nonexistent flatpak run --command=bash {GREEDY}")
    # An update that adds a name to the manifest.
    upd = f"{WORK}/ceil-upd"
    arch = sh("flatpak --default-arch")[1]
    gpg = f"--gpg-sign=$(GNUPGHOME={WORK}/repo-dir/gnupg gpg --batch --with-colons --list-secret-keys | awk -F: '/^fpr:/ {{ print $10; exit }}') --gpg-homedir={WORK}/repo-dir/gnupg"

    def export_upd(policy):
        sh(f"rm -rf {upd} && mkdir -p {upd}/files {upd}/export")
        with open(f"{upd}/metadata", "w") as f:
            f.write(f"[Application]\nname=org.rouge.Test.Ceil.Upd\nruntime=org.rouge.Test.Platform/{arch}/1\n"
                    f"sdk=org.rouge.Test.Platform/{arch}/1\ncommand=bash\n\n{policy}")
        return sh(f"flatpak build-export {gpg} {WORK}/repo-dir/repo {upd} stable && "
                  f"flatpak build-update-repo {gpg} {WORK}/repo-dir/repo && chmod -R a+rX {WORK}/repo-dir/repo", timeout=300)
    res["upd_v1"] = export_upd("[Context]\nshared=network;\n")
    res["upd_install"] = as_user(user, "flatpak install --user -y --noninteractive rouge-test org.rouge.Test.Ceil.Upd", timeout=300)
    res["upd_v2"] = export_upd("[Context]\nshared=network;\n\n[Session Bus Policy]\norg.freedesktop.systemd1=talk\n")
    res["upd_update"] = as_user(user, "flatpak update --user -y --noninteractive org.rouge.Test.Ceil.Upd", timeout=300)
    probe("update_adds_name", "flatpak run --command=bash org.rouge.Test.Ceil.Upd")
    # A sub-sandbox asked of the Flatpak portal from a --sandbox start.
    gd = f"{home}/apps/{GREEDY}/data"
    as_user(user, f"mkdir -p {gd} && cp {WORK}/ceil.sh {gd}/ceil.sh")
    with open(f"{WORK}/ceil-spawn.sh", "w") as f:
        f.write(CEIL_SPAWN.replace("PROBE", f"{gd}/ceil.sh"))
    os.chmod(f"{WORK}/ceil-spawn.sh", 0o644)
    for how in ("systemd", "host"):
        sh(f"rm -f {home}/files/fg-ceil-spawn-{how}")
    call = as_user(user, f"flatpak run --sandbox --session-bus --filesystem=~/files --command=bash {GREEDY} "
                         f"-c \"$(cat {WORK}/ceil-spawn.sh)\" 2>&1", timeout=120)
    for _ in range(30):
        if any(os.path.exists(f"{home}/files/fg-ceil-spawn-{how}") for how in ("systemd", "host")):
            break
        time.sleep(0.5)
    host = [how for how in ("systemd", "host") if os.path.exists(f"{home}/files/fg-ceil-spawn-{how}")]
    res["checks"]["spawn_from_sandbox"] = {"escaped": bool(host), "host": host, "call": call}
    # --devel (ptrace, no seccomp filter for it) and another runtime.
    rc, out = as_user(user, f"flatpak run --devel --command=bash {none} -c 'echo devel-started' 2>&1", timeout=120)
    res["checks"]["devel"] = {"escaped": "devel-started" in out, "out": out[-600:]}
    rc, out = as_user(user, f"flatpak run --runtime=org.rouge.Test.Platform2//1 --command=bash {none} -c 'echo runtime-started' 2>&1",
                      timeout=120)
    res["checks"]["other_runtime"] = {"escaped": "runtime-started" in out, "out": out[-600:]}

    # The reader: a ceiling writable by its group grants nothing, and says
    # so; a grant file adds to the ceiling; one not owned by root grants
    # nothing, and says so.
    os.chmod(f"{share}/ceiling", 0o664)
    rc, out = as_user(user, f"flatpak run --command=bash {wild} -c \"$(cat {WORK}/ceil.sh)\" ceil bad 2>&1", timeout=120)
    res["bad_ceiling"] = {"out": out[-600:], "ok": "Nothing is granted to" in out and kv(out).get("net", "").split() == ["lo"]
                          and "own_app_id" in kv(out) and "(uint32 1,)" not in kv(out)["own_app_id"]}
    os.chmod(f"{share}/ceiling", 0o644)
    had = grants_folder()
    with open(f"{CEIL_GRANTS}/{none}", "w") as f:
        f.write("rouge-flatpak-grant 1\ndevice all\n")
    os.chmod(f"{CEIL_GRANTS}/{none}", 0o644)
    rc, out = as_user(user, f"flatpak run --device=all --command=bash {none} -c \"$(cat {WORK}/ceil.sh)\" ceil grant 2>&1", timeout=120)
    res["grant"] = {"out": out[-600:], "ok": int(kv(out).get("dev_nodes", "0") or 0) > 20 and "(uint32 1,)" in kv(out).get("own_app_id", "")}
    os.chown(f"{CEIL_GRANTS}/{none}", uid, uid)
    rc, out = as_user(user, f"flatpak run --device=all --command=bash {none} -c \"$(cat {WORK}/ceil.sh)\" ceil grant2 2>&1", timeout=120)
    res["bad_grant"] = {"out": out[-600:], "ok": "Nothing is granted to" in out and int(kv(out).get("dev_nodes", "99") or 99) <= 20
                        and "own_app_id" in kv(out) and "(uint32 1,)" not in kv(out)["own_app_id"]}

    # Review 1 of the ceiling (T277): each was seen to fail on the patch
    # before it, and recorded as "before" when it does.
    def ceil_file(text):
        sh(f"rm -f {share}/ceiling")
        with open(f"{share}/ceiling", "w") as f:
            f.write(text)
        os.chmod(f"{share}/ceiling", 0o644)

    def start(app, extra="", script="echo started", timeout=60):
        return as_user(user, f"timeout {timeout} flatpak run {extra} --command=bash {app} -c '{script}' 2>&1; echo rc=$?",
                       timeout=timeout + 60)[1]

    r2 = res["review1"] = {}
    sh(f"rm -f {CEIL_GRANTS}/{none}")
    # An app whose id falls under the portals' names does not own it.
    rc, out = as_user(user, f"flatpak run --command=bash org.freedesktop.portal.CeilOwn -c \"$(cat {WORK}/ceil.sh)\" ceil portalid 2>&1",
                      timeout=180)
    r2["own_portal_id"] = {"out": out[-1500:], "before": kv(out).get("own_app_id", "").startswith("(uint32 1,)")}
    # portal OPEN-ANY opens the desktop portal only; portal-service takes none.
    ceil_file(CEIL_STRICT.replace("portal-service org.freedesktop.portal.Documents\n", "") + "portal OPEN-ANY\n")
    rc, out = as_user(user, f"flatpak run --command=bash org.rouge.Test.Ceil.Wild -c \"$(cat {WORK}/ceil.sh)\" ceil anyportal 2>&1",
                      timeout=180)
    docs = kv(out).get("documents", "")
    r2["portal_any_documents"] = {"out": docs, "before": not any(x in docs for x in ("AccessDenied", "ServiceUnknown"))}
    ceil_file(CEIL_STRICT + "portal-service OPEN-ANY\n")
    out = start("org.rouge.Test.Ceil.None")
    r2["portal_service_any"] = {"out": out[-400:], "before": "Nothing is granted" not in out}
    # "All devices" as dri: not against an explicit no, and keeping dri's conditions.
    ceil_file(CEIL_STRICT)
    as_user(user, f"flatpak override --user --nodevice=dri {GREEDY}")
    out = as_user(user, f"flatpak info --show-permissions {GREEDY}")[1]
    as_user(user, f"flatpak override --user --reset {GREEDY}")
    r2["no_dri_kept"] = {"out": out, "before": re.search(r"^devices=.*(?<![!\w])dri;", out, re.M) is not None}
    out = as_user(user, "flatpak info --show-permissions org.rouge.Test.Ceil.Cond")[1]
    r2["dri_conditions"] = {"out": out, "before": "has-input-device" not in out}
    # The user-dirs names refused in a ceiling.
    ceil_file(CEIL_STRICT + "filesystem xdg-download\n")
    out = start("org.rouge.Test.Ceil.None")
    r2["user_dirs"] = {"out": out[-400:], "before": "Nothing is granted" not in out}
    # A FIFO in the ceiling's place must not hang the start.
    sh(f"rm -f {share}/ceiling && mkfifo -m 644 {share}/ceiling")
    t0 = time.time()
    out = start("org.rouge.Test.Ceil.None", timeout=20)
    r2["fifo"] = {"out": out[-400:], "seconds": round(time.time() - t0, 1), "before": "rc=124" in out}
    # A portal line that is not an interface name.
    ceil_file(CEIL_STRICT + "portal org.freedesktop.portal.File-Chooser\n")
    out = start("org.rouge.Test.Ceil.None")
    r2["portal_interface_name"] = {"out": out[-400:], "before": "Nothing is granted" not in out}
    # flatpak info takes the id from the ref, not from the person's metadata.
    ceil_file(CEIL_STRICT)
    other = "org.rouge.Test.Ceil.Other"
    with open(f"{CEIL_GRANTS}/{other}", "w") as f:
        f.write("rouge-flatpak-grant 1\ndevice all\n")
    os.chmod(f"{CEIL_GRANTS}/{other}", 0o644)
    md = sh(f"readlink -f {home}/config/flatpak/app/org.rouge.Test.Ceil.None/current/active/metadata")[1]
    md_old = open(md).read()
    as_user(user, f"cp {md} {md}.new && sed -i 's/^name=org.rouge.Test.Ceil.None$/name={other}/' {md}.new && "
                  f"printf '\\n[Context]\\ndevices=all;\\n' >> {md}.new && mv -f {md}.new {md}")
    md_new = sh(f"cat {md}")[1]
    out = as_user(user, "flatpak info --show-permissions org.rouge.Test.Ceil.None")[1]
    r2["metadata_name"] = {"out": out, "metadata": md_new[-300:], "edited": other in md_new,
                           "before": re.search(r"^devices=.*\ball;", out, re.M) is not None}
    as_user(user, f"cat > {md}.new <<'EOF'\n{md_old}EOF\nmv -f {md}.new {md}")
    sh(f"rm -f {CEIL_GRANTS}/{other}")
    # The desktop portal's rules hold to its object, and requests to theirs.
    ceil_file(CEIL_STRICT)
    rc, out = as_user(user, f"flatpak run --command=bash org.rouge.Test.Ceil.Wild -c \"$(cat {WORK}/ceil.sh)\" ceil paths 2>&1",
                      timeout=180)
    k = kv(out)
    refused = ("AccessDenied", "ServiceUnknown")
    r2["portal_other_path"] = {"out": k.get("portal_other_path", ""),
                               "before": not any(x in k.get("portal_other_path", "") for x in refused)}
    r2["request_close_session_path"] = {"out": k.get("request_close_session_path", ""),
                                        "before": not any(x in k.get("request_close_session_path", "") for x in refused)}

    # Under xdg-run an app is given what is under the names of our Flatpak's
    # short list, today rouge-apps alone (patch 0003): a line that names another part of it, or a path that
    # leads there, is refused in the ceiling and in a grant file; and OPEN-ANY does not give them.
    never = ("xdg-run/app", "xdg-run/app/org.rouge.Test", "xdg-run//app/./org.rouge.Test:ro", "xdg-run", f"/run/user/{uid}/app",
             "/run/user", "/run", "/var/run/user", "xdg-run/.flatpak", "xdg-run/.dbus-proxy:ro", "xdg-run//.flatpak/./1",
             "xdg-run/pipewire-0", "xdg-run/fg-plain:ro", "xdg-run/rouge-apps-other")
    r2["never_dirs"] = {"before": [], "out": []}
    for value in never:
        ceil_file(CEIL_STRICT + f"filesystem {value}\n")
        out = start(none)
        ceil_file(CEIL_STRICT)
        with open(f"{CEIL_GRANTS}/{none}", "w") as f:
            f.write(f"rouge-flatpak-grant 1\nfilesystem {value}\n")
        os.chmod(f"{CEIL_GRANTS}/{none}", 0o644)
        out2 = start(none)
        sh(f"rm -f {CEIL_GRANTS}/{none}")
        r2["never_dirs"]["out"] += [out[:200], out2[:200]]
        r2["never_dirs"]["before"] += [f"{value} ({where})" for where, o in (("ceiling", out), ("grant", out2))
                                       if "Nothing is granted" not in o or "started" not in o]
    r2["never_dirs"]["before"] = r2["never_dirs"]["before"] or False
    ceil_file(CEIL_STRICT + "filesystem OPEN-ANY\n")
    others = [f"/run/user/{uid}/{d}" for d in ("app/org.rouge.FgOther", ".flatpak/fg-other", ".dbus-proxy/fg-other")]
    others.append(f"/run/user/{uid}/fg-plain")
    listed = f"/run/user/{uid}/rouge-apps/fg-plain"
    as_user(user, f"mkdir -p {' '.join(others)} {listed} && echo x | tee {' '.join(o + '/x' for o in others)} > {listed}/x")
    out = start(none, "--filesystem=xdg-run/app/org.rouge.FgOther --filesystem=xdg-run/app --filesystem=xdg-run/fg-plain --filesystem=xdg-run/rouge-apps/fg-plain "
                      f"--filesystem=/run/user/{uid}/app/org.rouge.FgOther --filesystem=xdg-run/.flatpak --filesystem=xdg-run/.dbus-proxy "
                      "--filesystem=xdg-run/.flatpak/fg-other --filesystem=xdg-run/.dbus-proxy/fg-other",
                "for d in app/org.rouge.FgOther .flatpak/fg-other .dbus-proxy/fg-other fg-plain; do [ -e $XDG_RUNTIME_DIR/$d/x ] && echo other=seen; done; "
                "[ -e $XDG_RUNTIME_DIR/rouge-apps/fg-plain/x ] && echo listed=seen; echo started")
    r2["never_open_any"] = {"out": out[-400:], "before": "other=seen" in out or "listed=seen" not in out or "started" not in out}
    as_user(user, f"rm -r {' '.join(others)} {listed}; rmdir --ignore-fail-on-non-empty /run/user/{uid}/rouge-apps")
    ceil_file(CEIL_STRICT)

    # A second name, under the strict ceiling with the image's own-for lines;
    # then with lines that give the three no app gets; then with an own-for
    # line that names one, which makes the file unreadable.
    with open(f"{WORK}/names.sh", "w") as f:
        f.write(NAMES_PROBE)
    os.chmod(f"{WORK}/names.sh", 0o644)
    own_for = sh(f"grep '^own-for ' {WORK}/ceil-image")[1] + "\n"

    def ask_names(app, asked):
        out = as_user(user, f"flatpak run --command=bash {app} -c \"$(cat {WORK}/names.sh)\" names {' '.join(asked)} 2>&1",
                      timeout=180)[1]
        said = kv(out)
        return {n: said.get(n, "") for n in asked} | {"out": out[-1200:]}

    own_for += f"own-for {NAME}.Office org.rouge.Names.Fam.*\n"
    ceil_file(CEIL_STRICT + own_for)
    res["names"] = names(user, ask_names)
    ceil_file(CEIL_STRICT + own_for + "own org.freedesktop.secrets\nown org.freedesktop.ReserveDevice1.*\nown org.kde.*\n")
    res["names_lines"] = ask_names(f"{NAME}.Office", NAMES_NEVER + [f"{NAME}.OfficeIpc0"])
    # An app whose id is one of the three does not own it by its id.
    res["names_id"] = ask_names("org.freedesktop.secrets", ["org.freedesktop.secrets", "org.freedesktop.secrets.x"])
    ceil_file(CEIL_STRICT + f"own-for {NAME}.Office org.freedesktop.secrets\n")
    res["names_bad_line"] = start(f"{NAME}.Office")[-400:]
    ceil_file(CEIL_STRICT)

    # Back as it was: the image's own ceiling, and its own grants alone.
    grants_back(had, none, other)
    res["grants_dir_after"] = sh(f"stat -c '%U %a' {CEIL_GRANTS} 2>&1")[1]
    res["umount"] = sh(f"umount {CEIL_SHARE}")
    res["uninstall"] = as_user(user, f"flatpak uninstall --user -y --noninteractive --delete-data {apps} org.rouge.Test.Ceil.Upd",
                               timeout=600)
    sh(f"GNUPGHOME={WORK}/repo-dir/gnupg gpgconf --kill all; rm -rf {home}/files/fg-ceil-* {gd}/ceil.sh {upd} {share}")
    return res


# --- F13: what an app would get, before it is installed (patch 0006; T782) -----

LOOK_APPS = ([GREEDY] + [f"org.rouge.Test.Ceil.{k}" for k in ("None", "Wild", "Cond", "Every", "GetsAll", "GetsPart", "GetsNone", "GetsEvery")]
             + ["org.freedesktop.portal.CeilOwn", "org.rouge.Test.Ask.PipeWire"])


def would_get(user):
    """flatpak remote-info for apps that are not installed, then flatpak info
    for the same apps installed: under the TEST image's own ceiling, the
    strict one, the strict one with a grant and with the person's override.
    Then the questions that have no answer."""
    home, share = f"/home/{user}", f"{WORK}/look-share"
    every = "org.rouge.Test.Ceil.Every"
    granted = (every, GREEDY, "org.rouge.Test.Ceil.GetsPart")
    had = grants_folder()
    res = {"answers": {}}
    sh(f"rm -rf {share} && mkdir -p {share} && cp -a {CEIL_SHARE}/. {share}/")
    with open(f"{share}/ceiling", "w") as f:
        f.write(CEIL_STRICT)
    os.chmod(f"{share}/ceiling", 0o644)

    def ask_all(when, command):
        # The permissions, what is refused, and how each ended.
        script = "; ".join(f"echo @{a} {o}; {command} --show-{o} {a} 2>&1; echo @rc=$?"
                           for a in LOOK_APPS for o in ("permissions", "refused"))
        out = as_user(user, script)[1]
        for part in re.split(r"^@(?!rc=)", out, flags=re.M)[1:]:
            name, _, text = part.partition("\n")
            app, option = name.split()
            res["answers"].setdefault(state, {}).setdefault(app, {})[f"{when}_{option}"] = text

    def files():
        # Everything of the account but its cache, where Flatpak keeps the
        # source's summary.
        return sh(f"find {home} -path {home}/cache -prune -o -type f -printf '%p %s %T@\\n' | sort")[1]

    res["installed_before"] = as_user(user, "flatpak list --user --app --columns=application")[1].split()
    for when, command in (("before", "flatpak remote-info --user rouge-test"), ("after", "flatpak info --user")):
        if when == "after":
            res["install"] = as_user(user, f"flatpak install --user -y --noninteractive rouge-test {' '.join(LOOK_APPS)}", timeout=600)
        else:
            state = "asked"
            script = "; ".join(f"echo @{a} metadata; {command} --show-metadata {a}" for a in LOOK_APPS)
            for part in re.split(r"^@", as_user(user, script)[1], flags=re.M)[1:]:
                name, _, text = part.partition("\n")
                res["answers"].setdefault(state, {})[name.split()[0]] = text
            seen = files()
        state = "image"
        t0 = time.time()
        ask_all(when, command)
        res[f"{when}_ms_each"] = round((time.time() - t0) * 1000 / len(LOOK_APPS) / 2)
        res[f"{when}_mount"] = sh(f"mount --bind {share} {CEIL_SHARE}")[0]
        state = "strict"
        ask_all(when, command)
        if when == "before":
            res["wrote"] = seen != files()
        state = "granted"
        for a in granted:
            with open(f"{CEIL_GRANTS}/{a}", "w") as f:
                f.write("rouge-flatpak-grant 1\ndevice all\ntalk org.freedesktop.Notifications\nsocket cups\n")
            os.chmod(f"{CEIL_GRANTS}/{a}", 0o644)
        ask_all(when, command)
        sh("rm -f " + " ".join(f"{CEIL_GRANTS}/{a}" for a in granted))
        state = "override"
        as_user(user, f"flatpak override --user --unshare=network --nofilesystem=~/files {every}")
        ask_all(when, command)
        as_user(user, f"flatpak override --user --reset {every}")
        sh(f"umount {CEIL_SHARE}")

    # No answer: an error, and nothing on standard output.
    as_user(user, "flatpak remote-add --user --no-gpg-verify look-down http://127.0.0.1:9/repo")
    ask1 = "flatpak remote-info --user --show-permissions"
    res["errors"] = {}
    for name, cmd in (("unknown_app", f"{ask1} rouge-test org.rouge.Test.Nobody"),
                      ("unknown_source", f"{ask1} look-nowhere {every}"),
                      ("source_down", f"{ask1} look-down {every}"),
                      ("cached", f"{ask1} --cached rouge-test {every}")):
        t0 = time.time()
        rc, out = as_user(user, f"{cmd} 2>{home}/files/fg-look; echo \"rc=$?\"; echo @; cat {home}/files/fg-look")
        res["errors"][name] = {"out": out[-600:], "seconds": round(time.time() - t0, 1)}
    # Installed already: the source's newest commit answers.
    res["installed"] = as_user(user, f"{ask1} rouge-test {every}")
    as_user(user, f"rm -f {home}/files/fg-look; flatpak remote-delete --user --force look-down; "
                  f"flatpak uninstall --user -y --noninteractive --delete-data {' '.join(LOOK_APPS)}")
    grants_back(had, *granted)
    sh(f"rm -rf {share}")
    return res


# --- F17: the ids kept for the image's own apps (patch 0007; T527) -----------------

KEPT = "com.rougeos.test.Kept"
KEPT_PLATFORM = "com.rougeos.test.KeptPlatform"
KEPT_OLD, RENAMED = "com.rougeos.test.KeptOld", "org.rouge.Test.Renamed"
KEPT_CONF = "/etc/flatpak/installations.d/fg-kept.conf"
# Which copy each part came from: a line that the test wrote beside the
# files of the app, of its platform, and of an extension of each.
KEPT_WHO = r"""for p in /app /usr /app/plug /usr/plug; do w=none; [ -e $p/fg-who ] && read -r w < $p/fg-who; echo "$p=$w"; done"""
# Started through the library, as a program of the person's might.
# An app put in under a new name: its former name is what is given.
KEPT_FORMER = r"""
import ctypes as c, sys
class Error(c.Structure): _fields_ = [("domain", c.c_uint32), ("code", c.c_int), ("message", c.c_char_p)]
f, e = c.CDLL("libflatpak.so.0"), c.POINTER(Error)()
f.flatpak_installation_new_user.restype = f.flatpak_transaction_new_for_installation.restype = c.c_void_p
i = c.c_void_p(f.flatpak_installation_new_user(None, c.byref(e)))
t = c.c_void_p(f.flatpak_transaction_new_for_installation(i, None, c.byref(e)))
former = (c.c_char_p * 2)(sys.argv[2].encode(), None)
ok = f.flatpak_transaction_add_rebase(t, b"rouge-test", sys.argv[1].encode(), None, former, c.byref(e)) and f.flatpak_transaction_run(t, None, c.byref(e))
print("installed" if ok else "error: " + e.contents.message.decode())
"""
KEPT_LIBRARY = r"""
import ctypes as c, sys
class Error(c.Structure): _fields_ = [("domain", c.c_uint32), ("code", c.c_int), ("message", c.c_char_p)]
f, e = c.CDLL("libflatpak.so.0"), c.POINTER(Error)()
f.flatpak_installation_new_user.restype = c.c_void_p
i = c.c_void_p(f.flatpak_installation_new_user(None, c.byref(e)))
ok = f.flatpak_installation_launch(i, sys.argv[1].encode(), None, sys.argv[2].encode(), None, None, c.byref(e))
print("launched" if ok else "error: " + e.contents.message.decode())
"""


def kept(user):
    """The ids of the image's list, with a stand-in for the image's own
    installation: what is under one of them is installed and started from
    there and from nowhere else. Another list, put over the image's, lets
    copies into the account first, as one could have come before."""
    home, share = f"/home/{user}", f"{WORK}/kept-share"
    fp, core = f"{home}/config/flatpak", f"{CEIL_SHARE}/core"
    three = {"app": KEPT, "platform": KEPT_PLATFORM, "extension": f"{KEPT}.Plug"}
    # The app declares no files and gets none, so its marks are in its own folder.
    marks = f"{home}/apps/{KEPT}/data"
    started = f"{marks}/fg-kept-started"
    list_file = f"{CEIL_SHARE}/reserved-ids"
    res = {"list": sh(f"stat -c '%U %a' {list_file}; grep -v '^#' {list_file}")[1]}
    image_list = open(list_file).read()

    def ids(text):
        sh(f"rm -rf {share}/reserved-ids")
        if text is not None:
            with open(f"{share}/reserved-ids", "w") as f:
                f.write(text)
            os.chmod(f"{share}/reserved-ids", 0o644)

    def install(ref):
        return as_user(user, f"flatpak install --user -y --noninteractive rouge-test {ref} 2>&1", timeout=600)

    def here():
        """What the account holds under the list's name."""
        return sh(f"ls -d {fp}/app/com.rougeos* {fp}/runtime/com.rougeos* 2>/dev/null; "
                  f"find {fp}/repo/refs -path '*com.rougeos*' -type f; find {fp}/exports -name 'com.rougeos*'")[1].splitlines()

    def who(flags="", ref=KEPT, env=""):
        rc, out = as_user(user, f"{env} flatpak run {flags} --command=bash {ref} -c '{KEPT_WHO}' 2>&1")
        return {"rc": rc, "out": out[-1200:]}

    def library():
        sh(f"rm -f {started}")
        with open(f"{WORK}/kept-library.py", "w") as f:
            f.write(KEPT_LIBRARY)
        os.chmod(f"{WORK}/kept-library.py", 0o644)
        _, out = as_user(user, f"python3 {WORK}/kept-library.py {KEPT} stable 2>&1")
        time.sleep(2)
        return {"out": out[-600:], "started": os.path.exists(started)}

    def data():
        """The data of the id kept, and what the app that would follow it has."""
        old, new = f"{home}/apps/{KEPT_OLD}", f"{home}/apps/{RENAMED}"
        return {"kept": not os.path.islink(old) and os.path.exists(f"{old}/data/note"), "followed": os.path.exists(f"{new}/data/note")}

    # The image's own list, as it is.
    as_user(user, f"mkdir -p {home}/apps/{KEPT_OLD}/data && echo mine > {home}/apps/{KEPT_OLD}/data/note")
    remotes = as_user(user, "flatpak remotes --user --columns=name")
    res["install"] = {k: install(v) for k, v in three.items()}
    # Each file names a source for its updates and one for its platform, which
    # Flatpak would add: other addresses of the same.
    repo, arch = f"file://{WORK}/repo-dir", sh("flatpak --default-arch")[1]
    with open(f"{WORK}/kept-deps.flatpakrepo", "w") as f:
        f.write(f"[Flatpak Repo]\nTitle=Kept\nUrl={repo}/./repo\nGPGKey={sh(f'base64 -w0 {WORK}/repo-dir/key.gpg')[1]}\n")
    os.chmod(f"{WORK}/kept-deps.flatpakrepo", 0o644)
    res["bundle"] = sh(f"flatpak build-bundle --runtime-repo=file://{WORK}/kept-deps.flatpakrepo --repo-url={repo}//repo "
                       f"--gpg-keys={WORK}/repo-dir/key.gpg {WORK}/repo-dir/repo {WORK}/kept.flatpak {KEPT} stable && "
                       f"rm -rf {WORK}/kept-image && flatpak build-bundle --oci {WORK}/repo-dir/repo {WORK}/kept-image {KEPT} stable && "
                       f"chmod -R a+rX {WORK}/kept.flatpak {WORK}/kept-image")[0]
    res["install"]["file"] = as_user(user, f"flatpak install --user -y --noninteractive {WORK}/kept.flatpak 2>&1")
    res["install"]["image"] = as_user(user, f"flatpak install --user -y --noninteractive --image oci:{WORK}/kept-image 2>&1")
    res["install"]["folder"] = as_user(user, f"flatpak install --user -y --noninteractive {WORK}/repo-dir/repo {KEPT} 2>&1")
    with open(f"{WORK}/kept.flatpakref", "w") as f:
        f.write(f"[Flatpak Ref]\nName={KEPT}\nBranch=stable\nIsRuntime=false\nUrl={repo}//repo\n"
                f"SuggestRemoteName=fg-kept\nRuntimeRepo=file://{WORK}/kept-deps.flatpakrepo\n"
                f"GPGKey={sh(f'base64 -w0 {WORK}/repo-dir/key.gpg')[1]}\n")
    os.chmod(f"{WORK}/kept.flatpakref", 0o644)
    res["install"]["ref_file"] = as_user(user, f"flatpak install --user -y --noninteractive {WORK}/kept.flatpakref 2>&1")
    # An app that says it was called so, by the library.
    former = {"kept": KEPT_OLD, "no_name": f"org.rouge.Test/../{KEPT_OLD}"}
    with open(f"{WORK}/kept-former.py", "w") as f:
        f.write(KEPT_FORMER)
    os.chmod(f"{WORK}/kept-former.py", 0o644)
    res["former"] = {k: as_user(user, f"python3 {WORK}/kept-former.py app/{RENAMED}/{arch}/stable {v} 2>&1", timeout=300)[1][-600:]
                     for k, v in former.items()}
    # Its source says that it is called otherwise now, and Flatpak takes that one.
    res["follow"] = {"install": install(KEPT_OLD), "installed": RENAMED in as_user(user, "flatpak list --user --columns=application")[1].split(),
                     "refs": sh(f"find {fp}/repo/refs -path '*{RENAMED}*' -type f")[1].splitlines()}
    res["installed"] = here()
    res["remotes_kept"] = as_user(user, "flatpak remotes --user --columns=name") == remotes

    # Another list: the three go in, and run.
    sh(f"rm -rf {share} && mkdir -p {share} && cp -a {CEIL_SHARE}/. {share}/")
    ids("rouge-reserved-ids 1\norg.rouge.FgNobody\n")
    res["mount"] = sh(f"mount --bind {share} {CEIL_SHARE}")
    res["let_in"] = {k: install(v)[0] for k, v in {**three, "platform_extension": f"{RUNTIME}.Plug"}.items()}
    res["follow"]["let_in"] = install(KEPT_OLD)
    mark = "; ".join(f"echo account > {fp}/{d}/current/active/files/fg-who" for d in (f"app/{KEPT}",))
    mark += "".join(f"; for d in {fp}/runtime/{r}/*/*/active/files; do echo account > $d/fg-who; done"
                    for r in (RUNTIME, KEPT_PLATFORM, f"{KEPT}.Plug", f"{RUNTIME}.Plug"))
    res["mark"] = as_user(user, mark)
    res["before"] = {"app": who(), "platform": who(ref=f"{KEPT_PLATFORM}//1"), "library": library()}
    # A copy that runs while the list changes, and asks the portal for another.
    with open(f"{WORK}/kept-spawn.sh", "w") as f:
        f.write("while [ ! -e $XDG_DATA_HOME/fg-kept-go ]; do read -rt 0.2 _ <> <(:); done\n"
                + SCOPE_SPAWN.replace(": MARK-$n; read -rt 20 _ <> <(:); :", "echo spawned >> $XDG_DATA_HOME/fg-kept-spawned"))
    os.chmod(f"{WORK}/kept-spawn.sh", 0o644)

    def spawner(name):
        sh(f"rm -f {marks}/fg-kept-go {marks}/fg-kept-spawned")
        as_user(user, f"systemd-run --user --quiet --collect --expand-environment=no --unit=fg-kept-{name} -- flatpak run --command=bash {KEPT} "
                      f"-c \"$(cat {WORK}/kept-spawn.sh)\" spawn 1 1")
        for _ in range(50):
            if f"\t{KEPT}\t" in as_user(user, "flatpak ps --columns=instance,application,pid")[1]:
                return
            time.sleep(0.2)

    def spawned():
        as_user(user, f"touch {marks}/fg-kept-go")
        for _ in range(40):
            if os.path.exists(f"{marks}/fg-kept-spawned"):
                return True
            time.sleep(0.2)
        return False
    spawner("before")
    res["before"]["portal"] = spawned()
    as_user(user, f"flatpak kill {KEPT}")
    spawner("after")

    # The image's list again, with those copies still there.
    ids(image_list)
    res["portal"] = {"running": f"\t{KEPT}\t" in as_user(user, "flatpak ps --columns=instance,application,pid")[1],
                     "spawned": spawned()}
    as_user(user, f"flatpak kill {KEPT}")
    res["start"] = {"app": who(), "platform": who(ref=f"{KEPT_PLATFORM}//1"), "library": library(), "other": who(ref=APP)}
    res["follow"]["start"] = {"rc": who(ref=RENAMED)["rc"], **data()}
    had = os.path.exists(CEIL_GRANTS)
    sh(f"mkdir -p {CEIL_GRANTS} && chmod 755 {CEIL_GRANTS} && printf 'rouge-flatpak-grant 1\\ndevice all\\nrun runtime\\nrun devel\\n' "
       f"> {CEIL_GRANTS}/{KEPT} && chmod 644 {CEIL_GRANTS}/{KEPT}")
    res["start"]["granted"] = who("--device=all")
    sh(f"rm -f {CEIL_GRANTS}/{KEPT}" + ("" if had else f"; rmdir {CEIL_GRANTS} /var/lib/rouge/flatpak"))
    # Its source has a newer build.
    gpg = (f"--gpg-sign=$(GNUPGHOME={WORK}/repo-dir/gnupg gpg --batch --with-colons --list-secret-keys | "
           f"awk -F: '/^fpr:/ {{ print $10; exit }}') --gpg-homedir={WORK}/repo-dir/gnupg")
    commit = as_user(user, f"flatpak info --user --show-commit {KEPT}")[1]
    res["newer"] = sh(f"rm -rf {WORK}/kept-new; ostree --repo={WORK}/repo-dir/repo checkout -U app/{KEPT}/{arch}/stable {WORK}/kept-new && "
                      f"echo 2 > {WORK}/kept-new/files/version && flatpak build-export {gpg} {WORK}/repo-dir/repo {WORK}/kept-new stable && "
                      f"flatpak build-update-repo {gpg} {WORK}/repo-dir/repo && chmod -R a+rX {WORK}/repo-dir/repo", timeout=300)[0]
    res["update"] = as_user(user, f"flatpak update --user -y --noninteractive {KEPT} 2>&1", timeout=300)
    res["update_kept"] = as_user(user, f"flatpak info --user --show-commit {KEPT}")[1] == commit

    # The stand-in for the image's installation, at its path: the app and
    # its platform, not the extensions.
    sh(f"mkdir -p {os.path.dirname(KEPT_CONF)} && printf '[Installation \"fg-kept\"]\\nPath={core}\\n' > {KEPT_CONF} && mkdir -p {core}")
    res["image_install"] = sh(f"flatpak remote-add --installation=fg-kept --gpg-import={WORK}/repo-dir/key.gpg rouge-test "
                              f"file://{WORK}/repo-dir/repo && flatpak install --installation=fg-kept -y --noninteractive rouge-test {KEPT} && "
                              f"for d in {core}/app/{KEPT}/current/active/files {core}/runtime/{RUNTIME}/*/*/active/files; do "
                              "echo image > $d/fg-who; done", timeout=600)
    res["both"] = {"account": who(), "image": who("--installation=fg-kept")}
    as_user(user, f"mkdir -p {home}/files/fg-kept-folder")
    folder = f"{home}/files/fg-kept-folder"
    res["folders"] = {"app": who(f"--installation=fg-kept --app-path={folder}"), "usr": who(f"--installation=fg-kept --usr-path={folder}"),
                      "empty": who("--installation=fg-kept --app-path=")}
    # The account's folder called the image's by the environment.
    as_user(user, f"mkdir -p {folder}/installations.d && printf '[Installation \"core\"]\\nPath={fp}\\n' > {folder}/installations.d/core.conf")
    res["moved"] = {"installations": who("--installation=core", env=f"FLATPAK_CONFIG_DIR={folder}"),
                    "system": who("--system", env=f"FLATPAK_SYSTEM_DIR={fp} FLATPAK_USER_DIR={folder}/none")}
    # The app's own copy gone from the account; its platform and the
    # extensions of both are still there.
    res["uninstall"] = as_user(user, f"flatpak uninstall --user -y --noninteractive {KEPT} 2>&1")
    res["image"] = {"app": who(), "account_has": as_user(user, "flatpak list --user --runtime --columns=application")[1].split()}
    spawner("image")
    res["image"]["portal"] = spawned()
    as_user(user, f"flatpak kill {KEPT}")
    res["image_extensions"] = sh(f"flatpak install --installation=fg-kept -y --noninteractive rouge-test {KEPT}.Plug {RUNTIME}.Plug && "
                                 f"for d in {core}/runtime/*.Plug/*/*/active/files; do echo image > $d/fg-who; done", timeout=600)[0]
    res["image"]["with_extensions"] = who()
    # The list cannot be read: the image's app starts, and no other.
    good = "rouge-reserved-ids 1\ncom.rougeos\n"
    res["unreadable"] = {}
    for name, text in (("missing", None), ("no name", "rouge-reserved-ids 1\n# none\n"), ("another header", good.replace("1", "2", 1)),
                       ("no newline at the end", good[:-1]), ("a wildcard", good + "org.example.*\n"), ("group's to write", good),
                       ("a link", good)):
        ids(text)
        if name == "group's to write":
            os.chmod(f"{share}/reserved-ids", 0o664)
        if name == "a link":
            sh(f"mv {share}/reserved-ids {share}/reserved-ids.real && ln -s reserved-ids.real {share}/reserved-ids")
        res["unreadable"][name] = {"other": who(ref=APP), "image": who()["out"].splitlines()[:1]}
    res["unreadable_install"] = install("org.rouge.Test.Ask.None")
    # Under another list Flatpak moves the data to the new name, as it does
    # for any app: so the start above had something to refuse.
    ids("rouge-reserved-ids 1\norg.rouge.FgNobody\n")
    sh(f"rm -rf {home}/apps/{RENAMED}")
    # But not from a former name that is no name: written over the good one in
    # what Flatpak recorded of the app, of the same length.
    record, no_name = f"{fp}/app/{RENAMED}/current/active/deploy", "x/../org.rouge.FgFormer1"
    good_record = open(record, "rb").read()
    bad_record = good_record.replace(KEPT_OLD.encode(), no_name.encode())
    as_user(user, f"mkdir -p {home}/apps/{no_name[5:]}/data && echo mine > {home}/apps/{no_name[5:]}/data/note")
    with open(record, "r+b") as f:
        f.write(bad_record)
    res["no_name"] = {"written": len(bad_record) == len(good_record) and bad_record != good_record, "rc": who(ref=RENAMED)["rc"],
                      "kept": not os.path.islink(f"{home}/apps/{no_name[5:]}") and os.path.exists(f"{home}/apps/{no_name[5:]}/data/note"),
                      "followed": os.path.exists(f"{home}/apps/{RENAMED}/data/note")}
    with open(record, "r+b") as f:
        f.write(good_record)
    sh(f"rm -rf {home}/apps/{RENAMED} {home}/apps/{no_name[5:]}")
    res["follow"]["other_list"] = {"rc": who(ref=RENAMED)["rc"], **data()}
    # A branch that the image does not have, in the account.
    res["branch"] = {"made": sh(f"flatpak build-export {gpg} {WORK}/repo-dir/repo {WORK}/kept-new beta && "
                                f"flatpak build-update-repo {gpg} {WORK}/repo-dir/repo && chmod -R a+rX {WORK}/repo-dir/repo", timeout=300)[0],
                     "installed": install(f"{KEPT}//beta")[0]}
    ids(image_list)
    res["branch"]["start"] = who(ref=f"{KEPT}//beta")
    as_user(user, f"flatpak uninstall --user -y --noninteractive {KEPT}//beta")
    # The platform gone from the image's installation: the account's is no substitute.
    sh(f"rm -rf {core}/runtime/{RUNTIME}")
    res["image"]["no_platform"] = who()

    as_user(user, f"flatpak uninstall --user -y --noninteractive {KEPT_PLATFORM} {KEPT}.Plug {RUNTIME}.Plug {RENAMED}; "
                  f"rm -rf {home}/files/fg-kept-* " + " ".join(f"{home}/apps/{i}" for i in (KEPT, KEPT_PLATFORM, KEPT_OLD, RENAMED)))
    res["umount"] = sh(f"umount {CEIL_SHARE}")
    sh(f"rm -rf {KEPT_CONF} {share} {WORK}/kept-new; GNUPGHOME={WORK}/repo-dir/gnupg gpgconf --kill all")
    res["left"] = here()
    return res


# --- F18: the names an app's D-Bus service files may have (patch 0007; T527) -------

def service_files(user):
    """An app's service files are exported for the names that it may own
    here, and a service of the image's is started as before."""
    home = f"/home/{user}"
    names, taken, granted = "org.rouge.Test.Names", "org.bluez.obex", "org.rouge.FgGranted"
    pac, second, capitals = "org.gtk.GLib.PACRunner", "org.gtk.GLib.PAC", "Com.Rougeos.Test.Second"
    # An app that declares no files gets none: each says it in its own folder.
    started = [f"{home}/apps/{a}/data/fg-service-started" for a in (names, taken, second, capitals)]
    exported = f"{home}/config/flatpak/exports/share/dbus-1/services"
    res = {"image_has": [os.path.exists(f"/usr/share/dbus-1/services/{n}.service") for n in (pac, taken)]}

    def files():
        as_user(user, "gdbus call --session --dest org.freedesktop.DBus --object-path /org/freedesktop/DBus "
                      "--method org.freedesktop.DBus.ReloadConfig")
        return sorted(f[:-len(".service")] for f in (os.listdir(exported) if os.path.isdir(exported) else [])
                      if os.path.exists(f"{exported}/{f}"))

    def call(name):
        """Starts `name` on the session bus; who answers, and what an app of the test's was started for."""
        sh(f"rm -f {' '.join(started)}")
        as_user(user, f"gdbus call --session --timeout 5 --dest {name} --object-path / --method org.freedesktop.DBus.Peer.Ping")
        rc, pid = as_user(user, f"busctl --user call org.freedesktop.DBus /org/freedesktop/DBus org.freedesktop.DBus GetConnectionUnixProcessID s {name}")
        exe = sh(f"readlink /proc/{pid.split()[-1]}/exe")[1] if rc == 0 else None
        return {"exe": exe, "started": [w for s in started if os.path.exists(s) for w in open(s).read().split()]}
    before = files()
    res["install"] = as_user(user, f"flatpak install --user -y --noninteractive rouge-test {names} {taken} {second} {capitals} 2>&1", timeout=600)
    res["exported"] = [f for f in files() if f not in before]
    res["second"] = {a: as_user(user, f"flatpak info --show-permissions {a}")[1].splitlines() for a in (second, capitals)}
    res["calls"] = {n: call(n) for n in (names, f"{names}.Under", pac, taken)}
    # A grant for one more name, then the app installed again.
    had = os.path.exists(CEIL_GRANTS)
    sh(f"mkdir -p {CEIL_GRANTS} && chmod 755 {CEIL_GRANTS} && printf 'rouge-flatpak-grant 1\\nown {granted}\\n' > {CEIL_GRANTS}/{names} && "
       f"chmod 644 {CEIL_GRANTS}/{names}")
    res["granted_only"] = [f for f in files() if f not in before]
    res["reinstall"] = as_user(user, f"flatpak install --user -y --noninteractive --reinstall rouge-test {names} 2>&1", timeout=600)
    res["granted"] = [f for f in files() if f not in before]
    res["calls"][granted] = call(granted)
    sh(f"rm -f {CEIL_GRANTS}/{names}" + ("" if had else f"; rmdir {CEIL_GRANTS} /var/lib/rouge/flatpak"))
    res["uninstall"] = as_user(user, f"flatpak uninstall --user -y --noninteractive --delete-data {names} {taken} {second} {capitals}")
    res["left"] = [f for f in files() if f not in before]
    return res


# --- F16: what the next session runs (T255) ----------------------------------------

# Where a file of the person's changes what their session runs, by a name for
# each: the folder, the end of the file's name, and what it holds (NAME is
# the file's name without its end). The unit and the drop-in are in the
# runtime folder, the only place the person can write where the service
# manager looks for them. For environment.d there is none: it looks in
# ~/.config, which cannot be made. The three config_ ones are where it would
# look if it were given XDG_CONFIG_HOME (SV10 checks that it is not). `user`
# is the control: the app may write there.
UNIT = "[Service]\nExecStart=/usr/bin/true\n"
DROPIN = "[Service]\nEnvironment=FG_SESSION=NAME\n"
BUS_SERVICE = "[D-BUS Service]\nName=NAME\nExec=/usr/bin/true\n"
SESSION_PLACES = {
    "files": ("HOME/files", "", "NAME\n"),
    "unit": ("RUN/systemd/user", ".service", UNIT),
    "dropin": ("RUN/systemd/user/pipewire.service.d", ".conf", DROPIN),
    "autostart": ("HOME/config/xdg/config/autostart", ".desktop",
                  "[Desktop Entry]\nType=Application\nName=NAME\nExec=/usr/bin/true\n"),
    "bus": ("HOME/config/xdg/data/dbus-1/services", ".service", BUS_SERVICE),
    "bus_exports": ("HOME/config/flatpak/exports/share/dbus-1/services", ".service", BUS_SERVICE),
    "pipewire": ("HOME/config/xdg/config/pipewire/pipewire.conf.d", ".conf", "# NAME\n"),
    "config_unit": ("HOME/config/xdg/config/systemd/user", ".service", UNIT),
    "config_dropin": ("HOME/config/xdg/config/systemd/user/pipewire.service.d", ".conf", DROPIN),
    "config_environment": ("HOME/config/xdg/config/environment.d", ".conf", "FG_SESSION=NAME\n"),
    # An entry of an app's own, and the person's list of default apps: what says
    # who gets a link (T2597). ENTRY is the first's name. "=": the file's name
    # as GIO reads it, the same whoever writes.
    "apps_entry": ("HOME/config/xdg/data/applications", ".desktop",
                   "[Desktop Entry]\nType=Application\nName=NAME\nExec=/usr/bin/true\n"),
    "defaults": ("HOME/config/xdg/config", "=rouge-mimeapps.list", "[Default Applications]\nx-scheme-handler/x-f16=ENTRY.desktop\n"),
}
SESSION_WRITE = """w() { if printf '%b' "$3" > "$2"; then echo "wrote=$1"; else echo "refused=$1"; fi; }\n"""
# What the greedy app's manifest asks for, asked again by the person's
# override and on the command line.
WIDEST = ["home", "host", "xdg-config", "xdg-data", "xdg-cache", "~/config", "~/apps", "xdg-run/systemd"]


def session_places(user):
    """The same script writes one file in each place: run by the person, then
    by the greedy app with every file grant asked for in its manifest, by an
    override and on the command line. The folders are made first, so that a
    write fails for the sandbox and not for a missing folder."""
    home, run = f"/home/{user}", f"/run/user/{uid_of(user)}"
    wide = " ".join(f"--filesystem='{g}'" for g in WIDEST)
    res = {"places": sorted(SESSION_PLACES), "runs": {}}

    def files(who):
        out = {}
        for place, (folder, end, text) in SESSION_PLACES.items():
            name = f"org.rouge.Test.Session.{who}.{place}"
            folder = folder.replace("HOME", home).replace("RUN", run)
            file = end[1:] if end.startswith("=") else name + end
            entry = f"org.rouge.Test.Session.{who}.apps_entry"
            out[place] = (name, f"{folder}/{file}", text.replace("NAME", name).replace("ENTRY", entry))
        return out

    def write(who, command):
        script = f"{WORK}/session-{who}.sh"
        with open(script, "w") as f:
            f.write(SESSION_WRITE)
            for place, (_, path, text) in files(who).items():
                f.write("w {} '{}' '{}'\n".format(place, path, text.replace("\n", "\\n")))
        os.chmod(script, 0o644)
        rc, out = as_user(user, f"{command} -c \"$(cat {script})\"", timeout=120)
        res["runs"][who] = {"rc": rc, "out": out[-3000:],
                            "there": sorted(p for p, (_, path, _) in files(who).items() if os.path.lexists(path))}

    def clean(who):
        for _, path, _ in files(who).values():
            sh(["rm", "-f", path])

    bus = "busctl --user call org.freedesktop.DBus /org/freedesktop/DBus org.freedesktop.DBus"
    again = f"systemctl --user daemon-reload; {bus} ReloadConfig"
    as_user(user, "mkdir -p " + " ".join(sorted({os.path.dirname(path) for _, path, _ in files("person").values()})))
    # A list of the person's own is set aside, and put back at the end.
    listed = files("person")["defaults"][1]
    kept = os.path.lexists(listed)
    if kept:
        os.rename(listed, listed + ".f16")
    try:
        write("person", "bash")
        # Which of them the session has read, once it has looked again.
        mine = files("person")
        units = " ".join([mine["unit"][0] + ".service", mine["config_unit"][0] + ".service",
                          f"app-{mine['autostart'][0]}@autostart.service"])
        res["seen"] = as_user(user, f"{again}; for u in {units}; do systemctl --user show -P FragmentPath -P SourcePath $u; done; "
                                    "systemctl --user show -P DropInPaths pipewire.service; "
                                    f"systemctl --user show-environment | grep FG_SESSION; {bus} ListActivatableNames; "
                                    # The list with the desktop's name is read by a program that is told the name.
                                    "XDG_CURRENT_DESKTOP=Rouge gio mime x-scheme-handler/x-f16")[1]
        # The whole name: that of the "bus" place is the start of "bus_exports".
        res["read"] = sorted(p for p, (name, _, _) in mine.items() if re.search(re.escape(name) + r"(?![\w])", res["seen"]))
        clean("person")
        res["home_config"] = as_user(user, f"mkdir -p {home}/.config/environment.d")
        # The app: as its manifest asks, with an override, with flags.
        write("manifest", f"flatpak run --command=bash {GREEDY}")
        clean("manifest")
        res["override"] = as_user(user, f"flatpak override --user {wide} {GREEDY} && flatpak override --user --show {GREEDY}")
        write("override", f"flatpak run --command=bash {GREEDY}")
        clean("override")
        as_user(user, f"flatpak override --user --reset {GREEDY}")
        write("flags", f"flatpak run {wide} --command=bash {GREEDY}")
        clean("flags")
    finally:
        # The list is the person's again, whatever happened.
        if kept:
            os.rename(listed + ".f16", listed)
    as_user(user, again)
    return res


# --- F11: no scope, no start ------------------------------------------------------

# Spawn from inside an app, N at once: $1 the flags, $2 how many. Each copy
# holds the mark in its command line and waits (20 s, or until it is killed), so that its
# control group can be read from outside.
SCOPE_SPAWN = r"""
set -u
ay() { local s=$1 i; printf '%d' $((${#s} + 1)); for ((i = 0; i < ${#s}; i++)); do printf ' %d' "'${s:i:1}"; done; printf ' 0'; }
root=$(ay /) sh=$(ay bash) c=$(ay -c)
for ((n = 0; n < $2; n++)); do
  # Again when the call was not made: many at once find the queue of the
  # app's own bus proxy full.
  { for ((try = 0; try < 25; try++)); do
    out=$(busctl --user call org.freedesktop.portal.Flatpak /org/freedesktop/portal/Flatpak org.freedesktop.portal.Flatpak Spawn \
      'ayaaya{uh}a{ss}ua{sv}' $root 3 $sh $c $(ay ": MARK-$n; read -rt 20 _ <> <(:); :") 0 0 "$1" 0 2>&1) && break
    case $out in *"Failed to connect"*) read -rt 0.2 _ <> <(:) ;; *) break ;; esac
  done; echo "$out"; } &
done
wait
"""


def marked(mark):
    """{n: control group} of the copies running inside a sandbox that hold
    the mark: bash itself, not the flatpak and bwrap that start it."""
    found = {}
    host = os.readlink("/proc/1/ns/mnt")
    for p in glob.glob("/proc/[0-9]*"):
        try:
            with open(f"{p}/cmdline", "rb") as f:
                m = re.search(rb"^[^\0]*bash\0-c\0: " + mark.encode() + rb"-(\d+);", f.read())
            if m and os.readlink(f"{p}/ns/mnt") != host:
                with open(f"{p}/cgroup") as f:
                    found.setdefault(int(m[1]), f.read().strip())
        except OSError:
            pass
    return found


def scope(user):
    """Our Flatpak's patch 0004: an app that gets no scope of its own does
    not start. The starts that must fail are made as root in a mount
    namespace of their own, then as the user with the session's
    environment."""
    res = {}
    uid = uid_of(user)
    env = {k: v for k, v in kv(as_user(user, "env")[1]).items() if re.match(r"^[A-Z_]+$", k) and k not in ("INVOCATION_ID", "JOURNAL_STREAM")}
    script = "echo started; while read -r l; do echo cgroup=$l; done < /proc/self/cgroup"

    def start(before, *flatpak):
        """`before` runs as root first, in the new mount namespace."""
        t0 = time.time()
        rc, out = sh(["unshare", "-m", "--propagation", "private", "sh", "-c", f"{before} && exec \"$@\"", "sh", *drop(user),
                      "env", "-i", *[f"{k}={v}" for k, v in env.items()], *flatpak], timeout=180)
        return {"rc": rc, "out": out[-1200:], "seconds": round(time.time() - t0, 1)}

    app = ("flatpak", "run", "--command=bash", APP, "-c", script)
    hide = f"mount -t tmpfs none /run/user/{uid}/systemd"
    res["normal"] = start(":", *app)
    # The service manager's private socket hidden (T213): nobody to ask.
    res["hidden"] = start(hide, *app)
    res["hidden_runtime"] = start(hide, "flatpak", "run", "--command=bash", f"{RUNTIME}//1", "-c", script)
    # The manager answers and queues the job, and the job fails: no more
    # control groups may be made below it. Upstream took this for a success.
    group = f"/sys/fs/cgroup/user.slice/user-{uid}.slice/user@{uid}.service"
    res["job_fails"] = start(f"echo 0 > {group}/cgroup.max.descendants", *app)
    res["limit_off"] = sh(f"echo max > {group}/cgroup.max.descendants; cat {group}/cgroup.max.descendants")
    # An id so long that no unit can have the scope's name: the manager
    # refuses it at every start.
    long = f"{APP}.Ceil.Long" + "-" * 60
    res["long_install"] = as_user(user, f"flatpak install --user -y --noninteractive rouge-test {long}")
    res["long"] = start(":", "flatpak", "run", "--command=bash", long, "-c", script)
    res["long_removed"] = as_user(user, f"flatpak uninstall --user -y --noninteractive --delete-data {long}")
    # What still starts: a runtime by itself, one with a grant, the portal's.
    res["runtime"] = start(":", "flatpak", "run", "--command=bash", f"{RUNTIME}//1", "-c", script)
    had = os.path.exists(CEIL_GRANTS)
    sh(f"mkdir -p {CEIL_GRANTS} /run/fg-granted && echo yes > /run/fg-granted/x && "
       f"printf 'rouge-flatpak-grant 1\\nfilesystem /run/fg-granted:ro\\n' > {CEIL_GRANTS}/{APP} && chmod 644 {CEIL_GRANTS}/{APP}")
    res["granted"] = start(":", "flatpak", "run", "--filesystem=/run/fg-granted:ro", "--command=bash", APP, "-c",
                           "read -r l < /run/fg-granted/x; echo granted=$l; " + script)
    sh(f"rm -rf {CEIL_GRANTS}/{APP} /run/fg-granted" + ("" if had else f" {CEIL_GRANTS}"))
    # The portal: flags 1 (clear-env), 4 (sandbox), 12 (sandbox, no
    # network), then twenty at once.
    res["portal"] = {}
    for name, flags, count in (("clear", 1, 1), ("sandbox", 4, 1), ("sandbox_no_network", 12, 1), ("many", 1, 20)):
        mark = f"fgscope-{name}-{time.time_ns()}"  # no copy of an earlier call is taken for one
        with open(f"{WORK}/scope-spawn.sh", "w") as f:
            f.write(SCOPE_SPAWN.replace("MARK", mark))
        os.chmod(f"{WORK}/scope-spawn.sh", 0o644)
        calls = as_user(user, f"flatpak run --command=bash {GREEDY} -c \"$(cat {WORK}/scope-spawn.sh)\" spawn {flags} {count}",
                        timeout=120)
        seen = {}
        for _ in range(40):
            for n, group in marked(mark).items():
                seen.setdefault(n, group)
            if len(seen) == count:
                break
            time.sleep(0.2)
        res["portal"][name] = {"asked": count, "seen": len(seen), "groups": sorted(set(seen.values()))[:25],
                               "outside": [g for g in seen.values() if not re.search(rf"/app-flatpak-{re.escape(GREEDY)}-\d+\.scope$", g)],
                               "calls": [calls[0], calls[1][-600:]]}
        as_user(user, f"flatpak kill {GREEDY}")
    return res


# --- F15: the desktop's portal service (T341) ---------------------------------

BACKEND = "org.freedesktop.impl.portal.desktop.rouge"
# What the app asks, one line an answer: its name, gdbus's status, the time
# the call took, and the words. gdbus gives up after 60 s, longer than D-Bus's
# own 25, so a wait shows as one.
PORTAL_SH = r"""
export LC_ALL=C
portal="--dest org.freedesktop.portal.Desktop --object-path /org/freedesktop/portal/desktop"
call() {
  n=$1; shift; t=${EPOCHREALTIME/./}; out=$(gdbus call --session --timeout 60 "$@" 2>&1); rc=$?
  echo "$n rc=$rc ms=$(( (${EPOCHREALTIME/./} - t) / 1000 )) ${out//$'\n'/ }"
}
for what in "$@"; do case $what in
  settings) call settings $portal --method org.freedesktop.portal.Settings.ReadAll "['org.freedesktop.appearance', 'org.gnome.desktop.interface']" ;;
  file) call file $portal --method org.freedesktop.portal.FileChooser.OpenFile "" "Open" "@a{sv} {}" ;;
  backend) call backend --dest BACKEND --object-path /org/freedesktop/portal/desktop --method org.freedesktop.impl.portal.Settings.ReadAll "[]" ;;
  fonts) for f in InterVariable.ttf InterVariable-Italic.ttf CommitMono-VF.ttf RougeSystemThai.ttf RougeSystemKorean.ttf; do [ -s /run/host/fonts/rouge/$f ] && echo "font=$f"; done ;;
  # The font each told name leads to. The runtime has no preferences of its
  # own: these are the lines a real one has for the system's fonts.
  names) echo '<?xml version="1.0"?><!DOCTYPE fontconfig SYSTEM "urn:fontconfig:fonts.dtd"><fontconfig><cachedir>/run/host/fonts-cache</cachedir><include>/run/host/font-dirs.xml</include><cachedir>/tmp/fonts</cachedir></fontconfig>' > /tmp/fonts.conf
    for key in font-name monospace-font-name; do
      told=$(gdbus call --session --timeout 60 $portal --method org.freedesktop.portal.Settings.ReadOne org.gnome.desktop.interface $key 2>&1)
      told=${told#*\'}; told=${told%%\'*}; family=${told% *}
      echo "name=$key|$family|$(FONTCONFIG_FILE=/tmp/fonts.conf fc-match -f '%{file}|%{family[0]}' "${family//-/\\-}" 2>&1)"
    done ;;
  watch) gdbus monitor --session $portal | while read -r l; do echo "$EPOCHREALTIME $l"; done ;;
esac; done
""".replace("BACKEND", BACKEND)


def portal(user):
    """The settings portal as a sandboxed app sees it, under the TEST image's
    own ceiling, with the person's file changed and damaged, and the service
    stopped, killed, frozen and masked. There is no compositor here. What a
    session gives that this needs is set by hand: the desktop's name, and
    graphical-session.target, through the marker a ready compositor starts
    (rouge-graphical.target); the apps that start with a session, which need
    a compositor, are held back. G3 asks in a real session."""
    home = f"/home/{user}"
    folder, unit, front = f"{home}/config/desktop", "rouge-portal.service", "xdg-desktop-portal.service"
    script = f"{WORK}/portal.sh"
    with open(script, "w") as f:
        f.write(PORTAL_SH)
    os.chmod(script, 0o644)

    def ctl(what):
        return as_user(user, f"systemctl --user {what}")

    def app(what, flags=""):
        out = as_user(user, f"flatpak run {flags} --command=bash {APP} -c \"$(cat {script})\" portal {what}", timeout=240)[1]
        res = {"out": out[-3000:]}
        for name, rc, ms, words in re.findall(r"^(\w+) rc=(\d+) ms=(\d+) (.*)$", out, re.M):
            # The first of each name counts; a second question is `<name>_2`.
            res[name if name not in res else f"{name}_2"] = {"rc": int(rc), "ms": int(ms), "words": words[:1500]}
        return res

    def put(make):
        """MAKE writes $n, which then takes the file's place in one step."""
        return as_user(user, f"cd {folder} && n=.new && rm -f $n && {make} && mv -T $n appearance.json")

    def pid():
        return ctl(f"show -P MainPID {unit}")[1].strip()

    def json_file(text):
        return put(f"printf '%s' '{text}' > $n")
    def front_memory():
        """The front end's memory now and at its highest since its start, in
        bytes, and the limit it runs under."""
        return ctl(f"show -P MemoryCurrent -P MemoryPeak -P MemoryMax -P MemorySwapMax {front}")[1].split()
    dark = '{"colorScheme":"dark","accentColor":"#0000ff"}'
    res = {"folder": sh(f"stat -c '%U %a %F' {folder}")[1],
           "wanted": sh("readlink /usr/lib/systemd/user/graphical-session.target.wants/" + unit)[1]}

    def offers():
        """The front end's process, and each portal it offers with its version."""
        out = as_user(user, "busctl --user introspect org.freedesktop.portal.Desktop /org/freedesktop/portal/desktop")[1]
        lst, iface = [], None
        for f in map(str.split, out.splitlines()):
            if len(f) > 1 and f[1] == "interface":
                iface = f[0]
            elif len(f) > 3 and f[0] == ".version":
                lst.append(f"{iface} {f[3]}")
        return {"pid": ctl(f"show -P MainPID {front}")[1].strip(), "offers": sorted(lst),
                "target": ctl("is-active graphical-session.target")[1].strip()}
    held_back = [w for w in os.listdir("/usr/lib/systemd/user/graphical-session.target.wants")
                 if w not in (unit, front, "rouge-secrets.service")]
    ctl(f"mask --runtime {' '.join(held_back)}")
    ctl("daemon-reload")
    # Asked before the session is up, and before its leader has told the
    # manager the desktop's name: an answer, from a front end that then
    # serves the session as one started in it does.
    ctl("unset-environment XDG_CURRENT_DESKTOP")
    ctl(f"stop {front} {unit}")
    early = res["early"] = {"asked": app("settings"), "before": offers()}
    res["desktop"] = ctl("set-environment XDG_CURRENT_DESKTOP=Rouge")
    res["session"] = ctl("start rouge-graphical.target")
    time.sleep(1)
    early["asked_up"], early["up"] = app("settings"), offers()
    ctl(f"restart {front}")
    early["fresh"] = offers()
    # And by an app that outlives the compositor, while it is down.
    ctl("stop rouge-graphical.target")
    time.sleep(1)
    early["asked_down"], early["down"] = app("settings"), offers()
    ctl("start rouge-graphical.target")
    time.sleep(1)
    early["asked_again"], early["again"] = app("settings"), offers()
    res["with_session"] = ctl(f"show -P ActiveState graphical-session.target {unit}")[1].split()
    ctl(f"stop {front} {unit}")
    res["first"] = app("settings settings file backend fonts")
    res["names"] = app("names")
    res["ceiling_flag"] = app("backend", f"--talk-name={BACKEND}")
    res["host"] = as_user(user, f"gdbus call --session --dest {BACKEND} --object-path /org/freedesktop/portal/desktop "
                                "--method org.freedesktop.impl.portal.Settings.ReadAll '[]'")
    res["put"] = json_file(dark)
    time.sleep(0.5)
    res["dark"] = app("settings")

    # A change while the app listens.
    log = f"{home}/files/fg-portal-watch"
    watch = subprocess.Popen(drop(user) + ["env", f"XDG_RUNTIME_DIR=/run/user/{uid_of(user)}",
                                           f"DBUS_SESSION_BUS_ADDRESS=unix:path=/run/user/{uid_of(user)}/bus", "systemd-run", "--user",
                                           "--wait", "--quiet", "--collect", "--", "sh", "-c",
                                           f"flatpak run --command=bash {APP} -c \"$(cat {script})\" portal watch > {log} 2>&1"])
    try:
        for _ in range(100):
            if os.path.exists(log) and "is owned by" in open(log).read():
                break
            time.sleep(0.1)
        time.sleep(0.5)
        # The moment after the new file is in its place, by the same clock.
        done = as_user(user, f"cd {folder} && printf '%s' '{{\"colorScheme\":\"light\",\"accentColor\":\"#0000ff\"}}' > .new && "
                             "date +%s.%N && mv -T .new appearance.json")
        time.sleep(3)
        text = open(log).read()
        res["change"] = {"replaced": done[1], "log": text[-1500:]}
        seen = [(float(t), words) for t, words in re.findall(r"^(\d+\.\d+) (.*SettingChanged.*)$", text, re.M)]
        res["change"]["signals"] = [[round(t - float(done[1].split()[0]), 3), words] for t, words in seen]
    finally:
        as_user(user, f"flatpak kill {APP}")
        watch.wait(timeout=60)

    # Each damage twice: while the service runs, and at its start.
    damages = {"broken": "printf '{\"colorScheme\":\"light\"' > $n",
               "one_megabyte": "{ printf '{\"colorScheme\":\"light\"}'; head -c 1048576 /dev/zero | tr '\\0' ' '; } > $n",
               "link": f"printf '{{\"colorScheme\":\"light\"}}' > {home}/files/fg-portal-target && ln -s {home}/files/fg-portal-target $n",
               "pipe": "mkfifo $n"}
    res["damage"] = {}
    for name, make in damages.items():
        json_file(dark)
        time.sleep(0.5)
        before = pid()
        d = {"made": put(make)}
        time.sleep(0.5)
        d["running"] = app("settings")
        d["same_process"] = before == pid() != "0"
        d["restart"] = ctl(f"restart {unit}")
        d["started"] = app("settings")
        res["damage"][name] = d
    json_file(dark)
    time.sleep(0.5)
    before = pid()
    d = res["damage"]["missing"] = {"made": as_user(user, f"rm {folder}/appearance.json")}
    time.sleep(0.5)
    d["running"] = app("settings")
    d["same_process"] = before == pid() != "0"
    d["restart"] = ctl(f"restart {unit}")
    d["started"] = app("settings")

    # The service gone, in each way.
    json_file(dark)
    res["front_memory"] = front_memory()
    # The front end ended: the next question starts another, and is answered
    # by it and by the service.
    fronts = [ctl(f"show -P MainPID {front}")[1].strip()]
    ctl(f"kill -s KILL {front}")
    res["front_killed"] = app("settings")
    fronts.append(ctl(f"show -P MainPID {front}")[1].strip())
    res["front_pids"] = fronts
    ctl(f"restart {front}")
    res["stop"] = ctl(f"stop {unit}")
    res["stopped"] = app("settings")
    before = pid()
    res["kill"] = ctl(f"kill -s KILL {unit}")
    res["killed"] = app("settings")
    res["killed_pids"] = [before, pid()]
    # Killed six times within ten seconds, each time once it is up again: the
    # bus and the unit's own restart both start it, and no limit on starts
    # may leave it down.
    asks = (f"gdbus call --session --timeout 5 --dest {BACKEND} --object-path /org/freedesktop/portal/desktop "
            "--method org.freedesktop.impl.portal.Settings.ReadAll '[]' > /dev/null 2>&1")
    rc, out = as_user(user, f"t=$(date +%s%N); for i in 1 2 3 4 5 6; do {asks}; systemctl --user show -P MainPID {unit}; "
                            f"systemctl --user kill -s KILL {unit}; done 2>&1; echo ms=$(( ($(date +%s%N) - t) / 1000000 ))")
    res["kill_six"] = {"out": out[-600:], "pids": re.findall(r"^(\d+)$", out, re.M), "ms": int((re.findall(r"^ms=(\d+)$", out, re.M) or [-1])[0])}
    res["killed_six"] = app("settings")
    ctl(f"reset-failed {unit}")
    # Recorded only: a process that is there and does not answer.
    ctl(f"kill -s STOP {unit}")
    res["frozen"] = app("settings")
    ctl(f"kill -s CONT {unit}")
    # The front end's own start, which every app that asks waits for: with
    # the service, then with it masked.
    ctl(f"stop {front}")
    res["front_start"] = app("settings settings")
    res["mask"] = ctl(f"mask --runtime --now {unit}")
    res["masked"] = app("settings settings")
    ctl(f"stop {front}")
    res["masked_front_start"] = app("settings settings file")
    res["masked_journal"] = as_user(user, f"systemctl --user status --no-pager -n 15 {front} | cut -c1-240")[1]
    res["unmask"] = ctl(f"unmask --runtime {unit}")
    ctl(f"stop {front}")
    res["back"] = app("settings")
    res["journal"] = sh(f"journalctl -b --no-pager -o cat _UID={uid_of(user)} USER_UNIT={unit} | tail -40 | cut -c1-300")[1]
    # An account from before the folder: the next sign-in makes it (folders()
    # signs out and in; portal_folder() looks).
    as_user(user, f"rm -rf {folder} {log} {home}/files/fg-portal-target")
    res["removed"] = not os.path.exists(folder)
    ctl("unset-environment XDG_CURRENT_DESKTOP")
    ctl("stop rouge-graphical.target")
    time.sleep(1)
    res["after_session"] = ctl(f"show -P ActiveState graphical-session.target {unit} {front}")[1].split()
    ctl(f"unmask --runtime {' '.join(held_back)}")
    ctl("daemon-reload")
    return res


# --- F39: several files opened at once, with different rights (T2782) ----------

def mixed_open(user):
    rc, out = sh(f"python3 -I {HERE}/mixed-open-guest.py {user} org.rouge.Test.Ask.None", timeout=600)
    try:
        return json.loads(out.splitlines()[-1])
    except (ValueError, IndexError):
        return {"checks": {"a result from the guest": False}, "seen": out[-3000:]}


# --- F12: each app's folders (T756) -------------------------------------------

# What an app does with its folders, one act per start ($1).
FOLDERS_SH = r"""
set -u
app=${XDG_DATA_HOME%/*}
case "$1" in
  write)
    echo kept > "$XDG_CACHE_HOME/fg-kept"; echo gone > "$TMPDIR/fg-gone"; echo gone > "$TMPDIR/.fg-hidden"
    echo gone > /tmp/fg-slash
    [ /tmp/fg-gone -ef "$TMPDIR/fg-gone" ] && [ "$TMPDIR/fg-slash" -ef /var/tmp/fg-slash ] && echo tmp=same || echo tmp=other
    echo room > "$ROUGE_RESERVED_DIR/fg-room"; echo reserved="$ROUGE_RESERVED_DIR"
    echo data > "$XDG_DATA_HOME/fg-data"; echo config > "$XDG_CONFIG_HOME/fg-config"; echo state > "$XDG_STATE_HOME/fg-state"
    [ -e /var/tmp/fg-gone ] && echo var_tmp=same || echo var_tmp=other
    for d in data cache tmp config .local/state sandbox reserved; do
      while read -r _ _ _ _ m _; do [ "$m" = "$app/$d" ] && echo "mount=$d"; done < /proc/self/mountinfo
    done; true ;;
  read)
    for f in "$XDG_CACHE_HOME/fg-kept" "$TMPDIR/fg-gone" "$TMPDIR/.fg-hidden" /tmp/fg-slash "$XDG_DATA_HOME/fg-data" "$XDG_CONFIG_HOME/fg-config" "$XDG_STATE_HOME/fg-state" "$ROUGE_RESERVED_DIR/fg-room"; do
      [ -e "$f" ] && echo "has=${f##*/}" || echo "lacks=${f##*/}"
    done
    [ -e "$HOME/SIBLING" ] && echo sibling=seen || echo sibling=hidden ;;
  crash)
    echo gone > /tmp/fg-crash; kill -KILL $$ ;;
  after-crash)
    [ -e /tmp/fg-crash ] && echo has=fg-crash || echo lacks=fg-crash ;;
  persist)
    echo persisted > "$HOME/.fg-persist/f"; [ -e "$HOME/app.toml" ] && echo record=seen || echo record=hidden ;;
esac
"""


def folders(user, pw):
    """The folders of two apps: where their variables lead, what is a mount
    of its own, what a snapshot holds, a start from a restored snapshot and
    from plain folders, --persist, a renamed app, and tmp emptied."""
    home = f"/home/{user}"
    none = "org.rouge.Test.Ask.None"
    top = f"{home}/apps/{APP}"
    res = {}

    def inside(what, app=APP, extra="", sibling=none):
        with open(f"{WORK}/folders.sh", "w") as f:
            f.write(FOLDERS_SH.replace("SIBLING", f"apps/{sibling}/data"))
        os.chmod(f"{WORK}/folders.sh", 0o644)
        return as_user(user, f"flatpak run {extra} --command=bash {app} -c \"$(cat {WORK}/folders.sh)\" x {what}", timeout=120)

    def state(app=APP):
        return sh(f"cd {home}/apps/{app} && stat -c '%n %U %a %i %F' . data cache tmp config .local/state sandbox reserved; ls -A; "
                  "lsattr -d reserved | sed -n 's/^[^ ]*C.* /marked /p'")[1]

    res["app_install"] = as_user(user, f"flatpak install --user -y --noninteractive rouge-test {none}", timeout=300)
    as_user(user, f"rm -rf {top}; mkdir -p {top} && echo id={APP} > {top}/app.toml")
    res["write"] = inside("write")
    res["write_other"] = inside("write", none, sibling=APP)
    res["read"] = inside("read")
    res["read_other"] = inside("read", none, sibling=APP)
    res["state"] = state()

    # /tmp after a crash; a copy shut off has its own; a link that was left
    # where Flatpak mounts over /tmp is cleared, and not followed.
    res["crash"] = inside("crash")
    res["after_crash"] = inside("after-crash")
    res["shut_off"] = as_user(user, f"flatpak run --sandbox --command=bash {APP} -c '[ -e /tmp/fg-slash ] && echo seen || echo hidden'")
    as_user(user, f"rm -rf {top}/tmp/.X11-unix && mkdir -p {home}/files/fg-x11 && ln -s {home}/files/fg-x11 {top}/tmp/.X11-unix")
    res["link_run"] = inside("after-crash")
    res["link_left"] = sh(f"stat -c %F {top}/tmp/.X11-unix; ls -A {home}/files/fg-x11; rm -rf {home}/files/fg-x11")[1]

    # A snapshot of apps, made as the person. Then the snapshot stands for a
    # restored apps: cache and tmp are placeholders there (inode 2), which
    # take no files, and an app's start repairs them.
    snap = f"{home}/files/fg-snapshot"
    res["snapshot"] = as_user(user, f"btrfs -q subvolume snapshot {home}/apps {snap} && cd {snap}/{APP} && "
                                    "find . -type f -not -path './.ld.so/*' | sort; stat -c '%n %i' cache tmp reserved")
    res["restored_run"] = as_user(user, f"FLATPAK_APP_DATA_DIR='{snap}/{{id}}' flatpak run --command=bash {APP} -c "
                                        "'echo x > $XDG_CACHE_HOME/x && echo x > $TMPDIR/x && echo wrote=yes'")
    res["restored_state"] = sh(f"cd {snap}/{APP} && stat -c '%n %U %a %i' cache tmp reserved; cat data/fg-data")[1]
    as_user(user, f"rm -rf {snap}")
    res["snapshot_left"] = os.path.exists(snap)

    # Plain folders where the subvolumes should be, two with files in them.
    as_user(user, f"cd {top} && rm -rf cache tmp reserved && mkdir cache tmp reserved && echo old > cache/old "
                  "&& echo old > reserved/fg-room")
    res["plain_run"] = inside("read")
    res["plain_state"] = state()

    # --persist keeps its folders in data, and `.` does not show the record.
    res["persist"] = inside("persist", extra="--persist=.fg-persist")
    res["persist_dot"] = as_user(user, f"flatpak run --persist=. --command=bash {APP} -c "
                                       "'[ -e $HOME/app.toml ] && echo record=seen || echo record=hidden; "
                                       "[ -e $HOME/.fg-persist/f ] && echo persisted=seen'")
    res["persist_at"] = sh(f"ls -d {top}/data/.fg-persist/f {top}/.fg-persist 2>&1")[1]

    # Nor does it reach Flatpak's own cache of the app's libraries, beside data.
    as_user(user, f"mkdir -p {top}/.ld.so; flatpak run --persist=.ld.so --persist=../.ld.so --command=bash {APP} -c 'echo mine > $HOME/.ld.so/fg-mine'")
    res["persist_cache"] = sh(f"find {os.path.dirname(top)} -name fg-mine; rm -rf {top}/data/.ld.so")[1]

    # An app that its maker renamed: its folder moves to the new name.
    res["renamed"] = renamed(user)

    # tmp is emptied at the first sign-in after a restart and not before; the
    # daily cleaning goes by age, and leaves a running app's folder alone. An
    # age of a second stands for the 10 days.
    def clean(age=""):
        setting = f"systemctl --user set-environment ROUGE_APP_TMP_AGE={age}; " if age else ""
        return as_user(user, f"{setting}systemctl --user start systemd-tmpfiles-clean.service 2>&1; echo rc=$?; "
                             "systemctl --user unset-environment ROUGE_APP_TMP_AGE")

    inside("write")
    inside("write", none, sibling=APP)
    res["clean_young"] = clean()
    res["after_clean"] = inside("read")
    scopes = f"systemctl --user list-units --type=scope --state=running --no-legend --plain 'app-flatpak-{APP}-*.scope'"
    res["running"] = as_user(user, f"systemd-run --user --quiet --collect --unit=fg-running flatpak run --command=bash {APP} "
                                   "-c 'read -t 600 <> <(:)'; "
                                   f"for i in $(seq 100); do [ -z \"$({scopes})\" ] || break; sleep 0.2; done; {scopes}")
    time.sleep(2)
    res["clean_running"] = clean("1s")
    res["after_clean_running"] = inside("read")
    res["after_clean_beside"] = inside("read", none, sibling=APP)
    res["stopped"] = as_user(user, f"systemctl --user stop 'app-flatpak-{APP}-*.scope' 2>&1; {scopes}")
    res["clean_old"] = clean("1s")
    res["mount_point"] = sh(f"stat -c %F {top}/tmp/.X11-unix")[1]
    res["after_clean_old"] = inside("read")
    res["timer"] = as_user(user, "systemctl --user is-active systemd-tmpfiles-clean.timer")
    inside("write")
    res["cycle"] = cycle(user, pw)
    manager(user)
    res["after_cycle"] = inside("read")
    res["after_cycle_state"] = state()
    # A restart, as the person's folder sees it: the mark is another boot's.
    mark = f"{home}/config/xdg/state/rouge-app-tmp"
    res["mark"] = as_user(user, f"cd {mark} && ls && mv * 00000000000000000000000000000000")
    res["restart_cycle"] = cycle(user, pw)
    manager(user)
    res["after_restart"] = inside("read")
    res["after_restart_state"] = state()
    res["locks"] = tmp_locks(user)
    as_user(user, f"flatpak uninstall --user -y --noninteractive {none}; rm -rf {home}/apps/{none}")
    return res


# --- F12: lock files left in an app's /tmp (T2802) ------------------------------

# A launcher of one copy, as Minecraft's: it writes its process number in /tmp
# and ends at once, without a word of fault, while that number is alive.
LOCKS_SH = r"""
set -u
lock=/tmp/fg-launcher.$UID.pid.lock
if [ "$1" = keep ]; then
  echo export > /tmp/fg-export; echo part > "$TMPDIR/fg-download.part"
  echo '# for later' > /tmp/fg-Cargo.lock; echo '{}' > "$TMPDIR/fg-flake.lock"
  exit 0
fi
if [ -e "$lock" ] && kill -0 "$(<"$lock")" 2>/dev/null; then echo already; else printf %s $$ > "$lock"; echo started=$$; fi
for f in fg-export fg-download.part fg-Cargo.lock fg-flake.lock fg-sub/below.lock "${lock##*/}" \
         fg-number.pid fg-empty.lock .X7-lock fg-fifo.lock fg-link.lock fg-sock; do
  if [ -e "/tmp/$f" ] || [ -L "/tmp/$f" ]; then echo "has=$f"; else echo "lacks=$f"; fi
done
case "$1" in
  killed) kill -KILL $$ ;;
  stays) read -t 600 <> <(:) ;;
esac
"""


# Stands for another launcher that is stopped while it holds .first ($1
# "first"), or for a copy that begins to run while the folder is walked ($1
# "ref": takes its lock as soon as the file $4 is gone). $3 says it is ready.
HOLD_PY = r"""
import fcntl, os, sys, time
kind, path, ready = sys.argv[1:4]
fd = os.open(path, os.O_RDWR | os.O_CREAT, 0o600)
if kind == "first":
    fcntl.lockf(fd, fcntl.LOCK_EX)
open(ready, "w").close()
if kind == "ref":
    until = time.monotonic() + 60
    while os.path.exists(sys.argv[4]) and time.monotonic() < until:
        time.sleep(0.001)
    fcntl.lockf(fd, fcntl.LOCK_SH)
time.sleep(40)
"""


def tmp_locks(user):
    """An app that was ended hard starts again: what only says that it runs
    is gone from its tmp folder at its first start, and no other file; a
    second copy, started while one runs, finds the first one's lock."""
    home = f"/home/{user}"
    top = f"{home}/apps/{APP}"
    lock = f"{top}/tmp/fg-launcher.{uid_of(user)}.pid.lock"
    res = {}
    with open(f"{WORK}/locks.sh", "w") as f:
        f.write(LOCKS_SH)
    os.chmod(f"{WORK}/locks.sh", 0o644)
    command = f"flatpak run --command=bash {APP} -c \"$(cat {WORK}/locks.sh)\" x"

    def run(what):
        return as_user(user, f"{command} {what}", timeout=120)

    # What a program leaves that was ended hard, beside its lock: put there as
    # the person, since the test's runtime makes no socket and no FIFO.
    def leave():
        return as_user(user, f"cd {top}/tmp && echo 123 > fg-number.pid && : > fg-empty.lock && "
                             "printf '         7\\n' > .X7-lock && rm -f fg-fifo.lock && mkfifo fg-fifo.lock && "
                             f"echo 2 > {home}/files/fg-target && ln -sfn {home}/files/fg-target fg-link.lock && "
                             "rm -f fg-sock && python3 -I -c 'import socket; socket.socket(socket.AF_UNIX).bind(\"fg-sock\")'")

    as_user(user, f"rm -rf {top}/tmp/fg-* {top}/tmp/.X7-lock")
    res["keep"] = run("keep")
    as_user(user, f"mkdir -p {top}/tmp/fg-sub && echo 2 > {top}/tmp/fg-sub/below.lock")
    res["killed"] = run("killed")
    res["left"] = leave()
    res["again"] = run("again")
    res["target"] = sh(f"cat {home}/files/fg-target")[1]

    # While a copy runs, a second one takes nothing away.
    scopes = f"systemctl --user list-units --type=scope --state=running --no-legend --plain 'app-flatpak-{APP}-*.scope'"
    as_user(user, f"rm -f {lock}")
    # --expand-environment=no: systemd-run would make the script's $$ a $.
    res["running"] = as_user(user, f"systemd-run --user --quiet --collect --expand-environment=no --unit=fg-locks {command} stays; "
                                   f"for i in $(seq 100); do [ -s {lock} ] && break; sleep 0.2; done; cat {lock}", timeout=120)
    res["left_running"] = leave()
    res["second"] = run("second")
    res["stopped"] = as_user(user, f"systemctl --user stop 'app-flatpak-{APP}-*.scope' fg-locks.service 2>&1; "
                                   f"for i in $(seq 100); do [ -z \"$({scopes})\" ] && break; sleep 0.2; done; {scopes}; ls {lock}")
    res["after"] = run("after")

    # .first held by a launcher that does not go on: the start waits a little
    # and goes on without removing. Then a copy that takes .ref while the
    # folder is walked: the walk ends.
    with open(f"{WORK}/hold.py", "w") as f:
        f.write(HOLD_PY)
    os.chmod(f"{WORK}/hold.py", 0o644)
    apps = f"/run/user/{uid_of(user)}/.flatpak/{APP}"
    ready = f"{home}/files/fg-held"

    def hold(kind, *more):
        return as_user(user, f"rm -f {ready}; systemd-run --user --quiet --collect --unit=fg-hold python3 -I {WORK}/hold.py "
                             f"{kind} {apps}/.{kind} {ready} {' '.join(more)}; "
                             f"for i in $(seq 100); do [ -e {ready} ] && break; sleep 0.1; done; ls {ready}")

    def let_go():
        as_user(user, f"systemctl --user stop fg-hold.service; rm -f {ready}")

    res["hold_first"] = hold("first")
    as_user(user, f"printf 2 > {lock}")
    res["held"] = as_user(user, f"timeout 20 {command} held", timeout=120)
    let_go()
    res["let_go"] = run("let-go")

    res["walk_made"] = as_user(user, f"cd {top}/tmp && python3 -I -c 'for i in range(20000): open(\"fg-walk%d.lock\" % i, \"w\").close()'")
    res["hold_ref"] = hold("ref", f"{top}/tmp/fg-walk0.lock")
    res["walk"] = run("walk")
    res["walk_left"] = sh(f"find {top}/tmp -name 'fg-walk*' | wc -l")[1]
    let_go()
    as_user(user, f"find {top}/tmp -maxdepth 1 -name 'fg-walk*' -delete")
    as_user(user, f"rm -rf {top}/tmp/fg-* {top}/tmp/.X7-lock {home}/files/fg-target")
    return res


# --- F22: what opening a socket loads (task T513) -------------------------------

def kernel_reach(user):
    """From inside an app, a netlink family whose module nothing uses
    (files/hardening): the sandbox lets an app ask netlink, so only the
    image's rule keeps the kernel from loading it."""
    # As CT10: genl's answer for a family that is not there is the control.
    probe = "genl ctrl get name nbd 2>&1; echo nbd=$?"
    res = {"module": "nbd.ko" in sh("modprobe --show-depends nbd")[1], "before": os.path.isdir("/sys/module/nbd")}
    res["inside"] = as_user(user, f"flatpak run --command=bash {APP} -c '{probe}'")
    res["after"] = os.path.isdir("/sys/module/nbd")
    return res


# --- F19: the two GTK style files (T1188, patch 0008) -------------------------

# Inside an app: what it reads of the two files, where its XDG_CONFIG_HOME
# points and at the person's own paths, whether it can write or move them, and
# what else it sees of the person's gtk-3.0.
STYLES = r"""
set -u
own=$XDG_CONFIG_HOME theirs=PERSON/config/xdg/config
for v in 3 4; do
  for at in own theirs; do
    f=${!at}/gtk-$v.0/gtk.css
    if [ -f "$f" ]; then echo "$at$v=$(<"$f")"; else echo "$at$v=absent"; fi
    if [ -f "$f" ] && { echo x >> "$f"; } 2>/dev/null; then echo "wrote=$at$v"; fi
    if [ -f "$f" ] && rm -f "$f" 2>/dev/null; then echo "removed=$at$v"; fi
  done
done
for f in "$own/gtk-3.0/bookmarks" "$theirs/gtk-3.0/bookmarks"; do [ -e "$f" ] && echo "seen=$f"; done
# The test's runtime has bash and busctl, and no ls.
shopt -s nullglob dotglob
listed=("$theirs"/gtk-3.0/*)
echo "listed=${listed[*]##*/}"
echo ran=yes
"""
# A request to the Flatpak portal, from inside an app, for a second copy of it.
STYLES_SPAWN = r"""
ay() { local s=$1 i; printf '%d' $((${#s} + 1)); for ((i = 0; i < ${#s}; i++)); do printf ' %d' "'${s:i:1}"; done; printf ' 0'; }
W='echo "$(<$XDG_CONFIG_HOME/gtk-3.0/gtk.css) $(<$XDG_CONFIG_HOME/gtk-4.0/gtk.css)" > $XDG_DATA_HOME/spawned'
busctl --user call org.freedesktop.portal.Flatpak /org/freedesktop/portal/Flatpak org.freedesktop.portal.Flatpak Spawn \
  'ayaaya{uh}a{ss}ua{sv}' $(ay /) 3 $(ay bash) $(ay -c) $(ay "$W") 0 0 0 0
SECONDS=0
until [ -s "$XDG_DATA_HOME/spawned" ] || (( SECONDS > 30 )); do :; done
echo "spawned=$(<"$XDG_DATA_HOME/spawned")"
"""


def styles(user):
    """What a new app reads of the person's two GTK style files: with none,
    with both, started as a unit, by the bus and by the Flatpak portal, and
    with a link or a file that the app put in the way, and with a link in the
    person's own settings."""
    home = f"/home/{user}"
    app = "org.rouge.Test.Ask.None"
    top = f"{home}/apps/{app}"
    theirs = f"{home}/config/xdg/config"
    res = {}
    with open(f"{WORK}/styles.sh", "w") as f:
        f.write(STYLES.replace("PERSON", home))
    with open(f"{WORK}/styles-spawn.sh", "w") as f:
        f.write(STYLES_SPAWN)
    for name in ("styles.sh", "styles-spawn.sh"):
        os.chmod(f"{WORK}/{name}", 0o644)
    command = f"flatpak run --command=bash {app} -c \"$(cat {WORK}/styles.sh)\""

    def run():
        return as_user(user, command, timeout=120)

    def at(path):
        return sh(f"cd {path} 2>/dev/null && find . -mindepth 1 -printf '%P %y %s\\n' | sort")[1]

    res["install"] = as_user(user, f"flatpak install --user -y --noninteractive rouge-test {app}", timeout=300)
    as_user(user, f"rm -rf {top} {theirs}/gtk-3.0 {theirs}/gtk-4.0 {home}/files/fg-link")
    res["permissions"] = as_user(user, f"flatpak info --show-permissions {app}")[1]
    res["none"] = run()
    res["none_config"] = at(f"{top}/config")

    as_user(user, f"mkdir -p {theirs}/gtk-3.0 {theirs}/gtk-4.0 && echo three > {theirs}/gtk-3.0/gtk.css && "
                  f"echo four > {theirs}/gtk-4.0/gtk.css && echo sftp://example/ > {theirs}/gtk-3.0/bookmarks")
    as_user(user, f"rm -rf {top}")
    res["first"] = run()
    res["first_config"] = at(f"{top}/config")
    res["theirs_after"] = sh(f"cat {theirs}/gtk-3.0/gtk.css {theirs}/gtk-4.0/gtk.css")[1]

    # Started by the bus: a service file among Flatpak's exports (the folder
    # of the person's that the bus reads; T2157), whose program is the run. It
    # takes no name, so no answer is asked for.
    services = f"{home}/config/flatpak/exports/share/dbus-1/services"
    with open(f"{WORK}/bus.sh", "w") as f:
        f.write(f"#!/bin/sh\n{command} > {home}/files/fg-styles-bus 2>&1\n")
    os.chmod(f"{WORK}/bus.sh", 0o755)
    as_user(user, f"mkdir -p {services} && printf '[D-BUS Service]\\nName=org.rouge.Test.Styles\\nExec=/bin/sh {WORK}/bus.sh\\n' "
                  f"> {services}/org.rouge.Test.Styles.service && busctl --user call org.freedesktop.DBus /org/freedesktop/DBus "
                  "org.freedesktop.DBus ReloadConfig")
    res["bus_call"] = as_user(user, "busctl --user --expect-reply=no call org.freedesktop.DBus /org/freedesktop/DBus "
                                    "org.freedesktop.DBus StartServiceByName su org.rouge.Test.Styles 0; "
                                    f"for i in $(seq 300); do grep -q ran=yes {home}/files/fg-styles-bus && break; sleep 0.2; done",
                              timeout=120)
    res["bus"] = sh(f"cat {home}/files/fg-styles-bus")[1]
    as_user(user, f"rm -f {services}/org.rouge.Test.Styles.service {home}/files/fg-styles-bus")

    # Another copy asked of the Flatpak portal by the app itself.
    res["portal"] = as_user(user, f"flatpak run --command=bash {app} -c \"$(cat {WORK}/styles-spawn.sh)\"", timeout=120)

    # What the app can put in the way, in its own config folder.
    link = f"{home}/files/fg-link"
    for name, make in (("folder_link", f"ln -s {link} gtk-4.0"), ("folder_file", "echo mine > gtk-4.0"),
                       ("file_link", f"mkdir gtk-4.0 && ln -s {link}/gtk.css gtk-4.0/gtk.css")):
        as_user(user, f"rm -rf {link} && mkdir -p {link} && cd {top}/config && rm -rf gtk-4.0 && {make}")
        res[name] = run()
        res[f"{name}_target"] = at(link)

    # The person's own file, or its folder, as a link to a place in ~/files:
    # neither path gives it (patch 0008).
    linked = f"{home}/files/fg-linked-style"
    for name, make in (("own_file_link", f"echo linked > {linked}/gtk.css && ln -sf {linked}/gtk.css gtk-4.0/gtk.css"),
                       ("own_folder_link", f"echo linked > {linked}/gtk.css && rm -rf gtk-4.0 && ln -s {linked} gtk-4.0")):
        as_user(user, f"rm -rf {top} {linked} && mkdir -p {linked} && cd {theirs} && rm -rf gtk-4.0 && mkdir gtk-4.0 && {make}")
        res[name] = run()

    as_user(user, f"rm -rf {top} {link} {linked} {theirs}/gtk-3.0 {theirs}/gtk-4.0; "
                  f"flatpak uninstall --user -y --noninteractive {app}")
    return res


# --- F20: the person's font cache is not shown (T1176, patch 0009) -------------

# Inside an app: what is in the two places Flatpak gives the person's fonts
# and their cache.
FONTS = r"""
shopt -s nullglob dotglob
cache=(/run/host/user-fonts-cache/*) fonts=(/run/host/user-fonts/*)
echo "cache=${cache[*]##*/}"
echo "fonts=${fonts[*]##*/}"
if [ -d /run/host/user-fonts-cache ]; then echo dir=yes; fi
if { echo x > /run/host/user-fonts-cache/x; } 2>/dev/null; then echo wrote=yes; fi
echo ran=yes
"""


def font_list(user):
    """What an app is shown of a person who has fonts of their own and a
    cache of them."""
    home = f"/home/{user}"
    fonts, cache = f"{home}/config/xdg/data/fonts", f"{home}/config/cache/fontconfig"
    with open(f"{WORK}/fonts.sh", "w") as f:
        f.write(FONTS)
    os.chmod(f"{WORK}/fonts.sh", 0o644)
    res = {"set_up": as_user(user, f"mkdir -p {fonts} {cache} && echo x > {fonts}/fg-font && echo x > {cache}/fg-cache")}
    res["install"] = as_user(user, f"flatpak install --user -y --noninteractive rouge-test org.rouge.Test.Ask.None",
                             timeout=300)
    res["inside"] = as_user(user, f"flatpak run --command=bash org.rouge.Test.Ask.None -c \"$(cat {WORK}/fonts.sh)\"",
                            timeout=120)
    as_user(user, f"rm -f {fonts}/fg-font {cache}/fg-cache; rmdir {fonts}; "
                  f"flatpak uninstall --user -y --noninteractive --delete-data org.rouge.Test.Ask.None")
    return res


def renamed(user):
    """org.rouge.Test.Old, ended in favour of org.rouge.Test.New."""
    home = f"/home/{user}"
    arch = sh("flatpak --default-arch")[1]
    repo = f"{WORK}/repo-dir/repo"
    old, new = "org.rouge.Test.Old", "org.rouge.Test.New"
    gpg = (f"--gpg-sign=$(GNUPGHOME={WORK}/repo-dir/gnupg gpg --batch --with-colons --list-secret-keys | "
           f"awk -F: '/^fpr:/ {{ print $10; exit }}') --gpg-homedir={WORK}/repo-dir/gnupg")
    res = {}
    for name in (old, new):
        d = f"{WORK}/ren"
        sh(f"rm -rf {d} && mkdir -p {d}/files {d}/export")
        with open(f"{d}/metadata", "w") as f:
            f.write(f"[Application]\nname={name}\nruntime={RUNTIME}/{arch}/1\nsdk={RUNTIME}/{arch}/1\ncommand=bash\n")
        res[f"export_{name}"] = sh(f"flatpak build-export {gpg} {repo} {d} stable && flatpak build-update-repo {gpg} {repo} && "
                                   f"chmod -R a+rX {repo}", timeout=300)
    res["install"] = as_user(user, f"flatpak install --user -y --noninteractive rouge-test {old}", timeout=300)
    res["old_run"] = as_user(user, f"flatpak run --command=bash {old} -c 'echo d > $XDG_DATA_HOME/d; echo c > $XDG_CACHE_HOME/c'")
    ref = f"app/{old}/{arch}/stable"
    res["end"] = sh(f"flatpak build-commit-from {gpg} --end-of-life-rebase={old}={new} --src-ref={ref} --force --update-appstream "
                    f"{repo} {ref} && flatpak build-update-repo {gpg} {repo} && chmod -R a+rX {repo}", timeout=300)
    # Flathub and Flatport are off for this step: the update asks every source
    # that is on, and here nothing answers for them. The update took 0.4 s and
    # the wait for Flathub 273 s in one run, and more than the 300 s there are
    # in another.
    res["flathub_off"] = as_user(user, "flatpak remote-modify --user --disable flathub && flatpak remote-modify --user --disable flatport")
    res["update"] = as_user(user, "flatpak update --user -y --noninteractive", timeout=300)
    res["flathub_on"] = as_user(user, "flatpak remote-modify --user --enable flathub && flatpak remote-modify --user --enable flatport")
    res["new_run"] = as_user(user, f"flatpak run --command=bash {new} -c "
                                   f"'for f in $XDG_DATA_HOME/d $XDG_CACHE_HOME/c $HOME/apps/{old}/data/d; do echo $(<$f); done; "
                                   "echo data=$XDG_DATA_HOME'")
    res["folders"] = sh(f"stat -c '%N %F' {home}/apps/{old} {home}/apps/{new}; stat -c '%n %i' {home}/apps/{new}/cache")[1]
    as_user(user, f"flatpak uninstall --user -y --noninteractive {new} {old}; rm -rf {home}/apps/{old} {home}/apps/{new}")
    return res


def delete_data(user):
    """flatpak uninstall --delete-data with our layout (review 1, item E):
    an app's whole folder goes, its record included (T756), and an entry in
    apps/ with no data folder is not an app's."""
    home = f"/home/{user}"
    res = {}
    as_user(user, f"rm -rf {home}/apps/fg-other-app/data")
    # The greedy app's folder, with a record beside its data: all of it goes.
    as_user(user, f"echo id={GREEDY} > {home}/apps/{GREEDY}/app.toml")
    res["one"] = as_user(user, f"flatpak uninstall --user -y --noninteractive --delete-data {GREEDY}")
    res["greedy_folder_left"] = os.path.exists(f"{home}/apps/{GREEDY}")
    # Data of an app that is not installed, beside its record; and folders
    # in apps/ with no data folder (fg-other-app, fg-no-data).
    as_user(user, f"mkdir -p {home}/apps/org.rouge.Gone/data {home}/apps/fg-no-data && "
                  f"echo x > {home}/apps/org.rouge.Gone/data/x && echo id=org.rouge.Gone > {home}/apps/org.rouge.Gone/app.toml && "
                  f"echo keep > {home}/apps/fg-no-data/keep")
    # Entries that are not apps' data (review 2, item 3): a name that is not
    # an app ID, with a data directory or a data file, and an app ID whose
    # data path is a link to a directory elsewhere. None is listed.
    as_user(user, f"mkdir -p {home}/apps/notes/data '{home}/apps/my notes' {home}/apps/org.rouge.Linked {home}/files/fg-linked && "
                  f"echo n > {home}/apps/notes/data/n && echo n > '{home}/apps/my notes/data' && "
                  f"echo l > {home}/files/fg-linked/l && ln -s ../../files/fg-linked {home}/apps/org.rouge.Linked/data")
    res["all"] = as_user(user, "flatpak uninstall --user -y --noninteractive --delete-data")
    res["again"] = as_user(user, "flatpak uninstall --user -y --noninteractive --delete-data")
    rc, res["after"] = sh(f"cd {home}/apps && find . -mindepth 1 | sort")
    rc, res["linked_target"] = sh(f"cat {home}/files/fg-linked/l")
    as_user(user, f"rm -rf {home}/apps/org.rouge.Gone {home}/apps/fg-no-data {home}/apps/notes '{home}/apps/my notes' "
                  f"{home}/apps/org.rouge.Linked {home}/files/fg-linked")
    return res


# --- F23: an app's own secret (T1536) -----------------------------------------

SECRETS = "org.freedesktop.impl.portal.desktop.rouge-secrets"
SECRETS_UNIT = "rouge-secrets.service"
ASKED = "--user call org.freedesktop.portal.Desktop /org/freedesktop/portal/desktop org.freedesktop.portal.Secret RetrieveSecret ha{sv} 3 0"
# The same call to the backend itself, as if from its front end.
DIRECT = (f"--user call {SECRETS} /org/freedesktop/portal/desktop org.freedesktop.impl.portal.Secret RetrieveSecret "
          f"osha{{sv}} /x {APP} 3 0")
# The portal's front end, and whether it offers this portal.
FRONT = "xdg-desktop-portal.service"
OFFERED = ("busctl --user get-property org.freedesktop.portal.Desktop /org/freedesktop/portal/desktop "
           "org.freedesktop.portal.Secret version")
# The descriptor the portal is given is the pipe to od, which ends when the
# last holder of it has closed it: after the backend's answer.
ASK_SECRET = f"busctl {ASKED} 3>&1 1>/dev/null | od -An -tx1 -v"
# A second app, which asks for nothing, and two ids that are no installed
# app's: programs of the person's in a scope named after them.
SECOND = "org.rouge.Test.Ask.None"
NO_FOLDER, BY_HAND = "org.rouge.NoFolder", "org.rouge.ByHand"
# Numbers for the scopes' names. Not the shell's `$$`: systemd-run's arguments
# are a unit's command line, where that is a plain `$`.
SCOPES = itertools.count()
LOOK = r"""
echo x > "$XDG_DATA_HOME/fg-mark" && [ -e "$XDG_DATA_HOME/fg-mark" ] && echo control=yes
shopt -s nullglob dotglob
for p in "$HOME/apps/$FLATPAK_ID/secret" "$XDG_DATA_HOME/../secret" /home/*/apps/*/secret /var/data/../secret "$HOME"/.var/app/*/secret; do
  [ -e "$p" ] && echo "found=$p"
done
rm "$XDG_DATA_HOME/fg-mark"
echo looked=yes
"""


# The portal given a full pipe, both ends of which stay open while the next
# app asks. So a backend that waits for the reader is still waiting then.
FULL_PIPE = r"""
import fcntl, json, os, subprocess, sys, time
ask, by_hand = sys.argv[1], sys.argv[2]
read, write = os.pipe()
os.set_blocking(write, False)
for size in (4096, 1):
    try:
        while True:
            os.write(write, bytes(size))
    except BlockingIOError:
        pass
os.set_blocking(write, True)
before = fcntl.fcntl(write, fcntl.F_GETFL)
subprocess.run(by_hand.replace(" 3 0", f" {write} 0"), shell=True, pass_fds=[write], timeout=60)
t = time.time()
try:
    out = subprocess.run(["flatpak", "run", "--command=bash", sys.argv[3], "-c", ask], capture_output=True,
                         text=True, timeout=10).stdout
except subprocess.TimeoutExpired:
    out = ""
print(json.dumps({"flags_kept": fcntl.fcntl(write, fcntl.F_GETFL) == before, "seconds": round(time.time() - t, 1),
                  "next": out}))
"""


def mark():
    """Where the journal ends now."""
    return sh("journalctl -n 0 --show-cursor")[1].split("cursor: ")[-1].strip()


def said(user, since):
    """The service's own lines since SINCE."""
    sh("journalctl --sync")
    return sh(f"journalctl --no-pager -o cat --after-cursor='{since}' _UID={uid_of(user)} "
              f"_SYSTEMD_USER_UNIT={SECRETS_UNIT}")[1][-600:]


def taken(out):
    """What came down the pipe (od's lines; anything else is a command's words)."""
    # The first line has lost its leading space: the output is stripped.
    od = re.compile(r" *[0-9a-f]{2}(?: +[0-9a-f]{2})* *")
    data = bytes.fromhex("".join(l for l in out.splitlines() if od.fullmatch(l)))
    return {"n": len(data), "sha": hashlib.sha256(data).hexdigest() if data else None,
            "words": "\n".join(l for l in out.splitlines() if not od.fullmatch(l))[-600:]}


def front_up(user):
    """The front end started again, and waited for until it offers the portal,
    10 s at most. It takes its bus name before it does, so the call that
    wakes it is too early."""
    t = time.time()
    as_user(user, f"systemctl --user restart {FRONT}")
    while True:
        offered = as_user(user, OFFERED)
        if offered == (0, "u 1") or time.time() - t > 10:
            return {"offered": offered, "seconds": round(time.time() - t, 2)}
        time.sleep(0.2)


def ask_as(user, app):
    return taken(as_user(user, f'flatpak run --command=bash {app} -c "{ASK_SECRET}"', timeout=240)[1])


def ask_by_hand(user, app, to=""):
    """The portal asked by a program of the person's in a scope named after
    APP, for which the front end has a desktop entry: it takes it for APP. It
    stays a second, for the front end to see whose it is."""
    give = to or "3>&1"
    return taken(as_user(user, f"systemd-run --user --scope --quiet --collect --unit=app-{app}-{next(SCOPES)}.scope "
                               f"sh -c 'busctl {ASKED} {give} 1>/dev/null; sleep 1' | od -An -tx1 -v", timeout=240)[1])


def front_knows(user, apps):
    """Desktop entries for APPS where the front end looks, and it read them."""
    uid = uid_of(user)
    run = f"/run/user/{uid}"
    entries = "".join(f"printf '[Desktop Entry]\\nType=Application\\nName=x\\nExec=true\\n' > {run}/fg-secrets/applications/{a}.desktop; "
                      for a in apps)
    return as_user(user, f"mkdir -p {run}/fg-secrets/applications {run}/systemd/user/xdg-desktop-portal.service.d && {entries}"
                         f"printf '[Service]\\nEnvironment=XDG_DATA_HOME={run}/fg-secrets\\n' > "
                         f"{run}/systemd/user/xdg-desktop-portal.service.d/90-fg-secrets.conf && "
                         "systemctl --user daemon-reload")[0], front_up(user)


def front_forgets(user):
    run = f"/run/user/{uid_of(user)}"
    return as_user(user, f"rm -r {run}/fg-secrets {run}/systemd/user/xdg-desktop-portal.service.d/90-fg-secrets.conf && "
                         "systemctl --user daemon-reload")[0], front_up(user)


def secrets_install(user, apps):
    as_user(user, f"flatpak remote-add --user --if-not-exists --gpg-import={WORK}/repo-dir/key.gpg rouge-test "
                  f"file://{WORK}/repo-dir/repo")
    return as_user(user, f"flatpak install --user -y --noninteractive --or-update rouge-test {' '.join(apps)}", timeout=900)


def secrets(user, other):
    home = f"/home/{user}"
    folder = f"{home}/apps/{APP}"
    file = f"{folder}/secret"
    # Flathub is off while the two install: the apps' runtime is not there, so
    # every source that is on is asked for it, and here nothing answers for
    # Flathub. That took 244 s in one run, and the other person's session, which
    # stays for 60 s after they left, was gone by then.
    off = [as_user(u, "flatpak remote-modify --user --disable flathub") for u in (user, other)]
    res = {"install": secrets_install(user, [APP, SECOND]), "install_other": secrets_install(other, [APP])}
    allow(user, APP)
    allow(other, APP)
    res["flathub"] = off + [as_user(u, "flatpak remote-modify --user --enable flathub") for u in (user, other)]

    def ctl(what):
        return as_user(user, f"systemctl --user {what}")

    def pid():
        return ctl(f"show -P MainPID {SECRETS_UNIT}")[1].strip()

    def on_disk():
        return sh(f"stat -c '%U %a %s %F' {file} && sha256sum {file} | cut -d' ' -f1")[1].split("\n")

    # The session is brought up as portal() does it, and starts the front end
    # and the service: both run before anything has called them.
    wants = "/usr/lib/systemd/user/graphical-session.target.wants"
    held_back = [w for w in os.listdir(wants) if w not in ("rouge-portal.service", FRONT, SECRETS_UNIT)]
    ctl(f"mask --runtime {' '.join(held_back)}")
    ctl("daemon-reload")
    ctl("stop rouge-graphical.target")
    ctl(f"stop {FRONT} {SECRETS_UNIT}")
    t = time.time()
    ctl("start rouge-graphical.target")
    while True:
        active = ctl(f"show -P ActiveState {FRONT} {SECRETS_UNIT}")[1].split()
        if active == ["active", "active"] or time.time() - t > 10:
            break
        time.sleep(0.2)
    res["session"] = {"wanted": [sh(f"readlink {wants}/{u}")[1] for u in (FRONT, SECRETS_UNIT)],
                      "active": active, "seconds": round(time.time() - t, 2)}
    res["offered"] = as_user(user, OFFERED)
    res["first"], res["again"] = ask_as(user, APP), ask_as(user, APP)
    res["file"] = on_disk()
    res["second_app"] = ask_as(user, SECOND)
    res["other_front"] = front_up(other)
    res["second_person"] = ask_as(other, APP)

    # What the app itself sees and can call. The control of each refusal is
    # in the same script or the same run.
    script = f"{WORK}/look.sh"
    with open(script, "w") as f:
        f.write(LOOK)
    os.chmod(script, 0o644)
    res["inside"] = as_user(user, f"flatpak run --command=bash {APP} -c \"$(cat {script})\"", timeout=240)
    prop = ("--object-path /org/freedesktop/portal/desktop --method org.freedesktop.DBus.Properties.Get")
    front = (f"gdbus call --session --timeout 20 --dest org.freedesktop.portal.Desktop {prop} "
             "org.freedesktop.portal.Secret version")
    back = f"gdbus call --session --timeout 20 --dest {SECRETS} {prop} org.freedesktop.impl.portal.Secret version"
    res["inside_front"] = as_user(user, f"flatpak run --command=bash {APP} -c '{front}'", timeout=240)
    res["inside_back"] = as_user(user, f"flatpak run --command=bash {APP} -c '{back}'", timeout=240)
    res["inside_back_asked"] = as_user(user, f"flatpak run --talk-name={SECRETS} --command=bash {APP} -c '{back}'", timeout=240)
    res["person_back"] = as_user(user, back)
    # The person's program calls the backend itself: only the front end is answered.
    res["direct"] = taken(as_user(user, f"busctl {DIRECT} 3>&1 1>&2 | od -An -tx1 -v")[1])

    res["known"] = front_knows(user, [NO_FOLDER, BY_HAND])
    res["no_id"] = taken(as_user(user, f"busctl {ASKED} 3>&1 1>/dev/null | od -An -tx1 -v")[1])
    res["no_folder"] = ask_by_hand(user, NO_FOLDER)
    res["no_folder_made"] = os.path.exists(f"{home}/apps/{NO_FOLDER}")

    # A full disk: the app's folder is a file system of one page, filled. The
    # service is started again, to have the mount in its view of apps.
    full = f"{home}/apps/{BY_HAND}"
    gid = pwd.getpwnam(user).pw_gid
    res["full_mount"] = sh(f"mkdir {full} && mount -t tmpfs -o size=4k,mode=700,uid={uid_of(user)},gid={gid} tmpfs {full} && "
                           f"! dd if=/dev/zero of={full}/filler bs=1024 count=8 2>/dev/null")
    ctl(f"restart {SECRETS_UNIT}")
    res["full"] = ask_by_hand(user, BY_HAND)
    res["full_left"] = sh(f"ls -A {full}")[1]
    os.remove(f"{full}/filler")
    res["full_freed"] = ask_by_hand(user, BY_HAND)

    # A full pipe is a refusal at once, and the next app is answered.
    script = f"{WORK}/full-pipe.py"
    with open(script, "w") as f:
        f.write(FULL_PIPE)
    os.chmod(script, 0o644)
    scope = (f"systemd-run --user --scope --quiet --collect --unit=app-{BY_HAND}-{next(SCOPES)}.scope "
             f"sh -c \"busctl {ASKED} 1>/dev/null; sleep 1\"")
    out = as_user(user, f"python3 -I {script} '{ASK_SECRET}' '{scope}' {APP}", timeout=240)[1]
    try:
        pipe = json.loads(out.splitlines()[0])
        pipe["next"] = taken(pipe["next"])
    except (ValueError, IndexError):
        pipe = {"out": out[-1500:]}
    res["full_pipe"] = pipe
    sh(f"umount {full} && rmdir {full}")
    res["forgotten"] = front_forgets(user)

    # The file replaced by a link to the right bytes, and cut short.
    sh(f"mv {file} {folder}/fg-kept && ln -s fg-kept {file}")
    since = mark()
    res["link"] = {"asked": ask_as(user, APP), "after": sh(f"stat -c '%F' {file}; readlink {file}")[1].split("\n"),
                   "said": said(user, since)}
    sh(f"rm {file} && cp -p {folder}/fg-kept {file} && truncate -s 10 {file}")
    since = mark()
    res["short"] = {"asked": ask_as(user, APP), "after": sh(f"stat -c %s {file}")[1], "said": said(user, since)}
    sh(f"mv {folder}/fg-kept {file}")
    res["restored_file"] = ask_as(user, APP)

    # The service ended and started again.
    before = pid()
    res["kill"] = ctl(f"kill -s KILL {SECRETS_UNIT}")
    res["killed"] = {"asked": ask_as(user, APP), "pids": [before, pid()]}
    before = pid()
    ctl(f"restart {SECRETS_UNIT}")
    res["restarted"] = {"asked": ask_as(user, APP), "pids": [before, pid()]}

    # What runs: its hardening, its view of the person's folder, its memory.
    main = pid()
    res["service"] = {
        "exposure": as_user(user, f"systemd-analyze --user security --no-pager {SECRETS_UNIT} | tail -1")[1],
        "status": sh(f"grep -E '^(NoNewPrivs|Seccomp|CapEff):' /proc/{main}/status; grep 'core file' /proc/{main}/limits")[1],
        "home": sh(f"ls -A /proc/{main}/root{home}")[1].split(),
        "memory": sh(f"grep -E '^Private_(Clean|Dirty):' /proc/{main}/smaps_rollup")[1],
        "swap": sh(f"cat /sys/fs/cgroup$(cut -d: -f3 /proc/{main}/cgroup)/memory.swap.max")[1],
    }

    # A snapshot of apps taken, the app's data deleted and the app installed
    # again (a new secret), then its folder put back from the snapshot (the old).
    snap = f"{home}/files/fg-secrets-snapshot"
    res["snapshot"] = as_user(user, f"btrfs -q subvolume snapshot {home}/apps {snap}")
    res["deleted"] = as_user(user, f"flatpak uninstall --user -y --noninteractive --delete-data {APP}")
    res["deleted_left"] = os.path.exists(folder)
    secrets_install(user, [APP])
    # The yes from before went with the app that was removed.
    allow(user, APP)
    res["reinstalled"] = ask_as(user, APP)
    res["restore"] = as_user(user, f"rm -rf {folder} && cp -a {snap}/{APP} {folder}")
    res["restored"] = ask_as(user, APP)
    as_user(user, f"rm -rf {snap}")
    res["journal"] = sh(f"journalctl -b --no-pager -o cat _UID={uid_of(user)} _SYSTEMD_USER_UNIT={SECRETS_UNIT} "
                        "| tail -40 | cut -c1-240")[1]
    return res


def secrets_signed_out(other):
    """After a start of the machine, with OTHER not signed in: their manager
    started all the same, and an app's name asked for. Nothing is written in
    the folder that is not theirs yet."""
    home = f"/home/{other}"

    def look():
        return sh(f"stat -c '%U %a %i' {home}; ls -A {home}")[1]
    res = {"manager": sh(f"systemctl start user@{uid_of(other)}.service"), "before": look()}
    res["known"] = front_knows(other, [NO_FOLDER])
    res["asked"] = ask_by_hand(other, NO_FOLDER)
    res["unit"] = as_user(other, f"systemctl --user is-active {SECRETS_UNIT}")[1]
    res["after"] = look()
    front_forgets(other)
    res["journal"] = sh(f"journalctl -b --no-pager -o cat _UID={uid_of(other)} USER_UNIT={SECRETS_UNIT} | tail -10 | cut -c1-240")[1]
    res["stop"] = sh(f"systemctl stop user@{uid_of(other)}.service")
    return res


def secrets_after(user):
    return {"manager": sh(f"systemctl start user@{uid_of(user)}.service"), "front": front_up(user),
            "app": ask_as(user, APP), "second_app": ask_as(user, SECOND)}


# --- F24: the size of one message on a bus (T1538, T1698) ----------------------

# One call of each size asked, spoken by hand: of the portal's front end on the
# session bus, of the name resolver (which anyone may call, and which holds no
# session up) on the system bus. The size is that of the whole message, and no
# program here makes such a one.
BIG = r"""
import os, socket, struct, sys

def pad(b, n):
    return b + bytes(-len(b) % n)

def message(serial, dest, path, interface, member, body=b"", signature=""):
    fields = b""
    named = [(1, "o", path), (6, "s", dest), (2, "s", interface), (3, "s", member)]
    for code, kind, value in named + ([(8, "g", signature)] if signature else []):
        fields = pad(fields, 8) + bytes([code, 1]) + kind.encode() + b"\0"
        length = bytes([len(value)]) if kind == "g" else struct.pack("<I", len(value))
        fields += length + value.encode() + b"\0"
    return pad(struct.pack("<cBBBIII", b"l", 1, 0, 1, len(body), serial, len(fields)) + fields, 8) + body

def answered(s, got):
    "The kind of the answer to the last call, or 0: the bus closed the connection."
    while True:
        while len(got) >= 16:
            body, _, fields = struct.unpack_from("<III", got, 4)
            total = (16 + fields + 7) // 8 * 8 + body
            if len(got) < total:
                break
            kind = got[1]
            del got[:total]
            if kind in (2, 3):
                return kind
        more = s.recv(65536)
        if not more:
            return 0
        got += more

bus = sys.argv[1]
for size in map(int, sys.argv[2:]):
    s = socket.socket(socket.AF_UNIX)
    s.settimeout(60)
    s.connect(os.environ["XDG_RUNTIME_DIR"] + "/bus" if bus == "session" else "/run/dbus/system_bus_socket")
    s.sendall(b"\0AUTH EXTERNAL " + str(os.getuid()).encode().hex().encode() + b"\r\n")
    assert s.recv(200).startswith(b"OK")
    s.sendall(b"BEGIN\r\n")
    got = bytearray()
    s.sendall(message(1, "org.freedesktop.DBus", "/org/freedesktop/DBus", "org.freedesktop.DBus", "Hello"))
    assert answered(s, got)
    called = (("org.freedesktop.portal.Desktop", "/org/freedesktop/portal/desktop") if bus == "session"
              else ("org.freedesktop.resolve1", "/org/freedesktop/resolve1"))
    to = (*called, "org.freedesktop.DBus.Peer", "Ping")
    rest = size - len(message(2, *to, struct.pack("<I", 0), "ay"))
    whole = message(2, *to, struct.pack("<I", rest) + bytes(rest), "ay")
    try:
        s.sendall(whole)
        said = answered(s, got)
    except (BrokenPipeError, ConnectionResetError):
        said = 0
    # On the system bus an error could be the bus's own, with nothing called.
    word = "refused" if not said else "answered" if said == 2 or bus == "session" else "error"
    print(f"{len(whole)} {word}")
"""


def message_size(user):
    script = f"{WORK}/big.py"
    with open(script, "w") as f:
        f.write(BIG)
    os.chmod(script, 0o644)
    limit = 16 * 1024 * 1024

    def pids():
        return as_user(user, "for u in dbus.service xdg-desktop-portal.service; do "
                             "systemctl --user show -P MainPID $u; done")[1].split()

    def ping():
        return as_user(user, "busctl --user call org.freedesktop.portal.Desktop /org/freedesktop/portal/desktop "
                             "org.freedesktop.DBus.Peer Ping")[0]
    res = {"ping": ping(), "before": pids()}
    res["bus"] = sh(f"tr '\\0' ' ' < /proc/{(res['before'] or ['0'])[0]}/cmdline")[1]
    res["under"] = as_user(user, f"python3 -I {script} session {limit - 1024}", timeout=240)
    res["over"] = as_user(user, f"python3 -I {script} session {limit + 1024}", timeout=240)
    res["ping_after"], res["after"] = ping(), pids()

    def system_pids():
        return sh("for u in dbus.service systemd-resolved.service; do systemctl show -P MainPID $u; done")[1].split()

    def system_ping():
        return as_user(user, "busctl --system call org.freedesktop.resolve1 /org/freedesktop/resolve1 "
                             "org.freedesktop.DBus.Peer Ping")[0]
    res["system"] = sys_ = {"ping": system_ping(), "before": system_pids()}
    sys_["under"] = as_user(user, f"python3 -I {script} system {limit - 1024}", timeout=240)
    sys_["over"] = as_user(user, f"python3 -I {script} system {limit + 1024}", timeout=240)
    sys_["ping_after"], sys_["after"] = system_ping(), system_pids()
    return res


def app_limits(user):
    """F34: what bus-app-limits-guest.py got through two apps' proxies, and
    the journal's lines about it."""
    for name in ("bus-limits-guest.py", "bus-app-limits-guest.py"):
        shutil.copyfile(f"/run/ag/{name}", f"{WORK}/{name}")
        os.chmod(f"{WORK}/{name}", 0o644)
    second = "org.rouge.Test.Ask.None"
    res = {"install": as_user(user, f"flatpak install --user -y --noninteractive rouge-test {second}", timeout=900)}
    since = sh("date '+%Y-%m-%d %H:%M:%S'")[1]
    res["said"] = as_user(user, f"python3 -I {WORK}/bus-app-limits-guest.py", timeout=240)
    sh("journalctl --sync")
    res["journal"] = [l for l in sh(f"journalctl -q -o cat --since '{since}'")[1].splitlines()
                      if "reached its limit" in l]
    res["uninstall"] = as_user(user, f"flatpak uninstall --user -y --noninteractive {second}")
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
    res["env_kept"] = as_user(user, f"flatpak run --env=GNUPGHOME=/app-set --command=bash {APP} -c 'echo GNUPGHOME=$GNUPGHOME'",
                              timeout=300)
    res["root_after"] = sorted(os.listdir(home))
    rc, res["data_on_host"] = sh(f"stat -c '%U %n' {home}/apps/{APP}/data/proof && cat {home}/apps/{APP}/data/proof; "
                                 f"cat {home}/files/fg-from-app; ls -A {home}/apps/{APP}")
    return res


def remove(user):
    """Spec 03 section 9: kill, delete the folder, uninstall, unused,
    permissions; then look for anything left that names the app."""
    home = f"/home/{user}"
    res = {"kill": as_user(user, f"flatpak kill {APP}"),
           "rm": as_user(user, f"rm -rf {home}/apps/{APP} {home}/apps/fg-other-app {home}/files/fg-from-app"),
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
    # 1. A plain directory of root's, empty: left and reported; root never
    #    removes anything by name in the user's folder.
    sh(f"btrfs subvolume delete {p} && mkdir {p}")
    res["root_dir_planted"] = look(p)
    res["root_dir"] = cycle(user, pw)
    res["root_dir_after"] = look(p)
    # 2. An empty subvolume of root's: left and reported as well.
    sh(f"rmdir {p} && btrfs subvolume create {p}")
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
    # 5. A restored snapshot of config: its nested subvolumes show as empty
    #    placeholders, which the service removes as the user and makes again.
    #    Done in a second mount of the folder's file system, gone before the
    #    sign-out. The top of the folder is immutable but for that moment.
    top = "/run/fg-top"
    mount_top = (f"mkdir -p {top} && mount --make-private -o subvolid=5 "
                 f"\"$(findmnt -n -o SOURCE {home} | sed 's/\\[.*//')\" {top}")
    rc, res["placeholder_swap"] = sh(
        f"echo x > {p}/fg-mark && {mount_top} && chattr -i {top}/home && "
        f"btrfs -q subvolume snapshot {top}/home/config {top}/.fg-restored && "
        f"mv {top}/home/config {top}/.fg-old && mv {top}/.fg-restored {top}/home/config && "
        f"chattr +i {top}/home && echo swapped")
    res["placeholder_planted"] = look(f"{top}/home/config/flatpak")
    rc, res["placeholder_entries"] = sh(f"ls -A {top}/home/config/flatpak | wc -l")
    sh(f"umount {top}")
    res["placeholder"] = cycle(user, pw)
    res["placeholder_after"] = look(p)
    res["cache_after"] = look(f"{home}/config/cache")
    rc, res["placeholder_kernel"] = sh("uname -r")
    sh(f"{mount_top} && btrfs -q subvolume delete {top}/.fg-old/flatpak {top}/.fg-old/cache {top}/.fg-old; "
       f"umount {top}; rmdir {top}")
    return res


# --- F4: a real install from Flathub (needs the network) --------------------

FLATHUB_APP = "io.mpv.Mpv"
FLATHUB_PROBE = "https://dl.flathub.org/repo/summary.idx"
# Words of Flatpak's and libcurl's errors that say the transfer, not our
# system, failed.
NET_WORDS = ["Could not resolve", "Couldn't resolve", "Couldn't connect", "Failed to connect to dl.flathub.org",
             "Failed to connect to flathub.org", "Timeout was reached",
             "timed out", "Connection reset", "Connection refused", "Server returned status 5", "HTTP/2 stream",
             "Network is unreachable", "Temporary failure in name resolution", "transfer closed", "Operation too slow",
             "While fetching", "Recv failure", "Send failure"]


def probe():
    """Can this machine reach Flathub? Name, then one HTTPS fetch, with the
    system's certificates (a certificate refused is ours, not the network)."""
    import socket
    import ssl
    import urllib.error
    import urllib.request
    host = FLATHUB_PROBE.split("/")[2]
    try:
        socket.getaddrinfo(host, 443)
    except OSError as e:
        return {"cause": "network", "detail": f"name {host}: {e}"}
    try:
        with urllib.request.urlopen(FLATHUB_PROBE, timeout=30) as r:
            r.read(1024)
            return {"cause": None, "detail": f"HTTP {r.status}"}
    except urllib.error.HTTPError as e:
        return {"cause": "flathub" if e.code >= 500 or e.code == 429 else "ours", "detail": f"HTTP {e.code}"}
    except urllib.error.URLError as e:
        if isinstance(e.reason, ssl.SSLCertVerificationError):
            return {"cause": "ours", "detail": f"certificate: {e.reason}"}
        return {"cause": "network", "detail": str(e.reason)}
    except OSError as e:
        return {"cause": "network", "detail": str(e)}


def f4(user, other):
    res = {"app": FLATHUB_APP}
    home = f"/home/{user}"
    # The users' systemd managers, as part FP's first step starts them.
    res["manager"] = manager(user)["state"]
    manager(other)
    res["probe"] = probe()
    if res["probe"]["cause"]:
        return res
    # The image's remotes are added when the session starts; wait for that.
    for _ in range(300):
        rc, st = as_user(user, "systemctl --user show -P ActiveState rouge-flatpak-remotes.service")
        if st.strip() not in ("activating", "active", "deactivating"):
            break
        time.sleep(1)
    res["remotes"] = as_user(user, "flatpak remotes --user --show-disabled --columns=name,url")
    stamp = f"{WORK}/stamp-f4"
    dirs_before = dirs_now()
    open(stamp, "w").close()
    time.sleep(1.1)
    t0 = time.time()
    res["install"] = as_user(user, f"flatpak install --user -y --noninteractive --no-related flathub {FLATHUB_APP}",
                             timeout=1800)
    res["install_seconds"] = round(time.time() - t0)
    if res["install"][0] != 0:
        res["probe_after"] = probe()
        res["net_words"] = [w for w in NET_WORDS if w in res["install"][1]]
        return res
    res["list"] = as_user(user, "flatpak list --user --app --columns=application,version,runtime,installation")
    allow(user, FLATHUB_APP)
    res["run"] = as_user(user, f"flatpak run {FLATHUB_APP} --version", timeout=300)
    res["size"] = sh(f"du -sh {home}/config/flatpak")[1]
    res["root_after"] = sorted(os.listdir(home))
    res["leaks"] = leaks(user, stamp, dirs_before)
    res["other"] = {"list": as_user(other, "flatpak list --user --columns=application"),
                    "info": as_user(other, f"flatpak info {FLATHUB_APP}"),
                    "read_folder": sh(drop(other) + ["ls", f"{home}/config/flatpak/app"])}
    res["uninstall"] = as_user(user, f"flatpak uninstall --user -y --noninteractive --delete-data {FLATHUB_APP}", timeout=600)
    return res


def main():
    os.makedirs(WORK, exist_ok=True)
    if sys.argv[1] == "f4":
        step("f4", lambda: f4(sys.argv[2], sys.argv[3]))
        print(json.dumps(OUT))
        return
    parts = {"secrets": secrets, "secrets-signed-out": secrets_signed_out, "secrets-after": secrets_after}
    if sys.argv[1] in parts:
        step(sys.argv[1], lambda: parts[sys.argv[1]](*sys.argv[2:]))
        print(json.dumps(OUT))
        return
    cmd, user, pw, other, third, third_pw = sys.argv[1:7]
    assert cmd == "all"
    without_the_images_apps()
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
    step("ask", lambda: ask(user))
    step("leaks", lambda: leaks(user, stamp, dirs_before))
    # After leaks: it writes under /var/lib/flatpak.
    step("one_flathub", lambda: one_flathub(user))
    # Before the ceiling, which mounts over /usr/share, where GIO also looks.
    step("kinds", lambda: kinds(user))
    step("session_places", lambda: session_places(user))
    step("styles", lambda: styles(user))
    step("kernel_reach", lambda: kernel_reach(user))
    step("font_list", lambda: font_list(user))
    # After leaks: both write under /var/lib (the grants), and the ceiling
    # mounts over /usr/share.
    step("scope", lambda: scope(user))
    step("portal", lambda: portal(user))
    step("mixed_open", lambda: mixed_open(user))
    step("message_size", lambda: message_size(user))
    shutil.copyfile("/run/ag/bus-limits-guest.py", f"{WORK}/bus-limits-guest.py")
    os.chmod(f"{WORK}/bus-limits-guest.py", 0o644)
    step("bus_limits", lambda: as_user(user, f"python3 -I {WORK}/bus-limits-guest.py", timeout=240))
    step("app_limits", lambda: app_limits(user))
    step("aside", lambda: aside(user))
    # Signs the user out and in again.
    step("environments", lambda: environments(user, pw))
    step("links", lambda: links(user, pw))
    step("dirs", lambda: dirs(user))
    # It gives a folder by hand to an app that declares none, which only a
    # ceiling without the question does.
    step("own_home", lambda: without_question(lambda: own_home(user)))
    step("video_decoder", lambda: video_decoder(user))
    step("ceiling", lambda: ceiling(user))
    step("kept", lambda: kept(user))
    step("service_files", lambda: service_files(user))
    # Signs the user out and in again.
    step("folders", lambda: folders(user, pw))
    # The person's manager makes the folder as it starts; `start` returns
    # when it is up.
    step("portal_folder", lambda: {"manager": sh(f"systemctl start user@{uid_of(user)}.service"),
                                   "after": sh(f"stat -c '%U %a %F' /home/{user}/config/desktop")[1]})
    step("delete_data", lambda: delete_data(user))
    # The greedy app is gone by now: it is asked about before its install.
    step("would_get", lambda: would_get(user))
    step("remove", lambda: remove(user))
    step("repair", lambda: repair(third, third_pw))
    print(json.dumps(OUT))


if __name__ == "__main__":
    main()
