#!/usr/bin/env python3
"""G25's part in the guest (task T1776): a person's own language and keyboard
reach their session, the computer's hold for a person who has none, and the
image's where nobody chose any. Run as root in the TEST image, on a machine
without accounts, beside ag.py (os/tests/accounts-guest.py), whose setup screen
makes the first account. Each check is a line `check NAME: True|False ...`;
integrity.py has the list of the names.
"""

import json
import os
import subprocess
import time

import ag

KEYBOARDS = "/run/rouge/keyboard"
LIST = "/run/rouge-computer/answered.json"
PASSWORD = "g25-trial-12345"
# mia has her own; noa has none, so the computer's holds for her. All three
# differ: a language, and the layout's name in a keymap.
MIA, NOA = "mia", "noa"
OWN, COMPUTERS, IMAGES = (("fr_CH.UTF-8", "French (Switzerland)"), ("de_DE.UTF-8", "German"),
                          ("en_US.UTF-8", "English (US)"))
# What mia takes later (task T172), and what her sessions have of it: the words
# end with English, and the language that the image lacks is nowhere. The folder
# of hi_IN.UTF-8 is hi_IN.
MORE = {"more_languages": ["en_US.UTF-8", "xx_XX.UTF-8", "ko_KR.UTF-8", "hi_IN.UTF-8"], "formats": "de_CH.UTF-8"}
OF_MORE = {"LANGUAGE": "fr_CH.UTF-8:en_US.UTF-8", "PANGO_LANGUAGE": "fr_CH.UTF-8:en_US.UTF-8:ko_KR.UTF-8:hi_IN.UTF-8",
           **{f"LC_{x}": MORE["formats"] for x in ("NUMERIC", "TIME", "MONETARY", "MEASUREMENT", "PAPER", "ADDRESS", "TELEPHONE", "NAME")}}

# None of it again.
BACK = {"more_languages": [], "formats": ""}

# The shapes of Chinese characters follow the list too (T2093). English comes
# first, and Japanese or Simplified Chinese only further down; a file in Files
# has a name of characters that the two write differently.
FILES, HAN = "com.rougeos.Files", "\u76f4\u9aa8\u4eca\u4ee4.txt"
JAPANESE, CHINESE = ({"language": "en_US.UTF-8", "more_languages": [x], "formats": ""} for x in ("ja_JP.UTF-8", "zh_CN.UTF-8"))

# What the compositor's control socket answers, with the sha256 of the picture
# that follows, if one does.
ASK = r'''
import hashlib, json, os, socket, sys
rt = os.environ["XDG_RUNTIME_DIR"]
n = sorted(x for x in os.listdir(rt) if x.startswith("wayland-") and x.endswith(".control"))[0]
s = socket.socket(socket.AF_UNIX); s.settimeout(20); s.connect(os.path.join(rt, n))
s.sendall(sys.argv[1].encode() + b"\n")
f = s.makefile("rb")
r = json.loads(f.readline())
if r.get("bytes"):
    r["sha256"] = hashlib.sha256(f.read(r["bytes"])).hexdigest()
print(json.dumps(r))
'''

# The caller's own change of their account, and the answer.
CHANGE = r'''
import json, os, socket, sys
row = next(r for r in json.load(open(f"/run/rouge/accounts-list/{os.getuid()}.json"))["accounts"] if r["own"])
s = socket.socket(socket.AF_UNIX)
s.settimeout(30)
s.connect("/run/rouge/accounts-ask")
s.sendall(json.dumps({"method": "com.rougeos.Accounts.Change", "parameters": {"revision": row["revision"], **json.loads(sys.argv[1])}}).encode() + b"\0")
answer = b""
while not answer.endswith(b"\0"):
    piece = s.recv(65536)
    if not piece:
        raise SystemExit(f"closed after {answer}")
    answer += piece
answer = json.loads(answer[:-1])
row = next(r for r in json.load(open(f"/run/rouge/accounts-list/{os.getuid()}.json"))["accounts"] if r["own"])
print(json.dumps({"answer": answer, "revision": row["revision"], "row": {k: row.get(k) for k in json.loads(sys.argv[1])}}))
'''

