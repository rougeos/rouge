#!/usr/bin/env python3
"""F14: the App Store's service, rouge-apps (task T807, os/docs/apps-service.md),
inside the booted TEST image, as root, after the Flatpak tests of the same
part, whose signed repository and helpers it uses (/run/fg/repo-dir;
flatpak-guest.py as fg.py beside this file).

    apps-service-guest.py USER

USER is signed in and has none of the repository's apps. The machine has no
network to the outside. The image is not written to: the folder of the
sources it names is stood in for with a bind mount.

Its last line is JSON: {"checks": {name: bool}, "evidence": text}.
"""
import json
import os
import re
import sys
import time
import traceback

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import fg  # noqa: E402

WORK = "/run/as"
REPO = "/run/fg/repo-dir"
APP, OTHER = "org.rouge.Test", "org.rouge.Test.Ask.None"
SOURCE, PORT = "rouge-test", 8012
REMOTES = "/usr/share/rouge/flatpak/remotes"
GRANT = f"/var/lib/rouge/flatpak/grants/{APP}"
UNIT = "rouge-apps.service"
CLIENT = r"""
import json, socket, sys, time
path, method, parameters, more = sys.argv[1], sys.argv[2], json.loads(sys.argv[3]), len(sys.argv) > 4
s = socket.socket(socket.AF_UNIX); s.connect(path)
answers, rest, start = [], b"", time.time()
try:
    s.sendall(json.dumps({"method": "io.rouge.Apps." + method, "parameters": parameters, **({"more": True} if more else {})}).encode() + b"\0")
    while piece := s.recv(65536):
        rest += piece
except OSError as e:
    answers.append({"closed": str(e)})
answers = [json.loads(a) for a in rest.split(b"\0") if a] + answers
print(json.dumps({"answers": answers, "seconds": round(time.time() - start, 1)}))
"""
# A runtime whose translations are an extension of their own, and an app on
# it, added to the test's repository.
WORDS = r"""
dir=$1 repo=$2/repo arch=$(flatpak --default-arch) r=org.rouge.Test.WordsRt
sign=(--gpg-sign="$(gpg --homedir "$2/gnupg" --batch --with-colons --list-secret-keys | awk -F: '/^fpr:/ { print $10; exit }')" --gpg-homedir="$2/gnupg")
put() { # ID METADATA BRANCH OPTIONS...
  mkdir -p "$dir/$1/files" "$dir/$1/export"; head -c 100000 /dev/urandom > "$dir/$1/files/data"; printf "$2" > "$dir/$1/metadata"
  flatpak build-export "${@:4}" "${sign[@]}" "$repo" "$dir/$1" "$3" >/dev/null
}
put $r "[Runtime]\nname=$r\nruntime=$r/$arch/1\nsdk=$r/$arch/1\n\n[Extension $r.Locale]\ndirectory=share/locale\nversion=1\nlocale-subset=true\n" 1 --runtime --files=files
put $r.Locale "[Runtime]\nname=$r.Locale\n\n[ExtensionOf]\nref=runtime/$r/$arch/1\n" 1 --runtime --files=files
put org.rouge.Test.Words "[Application]\nname=org.rouge.Test.Words\nruntime=$r/$arch/1\nsdk=$r/$arch/1\ncommand=x\n" stable
flatpak build-update-repo "${sign[@]}" "$repo" >/dev/null
chmod -R a+rX "$repo"
"""
checks, evidence = {}, []


def note(name, ok, seen):
    checks[name] = bool(ok)
    evidence.append(f"--- {name}: {'ok' if ok else 'NOT AS IT MUST BE'}\n{str(seen)[-1500:]}")


class Service:
    def __init__(self, user):
        self.user, self.uid = user, fg.uid_of(user)
        self.folder = f"/run/user/{self.uid}/rouge-apps"
        self.socket = f"{self.folder}/apps"

    def client(self, method, parameters=None, more=False):
        return f"python3 -I {WORK}/client.py {self.socket} {method} '{json.dumps(parameters or {})}'" + (" more" if more else "")

    def read(self, result):
        try:
            return json.loads(result[1].splitlines()[-1])
        except (ValueError, IndexError):
            return {"answers": [], "seconds": 0, "raw": result}

    def ask(self, method, parameters=None, more=False):
        """A call of the person's own: every answer, and how long it took."""
        return self.read(fg.as_user(self.user, self.client(method, parameters, more), timeout=180))

    def one(self, method, parameters=None):
        a = self.ask(method, parameters)["answers"]
        return (a[0].get("parameters") or {}, a[0].get("error")) if len(a) == 1 else ({}, f"{len(a)} answers")

    def show(self, what):
        return fg.as_user(self.user, f"systemctl --user show -P {what} {UNIT}")[1].strip()

    def restart(self):
        """The refusals that are logged are the first and one in a hundred."""
        fg.as_user(self.user, f"systemctl --user stop {UNIT}")
        self.mark = time.time()

    def logged(self, words):
        for _ in range(20):
            _, out = fg.sh(f"journalctl -q -o cat --since=@{int(self.mark)} _UID={self.uid} _SYSTEMD_USER_UNIT={UNIT}")
            if words in out:
                return True, out
            time.sleep(0.5)
        return False, out


