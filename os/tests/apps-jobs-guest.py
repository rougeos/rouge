"""F14's part about what changes an app: install, update, remove, cancel and a
cut, through the App Store's service (task T516, os/docs/apps-service.md).
Called by apps-service-guest.py, with its source set up and served, and
nothing of it installed. Leaves nothing installed.

Its last check is the App Store's own controller (T1349), one script that
kit/play.bst puts into the TEST image.
"""
import json
import os
import re
import subprocess
import sys
import tempfile
import time

import fg

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import guest_lib  # noqa: E402

ONE, TWO, MAKER, LOST, SPEAKS = (f"org.rouge.Test.Jobs.{n}" for n in ("One", "Two", "Maker", "Lost", "Speaks"))
# The app that the test's own list has settings for, and one it has none for.
SET, PLAIN = "org.rouge.Test.Jobs.Set", "org.rouge.Test.Jobs.Plain"
SETTINGS = "/usr/share/rouge/flatpak/settings"
RECORDED = "org.rouge.Test.Jobs.Record"
# Each entry of an app's folder: its kind, mode and owner, whether it is a
# subvolume of its own, and whether it is marked no-copy-on-write.
LAYOUT = r"""
import fcntl, os, stat, struct, sys
for name in sorted(os.listdir(sys.argv[1])):
    path = os.path.join(sys.argv[1], name)
    st, is_marked = os.lstat(path), False
    if stat.S_ISDIR(st.st_mode):
        fd = os.open(path, os.O_RDONLY | os.O_DIRECTORY)
        is_marked = bool(struct.unpack("i", fcntl.ioctl(fd, 0x80086601, bytes(4)))[0] & 0x800000)
    print(name, stat.filemode(st.st_mode), st.st_uid, st.st_ino == 256, is_marked)
"""
RUNTIME = "org.rouge.Test.Platform"
# The Store's script (apps/app-store/test/installed.mjs), its app, and the one
# line it ends with when all went as it must.
TRIAL, TRIED = "/usr/libexec/rouge-test/store.mjs", "org.rouge.Test.Jobs.Store"
MATCHED = {"result": "matched", "install": 1, "update": 1, "remove": 1, "jobs": 3}
UNITS = ["rouge-apps-pull", "rouge-apps-place", "rouge-apps-bus"]
# Where downloading and installing run (T2605): a slice that the memory guard
# does not walk (os/memory-guard), so nothing there is paused or offered.
INSTALLS = "rougeinstall.slice"
STORE = "org.freedesktop.impl.portal.PermissionStore /org/freedesktop/impl/portal/PermissionStore org.freedesktop.impl.portal.PermissionStore"
# Follows a job until it is at one of the steps: its row, the steps it was
# seen at, and the whole list then.
WATCH = r"""
import json, socket, sys
path, job, until = sys.argv[1], sys.argv[2], sys.argv[3].split(",")
s, rest, steps, last = socket.socket(socket.AF_UNIX), b"", [], None
s.settimeout(100); s.connect(path); s.sendall(b'{"method":"com.rougeos.Apps.Watch","more":true}\0')
try:
    while piece := s.recv(65536):
        rest += piece
        while b"\0" in rest:
            message, rest = rest.split(b"\0", 1)
            last = json.loads(message)
            row = next((j for j in last["parameters"]["jobs"] if j["job"] == job), {})
            steps += [row.get("step")] if steps[-1:] != [row.get("step")] else []
            if row.get("step") in until:
                sys.exit(print(json.dumps({"row": row, "steps": steps, "jobs": last["parameters"]["jobs"]})))
except OSError as e:
    last = [last, str(e)]
print(json.dumps({"row": {}, "steps": steps, "last": last}))
"""
# Holds a Watch until its mark of the open apps is another one than the given
# one, and says that answer. "same" for each before it.
MARKS = r"""
import json, socket, sys
path, mark, s, rest = sys.argv[1], sys.argv[2], socket.socket(socket.AF_UNIX), b""
s.settimeout(60); s.connect(path); s.sendall(b'{"method":"com.rougeos.Apps.Watch","more":true}\0')
while piece := s.recv(65536):
    rest += piece
    while b"\0" in rest:
        message, rest = rest.split(b"\0", 1)
        said = json.loads(message)["parameters"]
        if said.get("open_mark") != mark:
            sys.exit(print(json.dumps(said)))
        print("same", flush=True)
"""
# One message to a socket, and whatever comes back.
SAY = r"""
import socket, sys
s = socket.socket(socket.AF_UNIX); s.settimeout(30); s.connect(sys.argv[1]); s.sendall(sys.argv[2].encode() + b"\0")
said = b""
try:
    while piece := s.recv(65536):
        said += piece
except OSError as e:
    said += str(e).encode()
print(said)
"""
# Run by a unit in the place of its program: every way to a service of the
# session's, and what each says. The last two are those of a 32-bit program:
# a 64-bit one makes them with `int 0x80`.
WAYS = r"""
import ctypes, errno, json, mmap, os, platform, signal, socket, struct
c, said = ctypes.CDLL(None, use_errno=True), {}
def tried(name, do):
    ours, its = os.pipe()
    if not (child := os.fork()):
        try:
            word = do()
        except OSError as e:
            word = errno.errorcode.get(e.errno, "?")
        os.write(its, str(word).encode()); os._exit(0)
    os.close(its); word = os.read(ours, 100).decode(); _, status = os.waitpid(child, 0)
    said[name] = word or signal.Signals(os.WTERMSIG(status)).name
def called(result, error):
    return "done" if result >= 0 else errno.errorcode.get(error, "?")
def ring():
    ctypes.set_errno(0); result = c.syscall(425, 2, ctypes.create_string_buffer(120))
    return called(result, ctypes.get_errno())
def in_32_bits(call, *arguments):
    m = mmap.mmap(-1, 4096, flags=mmap.MAP_PRIVATE | mmap.MAP_ANONYMOUS | 0x40, prot=7)
    at = ctypes.addressof(ctypes.c_char.from_buffer(m))
    # push rbx; eax, ebx, ecx, edx from the four arguments; int 0x80
    m[:12] = bytes.fromhex("5389f889f34887d1cd805bc3")
    fd = socket.socket(socket.AF_UNIX).detach()
    m[512:523] = struct.pack("<H", 1) + b"/nowhere\0"
    m[1024:1036] = struct.pack("<3I", fd, at + 512, 11)
    f = ctypes.CFUNCTYPE(ctypes.c_int, *[ctypes.c_uint] * 4)(at)
    result = f(362, fd, at + 512, 11) if call == "connect" else f(102, 3, at + 1024, 0)
    return called(result, -result)
tried("connect", lambda: socket.socket(socket.AF_UNIX).connect("/nowhere"))
tried("io_uring", ring)
if platform.machine() == "x86_64":
    tried("connect, 32 bits", lambda: in_32_bits("connect"))
    tried("socketcall, 32 bits", lambda: in_32_bits("socketcall"))
os.write(0, json.dumps(said).encode())
"""
# Adds apps to the test's repository, or newer builds of them: One has a bus
# service and opens a kind of file; Maker has a script of its maker's that
# unpacks a file that the source does not carry, and writes down what it sees;
# Lost needs a runtime that no source has; Speaks has a translation of its own,
# as its runtime has (WORDS in apps-service-guest.py).
APPS = r"""
dir=$1 repo=$2/repo version=$3 port=$4 arch=$(flatpak --default-arch); shift 4
sign=(--gpg-sign="$(gpg --homedir "$repo/../gnupg" --batch --with-colons --list-secret-keys | awk -F: '/^fpr:/ { print $10; exit }')" --gpg-homedir="$repo/../gnupg")
[ -e "$repo/maker" ] || head -c 300000 /dev/urandom > "$repo/maker"
for id; do
  case $id in *.Lost) p=org.rouge.Test.Nowhere ;; *.Speaks) p=org.rouge.Test.WordsRt ;; *) p=org.rouge.Test.Platform ;; esac
  d="$dir/$id"; rm -rf "$d"; mkdir -p "$d/files/bin" "$d/files/extra" "$d/export/share/applications" "$d/export/share/dbus-1/services"
  head -c 3000000 /dev/urandom > "$d/files/data"; echo "$version" > "$d/files/version"
  printf '[Application]\nname=%s\nruntime=%s/%s/1\nsdk=%s/%s/1\ncommand=bash\n' $id $p $arch $p $arch > "$d/metadata"
  printf '[Desktop Entry]\nType=Application\nName=%s\nExec=bash\nMimeType=text/x-as-jobs;\n' "$id" > "$d/export/share/applications/$id.desktop"
  case $id in
  *.Record)
    mkdir -p "$d/files/share/app-info/xmls"
    printf '<components version="0.8" origin="x"><component type="desktop-application"><id>%s</id><name>The Record</name><summary>x</summary></component></components>' "$id" | gzip > "$d/files/share/app-info/xmls/$id.xml.gz" ;;
  *.One) printf '[D-BUS Service]\nName=%s\nExec=/usr/bin/true\n' "$id" > "$d/export/share/dbus-1/services/$id.service" ;;
  *.Maker)
    printf '\n[Extra Data]\nname=maker\nchecksum=%s\nsize=300000\nuri=http://127.0.0.1:%s/maker\n' "$(sha256sum "$repo/maker" | cut -d' ' -f1)" "$port" >> "$d/metadata"
    cat > "$d/files/bin/apply_extra" <<'E'
#!/usr/bin/bash
for d in "$HOME" "$HOME"/* "$HOME"/*/* /home /run/user /run/user/*; do echo "$d:" "$d"/*; done > seen
[ -e "$HOME/files/as-mine" ] && echo "a file of the person's" >> seen
(exec 3<> /dev/tcp/127.0.0.1/PORT) 2> /dev/null && echo "a network" >> seen
[ -s maker ] && echo "its file" >> seen
# Long enough to be looked at from outside, for where it runs. The runtime has
# no sleep.
SECONDS=0; while ((SECONDS < 4)); do :; done
E
    sed -i "s/PORT/$port/" "$d/files/bin/apply_extra"; chmod 755 "$d/files/bin/apply_extra" ;;
  *.Speaks)
    printf '\n[Extension %s.Locale]\ndirectory=share/locale\nautodelete=true\nlocale-subset=true\n' $id >> "$d/metadata"; mkdir -p "$d/files/share/locale"
    l="$d.Locale"; rm -rf "$l"; mkdir -p "$l"/files/{en,de,fr,it}; echo Hello > "$l/files/en/x"; echo Hallo > "$l/files/de/x"
    echo Bonjour > "$l/files/fr/x"; echo Ciao > "$l/files/it/x"
    printf '[Runtime]\nname=%s.Locale\n\n[ExtensionOf]\nref=app/%s/%s/stable\n' $id $id $arch > "$l/metadata"
    flatpak build-export --runtime --files=files "${sign[@]}" "$repo" "$l" stable > /dev/null ;;
  esac
  flatpak build-export --disable-sandbox "${sign[@]}" "$repo" "$d" stable > /dev/null
done
flatpak build-update-repo "${sign[@]}" "$repo" > /dev/null
chmod -R a+rX "$repo"
"""
# A source of its own with nothing but a runtime, served beside the test's.
ELSEWHERE = r"""
key=$1/gnupg runtime=$2 repo=$1/repo/elsewhere dir=$3
sign=(--gpg-sign="$(gpg --homedir "$key" --batch --with-colons --list-secret-keys | awk -F: '/^fpr:/ { print $10; exit }')" --gpg-homedir="$key")
mkdir -p "$dir/files/share"; echo here > "$dir/files/share/here"
printf '[Runtime]\nname=%s\n' "$runtime" > "$dir/metadata"
flatpak build-export --runtime --files=files "${sign[@]}" "$repo" "$dir" 1 > /dev/null
flatpak build-update-repo "${sign[@]}" "$repo" > /dev/null
chmod -R a+rX "$repo"
"""