# A program in a session: the name of the layout in the first keymap that the
# compositor gives it. Only what that takes of Wayland's wire format.
LAYOUT = r'''
import os, re, socket, struct
s = socket.socket(socket.AF_UNIX)
s.settimeout(10)
s.connect(os.environ["XDG_RUNTIME_DIR"] + "/" + os.environ["WAYLAND_DISPLAY"])
def send(thing, call, args):
    s.sendall(struct.pack("=II", thing, 8 + len(args) << 16 | call) + args)
send(1, 1, struct.pack("=I", 2))                                    # wl_display.get_registry
buf, fds = b"", []
while True:
    got, more, _, _ = socket.recv_fds(s, 65536, 8)
    if not got:
        raise SystemExit("the compositor closed the connection")
    buf, fds = buf + got, fds + list(more)
    while len(buf) >= 8 and len(buf) >= struct.unpack_from("=I", buf, 4)[0] >> 16:
        thing, word = struct.unpack_from("=II", buf)
        args, buf = buf[8:word >> 16], buf[word >> 16:]
        if (thing, word & 0xffff) == (2, 0) and args[8:16] == b"wl_seat\0":
            send(2, 0, args[:4] + args[4:16] + struct.pack("=II", 7, 3))    # wl_registry.bind, version 7
            send(3, 1, struct.pack("=I", 4))                        # wl_seat.get_keyboard
        elif (thing, word & 0xffff) == (4, 0):                      # wl_keyboard.keymap
            keymap = os.pread(fds[0], struct.unpack_from("=I", args, 4)[0], 0).decode()
            # Not a `level_name[1]`, which comes before it.
            print(re.search(r'\bname\[(?:Group)?1\]\s*=\s*"([^"]*)"', keymap)[1])
            raise SystemExit
'''


def sh(cmd, timeout=120, env=None):
    p = subprocess.run(["bash", "-c", cmd], capture_output=True, text=True, timeout=timeout,
                       env=dict(os.environ, **(env or {})))
    return p.returncode, p.stdout.strip()


def out(cmd):
    return sh(cmd)[1]


def check(name, ok, detail=""):
    print(f"check {name}: {bool(ok)} {' | '.join(str(detail).splitlines())[-400:]}", flush=True)


def wait(cond, limit):
    end = time.monotonic() + limit
    while time.monotonic() < end:
        if cond():
            return True
        time.sleep(0.1)
    return cond()


def languages(lines):
    """LANG, LANGUAGE, PANGO_LANGUAGE and what begins with LC_, of an
    environment's lines."""
    return dict(x.split("=", 1) for x in lines if x.startswith(("LANG=", "LANGUAGE=", "PANGO_LANGUAGE=", "LC_")))


def of_process(pid):
    try:
        with open(f"/proc/{pid}/environ") as f:
            return languages(f.read().split("\0"))
    except OSError:
        return None


def in_unit(pid, *units):
    try:
        with open(f"/proc/{pid}/cgroup") as f:
            return not set(units).isdisjoint(f.read().strip().split("/"))
    except OSError:
        return False


def started_anew(name, unit, how):
    """`how` ends the running unit and starts it: it has to be another run."""
    def run():
        return out(f"systemctl show -P InvocationID {unit}")

    before, done = run(), [sh(f"systemctl {x} {unit} 2>&1") for x in how]
    up = wait(lambda: out(f"systemctl is-active {unit}") == "active", 30)
    check(name, up and before and run() not in ("", before) and all(rc == 0 for rc, _ in done), (before, run(), done))


def as_person(uid):
    return f"setpriv --reuid={uid} --regid={uid} --init-groups env -i PATH=/usr/bin XDG_RUNTIME_DIR=/run/user/{uid}"