def refused(result):
    """Told so, or closed with part of it or nothing said."""
    a = result.get("answers")
    return "raw" not in result and all(x.get("error") == "io.rouge.Apps.NotAllowed" or "closed" in x for x in a)


def run(user):
    s = Service(user)
    os.makedirs(WORK, exist_ok=True)
    with open(f"{WORK}/client.py", "w") as f:
        f.write(CLIENT)
    home = f"/home/{user}"

    # Its socket is the person's alone, and starts it.
    modes = fg.sh(f"stat -c '%U %a %F' {s.folder} {s.socket}")
    note("the socket is the person's alone", modes[1].splitlines() == [f"{user} 700 directory", f"{user} 600 socket"], modes)
    before = s.show("ActiveState")
    first = s.one("List")
    note("the first call starts it", before == "inactive" and s.show("ActiveState") == "active" and first[1] is None, (before, first))
    sources = {x["name"]: x for x in first[0].get("sources", [])}
    note("List names the image's sources", sources.get("flathub", {}).get("state") == "on"
         and sources["flathub"].get("catalogue_missing") == "never-fetched" and first[0].get("shared_disk") == 0, first)

    # What it sees of the person's: Flatpak's folder, which it may write, and
    # the one that names the open apps.
    pid = s.show("MainPID")
    with open(f"/proc/{pid}/status") as f:
        status = dict(line.rstrip("\n").split(":\t", 1) for line in f if ":\t" in line)
    with open(f"/proc/{pid}/mountinfo") as f:
        mounts = {x.split()[4]: x.split()[5].split(",") for x in f}

    def writable(path):
        while path not in mounts:
            path = os.path.dirname(path)
        return "rw" in mounts[path]
    can = {p: writable(p) for p in (f"{home}/config/flatpak", home, f"/run/user/{s.uid}/.flatpak", "/etc", "/usr")}
    sees = {p: os.listdir(f"/proc/{pid}/root{p}") for p in ("/home", home, f"{home}/config", f"/run/user/{s.uid}")}
    note("it runs hardened, and can write in Flatpak's folder only",
         status.get("NoNewPrivs") == "1" and status.get("Seccomp") == "2" and can.pop(f"{home}/config/flatpak") and not any(can.values()),
         (status.get("NoNewPrivs"), status.get("Seccomp"), can))
    with open(f"/proc/{pid}/environ") as f:
        env = dict(x.split("=", 1) for x in f.read().split("\0") if "=" in x)
    note("it has the image's language", env.get("LANG", "").startswith("en_US"), env.get("LANG"))
    note("it sees nothing else of the person's", list(sees.values()) == [[user], ["config"], ["flatpak"], [".flatpak"]], sees)

    # Root's own manager has no person's folder: the socket is left out, and
    # that is no failure.
    fg.sh("systemctl start user@0.service")
    m = "systemctl --user -M root@.host"
    shown = fg.sh(f"{m} show -P ActiveState -P ConditionResult -P Result rouge-apps.socket; {m} show -P Wants default.target | tr ' ' '\\n' | grep -x rouge-apps.socket; "
                  f"ls -d /run/user/0/rouge-apps; {m} --failed --plain --no-legend list-units 'rouge-apps*'")
    note("a manager with no person's folder has no socket, and nothing failed",
         shown[1].splitlines() == ["inactive", "no", "success", "rouge-apps.socket", "ls: cannot access '/run/user/0/rouge-apps': No such file or directory"], shown)

    # A source of the test's: named by the image (in its place), and there in
    # the account with its checks on.
    fg.sh(f"mkdir -p {WORK}/remotes && cp {REMOTES}/*.flatpakrepo {WORK}/remotes/")
    with open(f"{WORK}/remotes/{SOURCE}.flatpakrepo", "w") as f:
        f.write("[Flatpak Repo]\nTitle=The test\n")
    web = fg.sh(f"systemd-run --unit=as-web python3 -m http.server {PORT} --bind 127.0.0.1 -d {REPO}/repo && mount --bind {WORK}/remotes {REMOTES}")
    s.restart()
    added = fg.as_user(user, f"flatpak remote-add --user --gpg-import={REPO}/key.gpg {SOURCE} http://127.0.0.1:{PORT}/")
    evidence.append(f"--- set up\n{web}\n{added}")
    test = {"source": SOURCE}

    look = s.one("Look", {"id": APP, **test})
    note("Look says what an install would bring", look[1] is None and look[0].get("can") == "yes" and len(look[0].get("commit", "")) == 64
         and look[0].get("download", 0) > 0 and [b["id"] for b in look[0].get("brings", [])] == ["org.rouge.Test.Platform"]
         and look[0].get("permissions_missing") == "not-yet", look)
    note("an unknown app is UnknownApp", s.one("Look", {"id": "org.rouge.Nothing", **test})[1] == "io.rouge.Apps.UnknownApp", "")
    note("a source the image does not name is UnknownSource", s.one("Look", {"id": APP, "source": "elsewhere"})[1] == "io.rouge.Apps.UnknownSource", "")

    # Translations: a runtime with its languages apart, as Flathub's are.
    words = fg.sh(["bash", "-euc", WORDS, "words", f"{WORK}/words", REPO], timeout=120)
    translated = s.one("Look", {"id": "org.rouge.Test.Words", **test})[0]
    brings = {b["id"]: b.get("partial", False) for b in translated.get("brings", [])}
    note("Look says that translations come in part", brings == {"org.rouge.Test.WordsRt": False, "org.rouge.Test.WordsRt.Locale": True}, (words, translated))

    r = s.ask("Refresh", test, more=True)
    steps = [a.get("parameters", {}).get("step") for a in r["answers"]]
    note("Refresh fetches the catalogue, step by step", r["answers"] and r["answers"][-1] == {"parameters": {"step": "done", "changed": True}}
         and all(a.get("continues") for a in r["answers"][:-1]) and set(steps[:-1]) <= {"waiting", "asking", "fetching"}, r)
    path = {x["name"]: x for x in s.one("List")[0].get("sources", [])}.get(SOURCE, {}).get("catalogue", {}).get("path", "")
    note("List says where the catalogue is", path.startswith(f"{home}/config/flatpak/appstream/") and os.path.exists(f"{path}/appstream.xml.gz"), path)

    # The source falls silent in a refresh, and the service is killed in it:
    # nothing of it is left, and the next one finds the catalogue whole.
    def workers():
        return fg.sh(f"pgrep -u {user} -f '^/usr/libexec/rouge-apps/'")[1].split()
    fg.sh("systemctl kill -s STOP as-web")
    fg.as_user(user, f"systemd-run --user --quiet --unit=as-refresh {s.client('Refresh', test)}")
    time.sleep(3)
    during, main = workers(), s.show("MainPID")
    fg.sh(f"kill -9 {main}")
    time.sleep(3)
    left = [p for p in workers() if p in during]
    fg.sh("systemctl kill -s CONT as-web")
    after = {x["name"]: x for x in s.one("List")[0].get("sources", [])}.get(SOURCE, {}).get("catalogue", {}).get("path", "")
    again = s.one("Refresh", test)
    note("the service killed in a refresh leaves no process and the catalogue whole", main in during and len(during) == 2 and not left
         and after == path and os.path.exists(f"{after}/appstream.xml.gz") and again == ({"step": "done", "changed": False}, None),
         (during, main, left, after, again))

    installed = fg.as_user(user, f"flatpak install --user -y --noninteractive {SOURCE} {APP}", timeout=900)
    listed = s.one("List")[0]
    app = {a["id"]: a for a in listed.get("apps", [])}.get(APP, {})
    note("List has an app once it is installed", installed[0] == 0 and app.get("source") == SOURCE and app.get("place") == "account"
         and app.get("in_image") is False and app.get("update") is False and app.get("commit") == look[0].get("commit")
         and listed.get("shared_disk", 0) > 0, listed)
    # The runtime has bash and no sleep: it waits for a line that never comes.
    fg.as_user(user, f"systemd-run --user --quiet --unit=as-open sh -c \"sleep 600 | flatpak run --command=bash {APP} -c 'read x'\"")
    for _ in range(20):
        opened = {a["id"]: a.get("running") for a in s.one("List")[0].get("apps", [])}
        if opened.get(APP):
            break
        time.sleep(0.5)
    closed = fg.as_user(user, f"flatpak kill {APP}; systemctl --user stop as-open; sleep 1")
    after = {a["id"]: a.get("running") for a in s.one("List")[0].get("apps", [])}
    note("List says whether an app is open", app.get("running") is False and opened.get(APP) is True and after.get(APP) is False, (opened, closed, after))
    note("Look knows it is installed", s.one("Look", {"id": APP, **test})[0].get("can") == "AlreadyInstalled", "")
    access = s.one("Access", {"id": APP}), s.one("Access", {"id": OTHER})
    note("Access answers for an installed app only", access[0] == ({"id": APP, "place": "account", "access_missing": "not-yet"}, None)
         and access[1][1] == "io.rouge.Apps.UnknownApp", access)

    # Flathub: a network with nothing behind it, then none at all.
    out = {"id": "org.gnome.Maps", "source": "flathub"}
    r = s.ask("Look", out)
    note("a source that does not answer is SourceDown, in time", [a.get("error") for a in r["answers"]] == ["io.rouge.Apps.SourceDown"] and r["seconds"] < 31, r)
    routes = fg.sh("ip -4 route show default; ip -6 route show default")
    gone = fg.sh("while ip -4 route del default 2>/dev/null; do :; done; while ip -6 route del default 2>/dev/null; do :; done; ip -4 route show default; ip -6 route show default")
    r = s.ask("Look", out)
    note("no network is Offline", routes[1] != "" and gone[1] == "" and [a.get("error") for a in r["answers"]] == ["io.rouge.Apps.Offline"] and r["seconds"] < 31, (routes, gone, r))
    for line in routes[1].splitlines():
        fg.sh(f"ip {'-6' if ':' in line else '-4'} route replace {line}")

    # Who may not call. Each on a service just started: the first refusal is
    # logged.
    s.restart()
    r = s.read(fg.sh(s.client("List")))
    # The unit has a user namespace of its own, where every account but its
    # person's is "nobody": root is refused as another account.
    log = s.logged("caller refused: a process in another user's slice")
    note("root is refused", refused(r) and log[0], (r, log))

    s.restart()
    r = s.read(fg.as_user(user, f"systemd-run --user --scope --quiet --unit=app-flatpak-org.rouge.Fake-4242.scope {s.client('List')}"))
    log = s.logged("in an app's scope and in no app's sandbox")
    note("an app's scope with no sandbox is refused", refused(r) and log[0], (r, log))

    s.restart()
    box = ("bwrap --tmpfs / --ro-bind /usr /usr --ro-bind /etc /etc --ro-bind /run /run --symlink usr/bin /bin --symlink usr/lib /lib "
           "--symlink usr/lib64 /lib64 --proc /proc --dev /dev --ro-bind-data 9 /.flatpak-info")
    r = s.read(fg.as_user(user, f"echo '[Application]' | {box} {s.client('List')} 9<&0"))
    log = s.logged("in an app's sandbox and in no app's scope")
    note("a sandbox with no scope is refused", refused(r) and log[0], (r, log))

    # A real app: it does not see the socket; given the folder by root's
    # grant, it is refused as itself.
    inside = f"[ -S {s.socket} ] && echo seen; busctl --address=unix:path={s.socket} status >/dev/null 2>&1; echo rc=$?"
    plain = fg.as_user(user, f"flatpak run --command=bash {APP} -c '{inside}'")
    had = os.path.isdir(os.path.dirname(GRANT))
    os.makedirs(os.path.dirname(GRANT), exist_ok=True)
    with open(GRANT, "w") as f:
        f.write("rouge-flatpak-grant 1\nfilesystem xdg-run/rouge-apps\n")
    os.chmod(GRANT, 0o644)
    s.restart()
    given = fg.as_user(user, f"flatpak run --filesystem=xdg-run/rouge-apps --command=bash {APP} -c '{inside}'")
    log = s.logged(f"uid {s.uid} (sandbox) refused")
    os.unlink(GRANT)
    if not had:
        os.rmdir(os.path.dirname(GRANT))
    note("an app does not see the socket", plain[1].splitlines() == ["rc=1"], plain)
    note("an app that was given it is refused", given[1].splitlines() == ["seen", "rc=1"] and log[0], (given, log))
    note("the person is still answered", s.one("List")[1] is None, "")

    evidence.append(f"--- what it took (recorded, not judged)\nmemory now {s.show('MemoryCurrent')}, peak {s.show('MemoryPeak')}, tasks {s.show('TasksCurrent')}\n"
                    + fg.sh(f"journalctl -q -o cat _UID={s.uid} _SYSTEMD_USER_UNIT={UNIT} | tail -40")[1])
    evidence.append("--- left as it was\n" + str([
        fg.as_user(user, f"flatpak uninstall --user -y --noninteractive --delete-data {APP}; flatpak uninstall --user -y --noninteractive --unused; "
                         f"flatpak remote-delete --user --force {SOURCE}; systemctl --user stop {UNIT}"),
        fg.sh(f"umount {REMOTES}; systemctl stop as-web")]))


if __name__ == "__main__":
    try:
        run(sys.argv[1])
    except Exception:  # noqa: BLE001 - a check not reached is a failure, with its reason
        note("the test ran to its end", False, traceback.format_exc())
    print(json.dumps({"checks": checks, "evidence": "\n".join(evidence)[-14000:]}))