def settings_of_a_first_install(s, note, publish, do, install, apps, guard, starts, work):
    """A first install writes the app's settings (D446), in the unit that puts
    apps in place and behind its locks: a list of the test's own, laid over the
    image's. Leaves nothing installed."""
    user, home = s.user, f"/home/{s.user}"
    line, file = "--of-the-test", f"{home}/apps/{SET}/config/set.conf"
    with open(f"{work}/settings", "w") as f:
        f.write(f"{SET} any set.conf - {line}\n")
    os.chmod(f"{work}/settings", 0o644)
    mounted = fg.sh(f"mount --bind {work}/settings {SETTINGS}")

    def read():
        return fg.sh(f"cat {file}")[1].splitlines()

    def layout(app):
        return fg.as_user(user, f"python3 -I {work}/layout {home}/apps/{app}")[1].splitlines()

    def remove(app):
        return do("Remove", {"id": app, "installations": guard(apps().get(app, {}))})["row"].get("step")

    try:
        published = publish(1, SET, PLAIN)
        fg.as_user(user, f"rm -rf {home}/apps/{SET} {home}/apps/{PLAIN}")
        ends = [do("Install", install(app))["row"].get("step") for app in (SET, PLAIN)]
        written, owner = read(), fg.sh(f"stat -c '%U %a %F' {file}")[1]
        seen = starts(SET, "while read -r l; do echo \"$l\"; done < \"$XDG_CONFIG_HOME/set.conf\"")[1].splitlines()
        starts(PLAIN)
        ours, theirs = layout(SET), layout(PLAIN)
        note("a first install writes the app's settings, which are the person's and the app's own, in a folder like any other app's",
             mounted[0] == 0 and published[0] == 0 and ends == ["done", "done"] and written[-1:] == [line] and owner == f"{user} 600 regular file"
             and seen[-len(written):] == written and ours == theirs and any(x.startswith("reserved d") and x.endswith("True True") for x in ours)
             and fg.sh(f"test -e {home}/apps/{PLAIN}/config/set.conf")[0] == 1, (mounted, published, ends, written, owner, seen, ours, theirs))

        fg.as_user(user, f"echo mine > {file}")
        published = publish(2, SET)
        end = do("Update", {"id": SET})["row"]
        note("an update leaves the person's settings as they are", published[0] == 0 and end.get("step") == "done" and end.get("changed") is True
             and read() == ["mine"], (published, end, read()))

        ends = [remove(SET), do("Install", install(SET))["row"].get("step")]
        note("an app that is removed and installed again finds its settings as they were", ends == ["done", "done"] and read() == ["mine"], (ends, read()))
        ends = [remove(SET), remove(PLAIN)]
        fg.as_user(user, f"rm -rf {home}/apps/{SET} {home}/apps/{PLAIN}")
    finally:
        fg.sh(f"umount {SETTINGS}")
    s.restart()