def started_by_the_bus(uid):
    """The variables of a program that the session's bus starts, as it starts an
    app that is asked for by its name. This one never takes the name."""
    run, name = f"/run/user/{uid}", "org.rouge.Test.Speaks"
    bus = f"{as_person(uid)} busctl --user call org.freedesktop.DBus / org.freedesktop.DBus"
    # The bus makes this folder itself when it starts.
    os.makedirs(f"{run}/dbus-1/services", exist_ok=True)
    with open(f"{run}/says", "w") as f:
        f.write(f"env > {run}/said.new; mv {run}/said.new {run}/said\n")
    with open(f"{run}/dbus-1/services/{name}.service", "w") as f:
        f.write(f"[D-BUS Service]\nName={name}\nExec=/bin/sh {run}/says\n")
    said = sh(f"{bus} ReloadConfig; timeout 5 {bus} StartServiceByName su {name} 0 2>&1")
    wait(lambda: os.path.exists(f"{run}/said"), 10)
    try:
        with open(f"{run}/said") as f:
            return languages(f.read().splitlines())
    except OSError as e:
        return str((e, said))


# An app in Flatpak's sandbox, from the repository of flatpak-repo.sh. Its
# runtime has a shell and no env.
APP = "org.rouge.Test.Ask.None"
IN_APP = 'while IFS= read -r -d "" x; do printf "%s\\n" "$x"; done < /proc/self/environ'


def installs_the_app(program):
    """By a person in their session, for themselves."""
    made = sh("bash /run/g25/flatpak-repo.sh /run/g25/apps 2>&1", timeout=600)
    did = [made] + [sh(f"{program} flatpak {x} 2>&1", timeout=300) for x in (
        "remote-add --user --gpg-import=/run/g25/apps/key.gpg rouge-test file:///run/g25/apps/repo",
        f"install --user -y --noninteractive rouge-test {APP}")]
    check("app_installed", all(rc == 0 for rc, _ in did), [(rc, said[-200:]) for rc, said in did])


def visit(name, user, uid, own, more=None, change=None, app=False):
    """One sign-in of `user`, with a session, and the sign-out. In each way into
    the session, and in each process it has, the language is `own`'s, with
    neither LANGUAGE nor an LC_ of any kind but `more`; and so is the keyboard.
    `change`: what they ask of their account before they sign out, in a program
    of the session: the service takes it from no other place. What is started
    after it in the same session still has the languages of the sign-in (spec
    26, section 6). `app`: whether an app in a sandbox is asked too."""
    lang, layout = own
    want = {"LANG": lang, **(more or {})}
    # Started by the person's service manager, as their programs are.
    program = f"{as_person(uid)} systemd-run --user -q --pipe --wait --expand-environment=no"

    def has(what, got):
        check(f"{name}_{what}", got == want, got)

    ok = sh(f"rouge-accounts signin {user}", env={"PASSWORD": PASSWORD})[0] == 0
    rc, said = sh(f"rouge-session start {user} 2>&1")
    check(f"{name}_signed_in", ok and rc == 0, said)
    has("manager", of_process(out(f"systemctl show -P MainPID user@{uid}.service")))
    has("program", languages(out(f"{program} env").splitlines()))
    has("compositor", of_process(out(f"systemctl show -P MainPID rouge-session@{user}.service")))
    for stack in ("login", "sshd"):
        has(stack, languages(out(f"systemd-run -q --pipe --wait -p User={user} -p PAMName={stack} env").splitlines()))
    if more:
        has("bus", started_by_the_bus(uid))
    if app:
        if sh(f"{program} flatpak info --user {APP}")[0] != 0:
            installs_the_app(program)
        rc, said = sh(f"{program} flatpak run --command=bash {APP} -c \"$IN_APP\"", env={"IN_APP": IN_APP})
        has("app", languages(said.splitlines()) if rc == 0 else (rc, said))
    # The desktop's own pieces too: the compositor hands them all of these
    # (desktop/compositor/src/shell.rs).
    seen = {}
    for pid in out(f"pgrep -u {uid}").split():
        # The way out of their apps' network and the relay beside it (T2143, T2333)
        # are the system's, under their number: they are in no session of theirs,
        # and say nothing to anybody.
        if in_unit(pid, f"rouge-apps-net@{uid}.service", f"rouge-apps-relay@{uid}.service"):
            continue
        got = of_process(pid)
        if got is not None:
            seen.setdefault(json.dumps(got, sort_keys=True), []).append(out(f"cat /proc/{pid}/comm"))
    # One that was started with an environment of its own has none.
    as_wanted = json.dumps(want, sort_keys=True)
    # Said short: what is another than wanted, and in which programs.
    others = {json.dumps({k: json.loads(e).get(k) for k in {**want, **json.loads(e)} if json.loads(e).get(k) != want.get(k)}): sorted(set(p))
              for e, p in seen.items() if e not in (as_wanted, "{}")}
    check(f"{name}_every_process", as_wanted in seen and not others, others or seen)

    # The computer's comes from a service that is asked once the desktop runs.
    given = []

    def layout_given():
        given.append(sh(f"{program} python3 -c \"$LAYOUT\" 2>&1", env={"LAYOUT": LAYOUT})[1])
        return given[-1] == layout

    check(f"{name}_layout", wait(layout_given, 15), (f"after {len(given)}", given[0], given[-1]))
    has_system = languages(out("systemctl show-environment").splitlines())
    check(f"{name}_system_same", has_system == {"LANG": IMAGES[0]}, has_system)
    if change:
        rc, said = sh(f"{program} python3 -I -c \"$CHANGE\" '{json.dumps(change)}' 2>&1", env={"CHANGE": CHANGE})
        try:
            took = json.loads(said)
            ok = took["answer"] == {"parameters": {"revision": took["revision"]}} and took["row"] == {k: v or None for k, v in change.items()}
        except (ValueError, KeyError):
            ok = False
        check(f"{name}_changes", ok, (rc, said))
        has("after_change", languages(out(f"{program} env").splitlines()))
    rc, said = sh(f"rouge-accounts signout {user}")
    check(f"{name}_signed_out", rc == 0 and wait(lambda: sh("systemctl -q is-active rouge-greeter")[0] == 0, 30), said)


# The whole screen, to a file.
KEEP = r'''
import json, os, socket, sys
rt = os.environ["XDG_RUNTIME_DIR"]
s = socket.socket(socket.AF_UNIX); s.settimeout(20)
s.connect(os.path.join(rt, sorted(x for x in os.listdir(rt) if x.startswith("wayland-") and x.endswith(".control"))[0]))
s.sendall(b'{"cmd":"picture"}\n')
f = s.makefile("rb")
r = json.loads(f.readline())
with open(sys.argv[1], "wb") as out:
    out.write(f.read(r["bytes"]))
'''