def records_of_apps(s, note, publish, do, install, apps, guard, starts):
    """The record of an installed app, ~/apps/<id>/app.toml (T770). Leaves
    nothing installed."""
    user, home = s.user, f"/home/{s.user}"
    folder = f"{home}/apps/{RECORDED}"
    file = f"{folder}/app.toml"

    def record():
        return fg.sh(f"cat {file}")[1]

    def identifiers():
        return re.findall(r'^installation = "([0-9a-f]{32})"$', record(), re.M)

    def kept():
        return {a["id"]: a for a in s.one("List")[0].get("kept", [])}

    def remove():
        return do("Remove", {"id": RECORDED, "installations": guard(apps().get(RECORDED, {}))})["row"].get("step")

    def read():
        return s.one("Read", {"id": RECORDED})

    published = publish(1, RECORDED)
    fg.as_user(user, f"rm -rf {folder}")
    end = do("Install", install(RECORDED))["row"].get("step")
    first, listed = record(), apps().get(RECORDED, {})
    was = identifiers()
    note("an installed app has its record, with the identifier that List gives", published[0] == 0 and end == "done"
         and f'id = "{RECORDED}"' in first and 'state = "installed"' in first and len(was) == 1 and listed.get("installation") == was[0]
         and listed.get("has_data") == "no", (published, end, first, listed))

    paths = f"{file} $XDG_DATA_HOME/../app.toml"
    tried = starts(RECORDED, f"for f in {paths}; do [ -e $f ] && echo seen $f; done; for f in {paths}; do echo forged > $f; done 2> /dev/null; echo done")[1]
    note("an app can neither read nor change its own record", tried.splitlines() == ["done"] and record() == first, (tried, record()))

    published = publish(2, RECORDED)
    end = do("Update", {"id": RECORDED})["row"].get("step")
    note("an update keeps the identifier", published[0] == 0 and end == "done" and identifiers() == was, (published, end, record()))

    fg.as_user(user, f"mkdir -p {folder}/data; echo mine > {folder}/data/mine")
    answer = read()
    note("Read says of the one app that it has data", answer[0].get("app", {}).get("has_data") == "yes" and "kept" not in answer[0]
         and (answer[0].get("image_apps"), answer[0].get("kept_apps")) == ("known", "known") and answer[0].get("open_mark"), answer)
    # Open all through its removal, for a minute at the most.
    fg.as_user(user, f"systemd-run --user --quiet --collect --unit=as-recorded flatpak run --command=bash {RECORDED} -c 'SECONDS=0; while ((SECONDS < 60)); do :; done'")
    is_open = guest_lib.wait_for(lambda: apps().get(RECORDED, {}).get("running"), lambda on: on is True, 30)
    end = remove()
    gone, listed = record(), kept().get(RECORDED, {})
    still = read()[0].get("kept", {}).get("running"), listed.get("running")
    fg.as_user(user, "systemctl --user stop as-recorded")
    closed = guest_lib.wait_for(lambda: kept().get(RECORDED, {}).get("running"), lambda on: on is False, 30)
    note("a removed app that is still open is said to be running, until it closes", is_open and end == "done" and still == (True, True) and closed,
         (str(is_open), end, still, str(closed)))
    note("a removed app's record says so, and List gives it among the kept ones", end == "done" and 'state = "removed"' in gone and identifiers() == was
         and [b.get("installation") for b in listed.get("branches", [])] == was and listed.get("name") == "The Record" and listed.get("has_data") == "yes" and read()[0].get("kept", {}).get("has_data") == "yes" and fg.sh(f"cat {folder}/data/mine")[1] == "mine", (end, gone, listed))

    end = do("Install", install(RECORDED))["row"].get("step")
    again = identifiers()
    note("installed again it has a new identifier and is kept no longer", end == "done" and len(again) == 1 and again != was and RECORDED not in kept(), (end, record()))

    # What a power cut leaves of a removal: the record says removed, and the
    # program is there. The next start of the service finishes it.
    fg.sh(f"sed -i 's/^state = \"installed\"$/state = \"removed\"/' {file}")
    s.restart()
    cut = guest_lib.wait_for(lambda: (RECORDED in apps(), RECORDED in kept()), lambda found: found == (False, True), 30)
    note("a removal that was cut is finished at the next start", cut and fg.sh(f"cat {folder}/data/mine")[1] == "mine", (cut.state, record()))

    # One from before there were records.
    end = do("Install", install(RECORDED))["row"].get("step")
    fg.sh(f"rm -rf {file} {home}/config/flatpak/rouge-records/index.json")
    s.restart()
    # A call starts the service.
    made = guest_lib.wait_for(lambda: (apps(), record())[1], lambda text: 'state = "installed"' in text, 30)
    note("an app that was installed before there were records gets one at the start, its data as it was", end == "done" and made
         and apps().get(RECORDED, {}).get("installation") in identifiers() and fg.sh(f"cat {folder}/data/mine")[1] == "mine", (end, made.state))
    end = remove()
    fg.as_user(user, f"rm -rf {folder}")
    answer, listed = read(), kept()
    note("a kept app whose folder the person deleted is gone at once", end == "done" and RECORDED not in listed
         and (answer[1] or "").endswith(".UnknownApp"), (end, answer, listed))
    s.restart()