def shapes(user, uid, name, alone):
    """Two pictures of the list of files in a window of Files, on a folder that
    holds the one file: as the session has it, and then with `alone` as the one
    language that Files' text has (T2093). Each is a digest of the picture, or
    None. The words of the window stay English in both."""
    program = f"{as_person(uid)} systemd-run --user -q --pipe --wait --expand-environment=no"
    home = out(f"getent passwd {user} | cut -d: -f6")
    folder, unit = f"{home}/files/han", f"app-{FILES}.service"
    drop = f"/run/user/{uid}/systemd/user/{unit}.d"

    def control(ask):
        said = sh(f"{program} python3 -I -c \"$ASK\" '{json.dumps(ask)}' 2>&1", env={"ASK": ASK})[1]
        try:
            return json.loads(said.splitlines()[-1])
        except (ValueError, IndexError):
            return {}

    def windows():
        return [w for w in control({"cmd": "windows"}).get("windows", []) if w.get("app_id") == FILES]

    def picture():
        """The window's list, once it has come to rest."""
        wait(lambda: len(windows()) == 1 and windows()[0].get("width"), 40)
        if len(windows()) != 1:
            return None, windows()
        w = windows()[0]
        # The whole window: the pictures that must be alike are of one session,
        # and nothing but the letters of the name tells them apart.
        rect = [w["x"], w["y"], w["width"], w["height"]]
        last = None
        for _ in range(30):
            time.sleep(1)
            now = control({"cmd": "picture", "rect": rect}).get("sha256")
            if now and now == last:
                return now, rect
            last = now
        return None, rect

    def shot(label):
        sh(f"{program} systemctl --user stop {unit} 'app-com.rougeos.Demo@*.service' 'app-com.rougeos.Tasks@*.service' 2>&1")
        # With nothing kept from the last window, this one is like it.
        sh(f"{program} rm -rf {home}/apps/{FILES}/data 2>&1")
        sh(f"{program} systemctl --user start {unit} 2>&1")
        rc, said = sh(f"{program} gdbus call --session --timeout 30 --dest {FILES} --object-path /{FILES.replace('.', '/')} "
                      f"--method org.freedesktop.Application.Open \"['file://{folder}']\" '@a{{sv}} {{}}' 2>&1")
        got, rect = picture()
        # The screen as it was, for whoever reads the result.
        kept = f"{os.path.dirname(os.path.abspath(__file__))}/{name}-{'alone' if 'alone' in label else 'session'}.png"
        at = f"/run/user/{uid}/t2093.png"
        sh(f"{program} python3 -I -c \"$KEEP\" {at} 2>&1 && mv {at} {kept}", env={"KEEP": KEEP})
        print(f"{name}, {label}: open rc {rc} {said[-200:]}; picture {got} of {rect}", flush=True)
        return got

    sh(f"{program} mkdir -p {folder} 2>&1")
    # A time of its own would be another word in the list each day.
    sh(f"{program} touch -d 2020-01-02T03:04:05Z {folder}/{HAN} 2>&1")
    listed = shot("as the session has it")
    os.makedirs(drop, exist_ok=True)
    with open(f"{drop}/t2093.conf", "w") as f:
        f.write(f"[Service]\nEnvironment=PANGO_LANGUAGE={alone}\n")
    sh(f"{program} systemctl --user daemon-reload")
    one = shot(f"with {alone} alone")
    os.unlink(f"{drop}/t2093.conf")
    sh(f"{program} systemctl --user daemon-reload; {program} systemctl --user stop {unit}")
    return listed, one


def shapes_visit(name, user, uid, language, change=None):
    """A session of `user`, in which Files shows the Han name (see `shapes`);
    `change` is what they ask of their account before they sign out."""
    program = f"{as_person(uid)} systemd-run --user -q --pipe --wait --expand-environment=no"
    ok = sh(f"rouge-accounts signin {user}", env={"PASSWORD": PASSWORD})[0] == 0
    rc, said = sh(f"rouge-session start {user} 2>&1")
    check(f"{name}_signed_in", ok and rc == 0, said)
    got = languages(out(f"{program} env").splitlines())
    check(f"{name}_listed", got.get("PANGO_LANGUAGE") == f"en_US.UTF-8:{language}", got)
    pictures = shapes(user, uid, name, language)
    check(f"{name}_shapes", pictures[0] and pictures[0] == pictures[1], pictures)
    if change:
        rc, said = sh(f"{program} python3 -I -c \"$CHANGE\" '{json.dumps(change)}' 2>&1", env={"CHANGE": CHANGE})
        check(f"{name}_changes", rc == 0 and '"parameters"' in said, (rc, said))
    rc, said = sh(f"rouge-accounts signout {user}")
    check(f"{name}_signed_out", rc == 0 and wait(lambda: sh("systemctl -q is-active rouge-greeter")[0] == 0, 30), said)
    return pictures[0]


def screen(name, own):
    """The sign-in screen's language."""
    got = of_process(out("systemctl show -P MainPID rouge-greeter.service"))
    check(name, got == {"LANG": own[0]}, got)


def files():
    return {n: (open(f"{KEYBOARDS}/{n}").read(), os.stat(f"{KEYBOARDS}/{n}").st_ino) for n in sorted(os.listdir(KEYBOARDS))}


def kept():
    try:
        with open(LIST) as f:
            return json.load(f)["kept"]
    except (OSError, ValueError, KeyError):
        return {}


def main():
    ag.first_setup_user()
    s = ag.SetupScreen()
    made = s.create(PASSWORD, user=MIA, name="Mia", language=OWN[0], layout="ch", variant="fr").get("answer"), s.ask({"op": "confirm"})
    s.close()
    check("first_account", made == ("key", {"answer": "done"}), made)
    rc, said = sh(f"rouge-accounts create {NOA} --admin --size 1G", env={"NEWPASSWORD": PASSWORD})
    check("second_account", rc == 0, said)
    mia, noa = out(f"id -u {MIA}"), out(f"id -u {NOA}")
    before, st, sf = files(), os.stat(KEYBOARDS), os.stat(f"{KEYBOARDS}/{mia}.json")
    check("one_file", {n: text for n, (text, _) in before.items()} == {f"{mia}.json": '{"layout":"ch","variant":"fr"}'}, before)
    modes = (oct(st.st_mode & 0o7777), st.st_uid, oct(sf.st_mode & 0o7777), sf.st_uid)
    check("file_modes", modes == ("0o755", 0, "0o644", 0), modes)

    # Nobody chose anything for the computer yet.
    wait(lambda: sh("systemctl -q is-active rouge-greeter")[0] == 0, 30)
    screen("screen_image", IMAGES)
    visit("noa_image", NOA, noa, IMAGES)
    visit("mia_image", MIA, mia, OWN)

    # From here the computer has its own, and the account service is not told.
    call = "busctl --timeout=20 call org.freedesktop.locale1 /org/freedesktop/locale1 org.freedesktop.locale1"
    said = [sh(f"{call} {x} 2>&1") for x in (f"SetLocale asb 1 LANG={COMPUTERS[0]} false", "SetX11Keyboard ssssbb de '' '' '' true false")]
    chosen = {"language": COMPUTERS[0], "keyboard": {"layout": "de", "variant": ""}}
    check("computer_chosen", wait(lambda: kept() == chosen, 20) and all(rc == 0 for rc, _ in said), (said, kept()))
    started_anew("screen_anew", "rouge-greeter", ("restart",))
    screen("screen_computer", COMPUTERS)
    visit("mia_computer", MIA, mia, OWN, change=MORE)
    screen("screen_after_mia", COMPUTERS)
    visit("noa_computer", NOA, noa, COMPUTERS)

    # The other languages and the formats that she took in her last session hold
    # from this one, and nothing of them is left in the one after she has given
    # them back.
    visit("mia_more", MIA, mia, OWN, OF_MORE, change=BACK, app=True)
    visit("mia_back", MIA, mia, OWN, change=JAPANESE, app=True)
    japanese = shapes_visit("mia_japanese", MIA, mia, "ja_JP.UTF-8", CHINESE)
    chinese = shapes_visit("mia_chinese", MIA, mia, "zh_CN.UTF-8")
    check("shapes_differ", japanese and chinese and japanese != chinese, (japanese, chinese))

    check("file_after_visits", files() == before, files())
    started_anew("service_anew", "rouge-accounts", ("stop", "start"))
    check("file_after_service", wait(lambda: sh("rouge-accounts ping")[0] == 0, 30) and files() == before, files())
    rc, said = sh(f"rouge-accounts wipe {MIA}")
    check("file_wiped", rc == 0 and files() == {}, (said, files()))
    check("finished", True)


main()