def changes(s, note, evidence, source, repo, work, port):
    user, home = s.user, f"/home/{s.user}"
    flat, run = f"{home}/config/flatpak", f"/run/user/{s.uid}"
    for name, text in (("watch", WATCH), ("say", SAY), ("ways", WAYS), ("apps", APPS), ("marks", MARKS), ("layout", LAYOUT), ("elsewhere", ELSEWHERE)):
        with open(f"{work}/{name}", "w") as f:
            f.write(text)

    def publish(version, *ids):
        return fg.sh(["bash", "-euo", "pipefail", f"{work}/apps", f"{work}/jobs", repo, str(version), str(port), *ids], timeout=300)

    def follow(job, *until):
        return s.read(fg.as_user(user, f"python3 -I {work}/watch {s.socket} {job} {','.join(until or ('done', 'failed', 'cancelled'))}", timeout=120))

    def begin(method, parameters=None, keep=None):
        answer, error = s.one(method, parameters, keep=keep)
        return answer.get("job") or error

    def do(method, parameters=None, keep=None):
        job = begin(method, parameters, keep)
        return {"row": {}, "error": job} if "." in str(job) else follow(job)

    def built(app):
        """The newest build in the source, while Look cannot be asked."""
        return fg.sh(f"cat {repo}/repo/refs/heads/app/{app}/$(flatpak --default-arch)/stable")[1]

    def install(app):
        look = s.one("Look", {"id": app, "source": source})[0]
        return {"id": app, "source": source, "commit": look.get("commit", "")}

    def apps():
        return {a["id"]: a for a in s.one("List")[0].get("apps", [])}

    def guard(app):
        """The whole set of its installations, as List gives them."""
        return [app.get("installation")] + [o.get("installation") for o in app.get("others", [])]

    def starts(app, script="echo it starts"):
        return fg.as_user(user, f"flatpak run --command=bash {app} -c '{script}'")

    def web(signal):
        return fg.sh(f"systemctl kill -s {signal} as-web")[0]

    def names():
        return fg.as_user(user, "busctl --user call org.freedesktop.DBus / org.freedesktop.DBus ListActivatableNames")[1]

    def halves():
        return fg.sh(f"pgrep -u {user} -f '^/usr/libexec/rouge-apps/rouge-apps --(pull|place)'")[1].split()

    def allowed(app):
        return app in fg.as_user(user, f"busctl --user call {STORE} Lookup ss as-jobs as-jobs")[1]

    def is_done(end, **more):
        return {**{"step": "done", "changed": True, "restart": False}, **more}.items() <= end["row"].items()

    # Its own updates would come in between.
    off = s.one("SetUpdates", {"on": False}, keep="set-updates")
    s.restart()
    kept = s.one("Settings", keep="settings")
    note("the setting for updates outlives the service", off == kept == ({"updates": "off"}, None), (off, kept))

    settings_of_a_first_install(s, note, publish, do, install, apps, guard, starts, work)
    records_of_apps(s, note, publish, do, install, apps, guard, starts)

    made = publish(1, ONE, TWO, MAKER)
    # As in a new account: no app of it has brought a bus service, so the bus
    # does not look for one until it is told.
    fg.as_user(user, f"rm -rf {flat}/exports/share/dbus-1; busctl --user call org.freedesktop.DBus / org.freedesktop.DBus ReloadConfig")
    before, wanted = names(), install(ONE)
    first = do("Install", wanted, keep="install")
    s.one("Watch", keep="watch-installed")
    listed, ran = apps().get(ONE, {}), starts(ONE)
    order = ["waiting", "preparing", "downloading", "installing", "done"]
    note("an app installed through the service is there, and starts", made[0] == 0 and is_done(first, by="person", kind="install", source=source, id=ONE)
         and first["steps"] == [x for x in order if x in first["steps"]] and listed.get("commit") == wanted["commit"] and listed.get("installation")
         and time.time() - listed.get("installed", 0) < 120 and ran[1] == "it starts", (made, first, listed, ran))
    note("the bus knows its service at once", ONE not in before and ONE in names(), (len(before), names()[-600:]))
    refusals = {what: s.one(method, p, keep=keep)[1] for what, method, p, keep in (
        ("again", "Install", wanted, "install-already-installed"), ("another build", "Update", {"id": ONE, "installations": ["1-1"]}, None),
        ("not there", "Remove", {"id": TWO, "installations": ["1-1"]}, None), ("ours", "Install", {**wanted, "id": "com.rougeos.Nothing"}, None),
        ("no job", "Cancel", {"job": "1-1"}, None))}
    note("what cannot be done is said at once", refusals == {what: f"com.rougeos.Apps.{e}" for what, e in (
        ("again", "AlreadyInstalled"), ("another build", "Changed"), ("not there", "NotInstalled"), ("ours", "Reserved"), ("no job", "UnknownJob"))}, refusals)

    # The maker's script runs in the second half.
    fg.as_user(user, f"echo mine > {home}/files/as-mine; systemctl --user log-level debug")
    job = begin("Install", install(MAKER))
    follow(job, "installing", "done", "failed")
    second = guest_lib.wait_for(lambda: fg.sh(f"for p in $(pgrep -u {user} -f '^/usr/libexec/rouge-apps/rouge-apps --place'); do cat /proc/$p/cgroup; done")[1], bool, 15)
    maker, seen = follow(job), starts(MAKER, "echo \"$(</app/extra/seen)\"")
    fg.as_user(user, f"rm {home}/files/as-mine; systemctl --user log-level info")
    costs = fg.sh(f"journalctl -q -o cat --since=-60 _UID={s.uid} | grep -a 'rouge-apps-.*Consumed'")[1]
    words = seen[1].splitlines()
    note("a maker's script runs shut in, and gets its file", is_done(maker) and "its file" in words and "a network" not in words
         and "a file of the person's" not in words, (maker, seen))
    mine = f"/user@{s.uid}.service/{INSTALLS}/"
    note("an app is put in place in the slice for installing", f"{mine}rouge-apps-place@" in second.state, second.state)

    # The source falls silent. In the middle of that first half: a terminal
    # installs and removes, which must not take away the lock that is held. It
    # leaves the silent source alone, or it would wait for it as well.
    since = int(time.time())
    fg.as_user(user, f"flatpak remote-add --user --gpg-import={repo}/key.gpg as-file file://{repo}/repo")

    def lock():
        return fg.sh(f"stat -c %i {flat}/repo-lock")
    web("STOP")
    job = begin("Install", {**wanted, "id": TWO, "commit": built(TWO)})
    at = follow(job, "preparing", "downloading")
    time.sleep(2)
    held = lock()
    again = begin("Install", {**wanted, "id": TWO, "commit": "0" * 64})
    begun = time.time()
    terminal = [fg.as_user(user, f"flatpak {what} --user -y --noninteractive {more}")[0] for what, more in (("install", "--no-deps --no-related as-file org.rouge.Test.Ask.None"), ("uninstall", "--no-related org.rouge.Test.Ask.None"))]
    after, terminal_took = lock(), round(time.time() - begun, 1)
    web("CONT")
    end = follow(job)
    denied = fg.sh(f"journalctl -q -o cat --since=@{since} _TRANSPORT=audit | grep -i landlock | grep -c fs.remove_file")
    note("a flatpak in a terminal does not disturb a download, nor its lock", at["row"].get("id") == TWO and held[0] == 0 and held == after
         and terminal == [0, 0] and is_done(end) and denied[1] == "0" and again == "com.rougeos.Apps.Busy", (at["row"], held, after, terminal, terminal_took, end["row"], denied, again))

    # Cancelled, and then killed, while the source is silent.
    fg.as_user(user, "flatpak remote-delete --user --force as-file")
    for app in (TWO,):
        do("Remove", {"id": app, "installations": guard(apps().get(app, {}))})
    two = install(TWO)
    web("STOP")
    job = begin("Install", two)
    follow(job, "preparing", "downloading")
    time.sleep(2)
    running, start = halves(), time.time()
    stands = fg.sh("; ".join(f"cat /proc/{pid}/cgroup /proc/{pid}/oom_score_adj" for pid in running))[1].split()
    top = f"/sys/fs/cgroup/user.slice/user-{s.uid}.slice/user@{s.uid}.service/{INSTALLS}"
    limits = fg.sh(f"cat {top}/cpu.weight {top}/memory.high {top}/memory.max")[1].split()
    note("an app is downloaded in the slice for installing, with its limits", len(running) == 1 and len(stands) == 2
         and f"{mine}rouge-apps-pull@" in stands[0] and stands[1] == "500" and limits[:1] == ["100"] and len(limits) == 3 and "max" not in limits, (running, stands, limits))
    said = s.one("Cancel", {"job": job}, keep="cancel")
    end = follow(job)
    took = time.time() - start
    left = halves()
    note("a job that is cancelled ends at once and leaves nothing", len(running) == 1 and said == ({}, None) and end["row"].get("step") == "cancelled"
         and took < 10 and not set(running) & set(left) and TWO not in apps(), (running, said, end, round(took, 1), left))
    job = begin("Install", two)
    follow(job, "preparing", "downloading")
    started = guest_lib.wait_for(halves, lambda pids: len(pids) == 1)
    time.sleep(2)  # for the kill to fall in the download; nothing is judged on it
    running = halves()
    fg.sh(f"kill -9 {s.show('MainPID')}")

    def cut():
        jobs = s.one("Watch", keep="watch-interrupted")[0].get("jobs", [])
        return halves(), jobs, [(j.get("job"), j.get("step"), j.get("error")) for j in jobs]

    # Short: a half that outlives the service may end by itself later.
    after_kill = guest_lib.wait_for(cut, lambda c: not set(running) & set(c[0]) and c[2] == [(job, "failed", "Interrupted")], 15)
    left, shown, _ = after_kill.state
    web("CONT")
    end = do("Install", two)
    note("a job that was cut is said, and the same call makes it again", len(running) == 1 and after_kill and is_done(end),
         (str(started), running, left, shown, after_kill.seconds, end))

    # An update while the app is open: two apps have something newer, and the
    # open one goes on as it was.
    open_app = f"systemd-run --user --quiet --collect --unit=as-open sh -c \"flatpak run --command=bash APP -c '{{}}' < {run}/as-line > {run}/as-said 2>&1\""

    def begin_open(app, script):
        script = script.replace("$", "\\$")
        fg.as_user(user, f"rm -f {run}/as-line {run}/as-said; mkfifo {run}/as-line; systemd-run --user --quiet --unit=as-hold sh -c 'sleep 600 > {run}/as-line'; "
                         + open_app.replace("APP", app).format(script))
        for _ in range(20):
            if apps().get(app, {}).get("running"):
                return
            time.sleep(0.5)

    def end_open():
        """Gives it its line, and what it says then."""
        fg.as_user(user, f"timeout 5 sh -c 'echo go > {run}/as-line'; systemctl --user stop as-hold")
        for _ in range(20):
            if fg.as_user(user, "systemctl --user is-active as-open")[1] != "active":
                break
            time.sleep(0.5)
        return fg.as_user(user, f"cat {run}/as-said")[1]
    begin_open(ONE, "read x; read v < /app/version; echo build $v")
    was = apps()[ONE]
    published = publish(2, ONE, TWO)
    end = do("UpdateAll")
    # The newest are listed first.
    rows = {j.get("id") or j.get("id_missing"): j for j in reversed(s.one("Watch", keep="watch-update-all")[0].get("jobs", []))}
    listed = s.one("List", keep="list-open")[0]
    now = {a["id"]: a for a in listed.get("apps", [])}
    note("UpdateAll updates what has something newer, and says what is open with the old build", published[0] == 0 and is_done(end, kind="update_all", id_missing="many", restart=True)
         and [rows.get(i, {}).get("restart") for i in (ONE, TWO)] == [True, False] and all(now[i]["commit"] != was["commit"] and now[i]["update"] is False for i in (ONE, TWO))
         and now[ONE]["restart"] is True and [o["commit"] for o in now[ONE]["open"]] == [was["commit"]] and guard(now[ONE]) == guard(was)
         and rows.get(MAKER, {}).get("kind") != "update", (end, rows, was, now))
    # A Watch held over the end of the open app (T1448).
    mark = listed.get("open_mark", "")
    fg.as_user(user, f"systemd-run --user --quiet --collect --unit=as-marks sh -c 'python3 -I {work}/marks {s.socket} {mark} > {run}/as-marks'")

    def heard(last):
        for _ in range(10):
            lines = fg.as_user(user, f"cat {run}/as-marks")[1].split("\n")
            if lines[-1].startswith(last):
                break
            time.sleep(0.5)
        return lines
    before = heard("same")
    spoke = end_open()
    said = heard("{")[-1]
    # From what the app says last to the Watch's answer, by the two files' own
    # times: well before an answer is repeated, after 7 s.
    ended_at, told_at = (float(t) for t in fg.as_user(user, f"stat -c %.3Y {run}/as-said {run}/as-marks")[1].split())
    took = round(told_at - ended_at, 3)
    evidence.append(f"--- how long after an open app's end a held Watch said so (under 3.5 s)\n{took} s")
    told = json.loads(said) if said.startswith("{") else {}
    after = s.one("List")[0]
    ended = {a["id"]: a for a in after.get("apps", [])}.get(ONE, {})
    note("a Watch and List carry one mark of the open apps, and the held Watch says another at once when the app has ended, as List then does, with the job as it was",
         mark != "" and before[-1] == "same" and told.get("open_mark") == after.get("open_mark") not in (None, mark) and ended.get("open") == []
         and ended.get("restart") is False and {j.get("id"): j for j in reversed(told.get("jobs", []))}.get(ONE) == rows.get(ONE) and took < 3.5, (mark, before, told, ended, rows, took))
    fg.as_user(user, "systemctl --user stop as-marks")
    new = starts(ONE, "read v < /app/version; echo build $v")[1]
    note("the open app keeps its build, and the next start has the new one", spoke == "build 1" and new == "build 2" and apps()[ONE]["restart"] is False, (spoke, new))

    # Removals. One of three on a runtime goes, with what was its own; the
    # last goes while it is open.
    wrote = fg.as_user(user, f"mkdir -p {home}/apps/{ONE}/data {home}/apps/{ONE}/cache {home}/config/xdg; echo mine > {home}/apps/{ONE}/data/mine; echo x > {home}/apps/{ONE}/cache/x; "
                             f"busctl --user call {STORE} SetPermission sbssas as-jobs true as-jobs {ONE} 1 yes; busctl --user call {STORE} SetPermission sbssas as-jobs true as-jobs {TWO} 1 yes; "
                             f"find {home}/config -path '*flatpak/db*' -name as-jobs; [ -e {home}/config/xdg/mimeapps.list ] && echo has-defaults; "
                             f"printf '[Default Applications]\\ntext/x-as-jobs={ONE}.desktop;{TWO}.desktop;\\n' > {home}/config/xdg/mimeapps.list")
    had = allowed(ONE)
    # A word that is none of its own, and an id that is none, first.
    errands = [fg.as_user(user, f"python3 -I {work}/say {s.folder}/bus '{m}'")[1] for m in ('"Quit"', '{"Forget":"--all"}', f'{{"Forget":"{ONE} --all"}}')]
    note("the bus unit does its own errands and no other", errands == ["b''"] * 3 and had and allowed(ONE), (errands, had, wrote))
    end = do("Remove", {"id": ONE, "installations": guard(apps()[ONE])}, keep="remove")
    files = fg.sh(f"cat {home}/apps/{ONE}/data/mine; ls {home}/apps/{ONE}; cat {home}/config/xdg/mimeapps.list")[1].splitlines()
    note("a removed app is gone with its permissions, and its data is there", is_done(end, kind="remove") and end["steps"][-2:] == ["removing", "done"] and ONE not in apps()
         and ONE not in names() and not allowed(ONE) and allowed(TWO) and files[0] == "mine" and "cache" not in files and files[-1] == f"text/x-as-jobs={TWO}.desktop;", (end, files, names()[-300:]))
    note("another app on its runtime still starts", starts(TWO)[1] == "it starts", "")
    do("Remove", {"id": MAKER, "installations": guard(apps()[MAKER])})
    begin_open(TWO, "read x; busctl --version > /dev/null && echo its runtime is there")
    end = do("Remove", {"id": TWO, "installations": guard(apps()[TWO])})
    runtimes = fg.as_user(user, "flatpak list --user --columns=application")[1].split()
    spoke = end_open()
    note("an app that is removed while it is open goes on, and its runtime with it", is_done(end) and TWO not in apps() and RUNTIME not in runtimes and spoke == "its runtime is there", (end, runtimes, spoke))

    # What the units cannot do: with their filter, and with nothing but that
    # filter taken away.
    said = {}
    for unit, how, line in [(u, "its filter", "") for u in UNITS] + [("rouge-apps-place", "no filter", "SystemCallFilter=\\n")]:
        drop = f"{run}/systemd/user/{unit}@.service.d"
        said[unit, how] = fg.as_user(user, f"mkdir -p {drop}; printf '[Service]\\n{line}ExecStart=\\nExecStart=/usr/bin/python3 -I {work}/ways\\n' > {drop}/probe.conf; systemctl --user daemon-reload; "
                                           f"python3 -I {work}/say {s.folder}/{unit.rsplit('-', 1)[1]} x; rm -r {drop}; systemctl --user daemon-reload")[1]
    ways = {k: json.loads(re.search(r"\{.*?\}", v)[0]) if "{" in v else {"?": v} for k, v in said.items()}
    place, no_filter = ways["rouge-apps-place", "its filter"], ways["rouge-apps-place", "no filter"]
    note("the second half has no way to a service, a 32-bit program's neither", set(place.values()) == {"EPERM"} and len(place) == len(no_filter) > 1
         and "EPERM" not in no_filter.values() and no_filter["connect"] == "ENOENT", ways)
    note("the first half cannot make such a socket", ways["rouge-apps-pull", "its filter"].get("connect") in ("EAFNOSUPPORT", "EPERM")
         and ways["rouge-apps-pull", "its filter"].get("io_uring") == "EPERM" and ways["rouge-apps-bus", "its filter"].get("io_uring") == "EPERM", ways)

    # Flathub does not answer, in two ways: its name is looked for in vain, or
    # its address is there and says nothing. A network device that leads
    # nowhere does both, also in a machine with a network.
    def flathub(line=""):
        # The name service looks at the file every two seconds.
        return fg.sh(f"{{ cat {work}/hosts; echo '{line}'; }} > /etc/hosts; sleep 3")
    nowhere = fg.sh("ip link add as-nowhere type dummy && ip address add 192.0.2.1/24 dev as-nowhere && ip link set as-nowhere up && resolvectl dns as-nowhere 192.0.2.53 && resolvectl domain as-nowhere '~.'")
    waited = []
    for how, line in (("its name is not found out", ""), ("its address does not answer", "192.0.2.7 dl.flathub.org")):
        flathub(line)
        silent = fg.sh("timeout 3 python3 -c 'import socket; socket.create_connection((\"dl.flathub.org\", 443))'")
        begun = time.time()
        end = do("Install", {"id": ONE, "source": source, "commit": built(ONE)})
        took, here = round(time.time() - begun, 1), fg.as_user(user, "flatpak list --user --columns=application")[1].split()
        waited.append(f"{how}: the install took {took} s")
        note(f"an app and its runtime come from their own source while another is silent: {how}", nowhere[0] == 0 and silent[0] == 124
             and is_done(end) and took < 15 and {ONE, RUNTIME} <= set(here), (nowhere, silent, took, end, here))
        do("Remove", {"id": ONE, "installations": guard(apps().get(ONE, {}))})

    # The runtime is in no source that answers, and the silent one may have it.
    made = publish(1, LOST, SPEAKS)
    lost = {"id": LOST, "source": source, "commit": built(LOST)}
    s.restart()
    job = begin("Install", lost)
    for _ in range(20):
        rows = s.one("Watch", keep="watch-waits-for")[0].get("jobs", [])
        if any("waits_for" in r for r in rows):
            break
        time.sleep(0.5)
    begun = time.time()
    s.one("Cancel", {"job": job})
    end, took = follow(job), round(time.time() - begun, 1)
    note("a job says which other source it waits for, and can be cancelled", made[0] == 0 and [(r["job"], r["step"], r.get("waits_for")) for r in rows] == [(job, "preparing", "flathub")]
         and end["row"].get("step") == "cancelled" and "waits_for" not in end["row"] and took < 10, (made, job, rows, end, took))

    # Flathub still says nothing, and a source that comes after it in the
    # order has the runtime: that one is asked after a few seconds (T1987).
    later = f"{source}-later"

    def elsewhere(runtime):
        return fg.sh(["bash", "-euo", "pipefail", f"{work}/elsewhere", repo, runtime, f"{work}/jobs/{runtime}"])

    # It is added before it has the runtime: a source that the account saw to
    # have it is asked first, and flathub would not be waited for at all.
    made_before = elsewhere("org.rouge.Test.Other")
    fg.sh(f"cp {work}/remotes/{source}.flatpakrepo {work}/remotes/{later}.flatpakrepo")
    added = fg.as_user(user, f"flatpak remote-add --user --gpg-import={repo}/key.gpg {later} http://127.0.0.1:{port}/elsewhere")
    there = elsewhere("org.rouge.Test.Nowhere")
    begun = time.time()
    end = do("Install", lost)
    took, here = round(time.time() - begun, 1), fg.as_user(user, "flatpak list --user --columns=application,origin")[1].split("\n")
    note("a silent source is passed over for a later one that has the runtime", made_before[0] == 0 and added[0] == 0 and there[0] == 0 and is_done(end) and 4 < took < 30
         and f"org.rouge.Test.Nowhere\t{later}" in here and f"{LOST}\t{source}" in here, (made_before, added, there, took, end, here))
    do("Remove", {"id": LOST, "installations": guard(apps().get(LOST, {}))})
    fg.as_user(user, f"flatpak remote-delete --user --force {later}")
    fg.sh(f"rm {work}/remotes/{later}.flatpakrepo")
    flathub("127.0.0.1 dl.flathub.org dl.flatport.org")
    fg.sh("ip link delete as-nowhere")
    begun, end = time.time(), do("Install", lost)
    note("it fails when that source does", end["row"].get("error") == "SourceDown" and "waits_for" not in end["row"] and time.time() - begun < 30, end, needs_route=True)

    # A language is added: no new build, and yet something to fetch.
    def spoken():
        """The languages of each translation that is here, as Flatpak has them."""
        said = {i: fg.as_user(user, f"flatpak info --user {i}.Locale | sed -n 's/^ *Subdirectories: *//p'")[1] for i in (SPEAKS, "org.rouge.Test.WordsRt")}
        return {i: sorted(p for p in v.replace(",", ";").split(";") if p) for i, v in said.items()}
    first, was = do("Install", install(SPEAKS)), spoken()
    quiet = apps()[SPEAKS].get("update"), do("UpdateAll")["row"].get("changed")
    fg.as_user(user, "flatpak config --user --set languages 'en;de'")
    offered, all_of_them, now = apps()[SPEAKS].get("update"), do("UpdateAll"), spoken()
    note("a language that was added comes for an app and its runtime", is_done(first) and set(map(tuple, was.values())) == {("/en",)} and quiet == (False, False)
         and offered is True and is_done(all_of_them, kind="update_all") and set(map(tuple, now.values())) == {("/de", "/en")}, (first, was, quiet, offered, all_of_them, now))
    again = apps()[SPEAKS].get("update"), do("UpdateAll")
    note("and the next round has nothing to do", again[0] is False and again[1]["row"].get("step") == "done" and again[1]["row"].get("changed") is False, again)
    fg.as_user(user, "flatpak config --user --unset languages")
    do("Remove", {"id": SPEAKS, "installations": guard(apps()[SPEAKS])})

    evidence.append(f"--- while another source is silent (recorded; the limit is 15 s)\n{waited}")

    # The App Store's own controller does one install, update and removal, as
    # the person, with the service's updates still off. It says when the first
    # build is in, and is told the second one then.
    def build_of(ref):
        return fg.sh(f"cat {repo}/repo/refs/heads/app/{ref}/$(flatpak --default-arch)/stable")[1]
    trial, said, seen = None, [], {}
    errors = tempfile.TemporaryFile("w+")
    try:
        seen["put there"] = fg.sh(f"install -m 644 {TRIAL} {work}/store.mjs")
        seen["published"] = publish(1, TRIED)
        env = {"PATH": "/usr/bin:/bin", "HOME": home, "XDG_RUNTIME_DIR": run, "DBUS_SESSION_BUS_ADDRESS": f"unix:path={run}/bus"}
        trial = subprocess.Popen(fg.drop(user) + ["systemd-run", "--user", "--wait", "--pipe", "--quiet", "--collect", "--unit=as-store",
                                                  "--property=RuntimeMaxSec=150", "--", "node", "--no-warnings", f"{work}/store.mjs",
                                                  "--f14-disposable", build_of(TRIED)],
                                 env=env, stdin=subprocess.PIPE, stdout=subprocess.PIPE, stderr=errors, text=True)
        while line := trial.stdout.readline():
            said.append(line.strip())
            if said[-1] == "ready-for-second-build":
                break
        seen["installed"] = starts(TRIED, "read v < /app/version; echo build $v")
        seen["published again"] = publish(2, TRIED)
        trial.stdin.write(f"go {build_of(TRIED)}\n")
        trial.stdin.close()
        said += trial.stdout.read().split("\n")
        trial.wait(timeout=30)
        errors.seek(0)
        seen.update(said=said[-10:], status=trial.returncode, errors=errors.read()[-1000:])
        ended = json.loads([x for x in said if x.strip()][-1])
        ok = ("ready-for-second-build" in said and seen["installed"][1] == "build 1" and trial.returncode == 0
              and ended == MATCHED and TRIED not in apps())
    except (OSError, ValueError, IndexError, subprocess.SubprocessError) as e:
        ok, seen["stopped"], seen["said"] = False, repr(e), said[-10:]
    if trial and trial.poll() is None:
        fg.as_user(user, "systemctl --user stop as-store")
        trial.kill()
    errors.close()
    seen["left over"] = fg.as_user(user, f"flatpak uninstall --user -y --noninteractive {TRIED}; rm -rf {home}/apps/{TRIED}")
    note("the App Store's own controller installs, updates and removes an app", ok, seen)

    evidence.append(f"--- what the units of a small install took (recorded, not judged)\n{costs[-1500:]}")
    fg.as_user(user, f"rm -rf {home}/apps/{ONE} {home}/apps/{TWO} {home}/apps/{MAKER} {home}/config/xdg/mimeapps.list {run}/as-line {run}/as-said; "
                     f"busctl --user call {STORE} Delete ss as-jobs as-jobs")
    s.restart()
