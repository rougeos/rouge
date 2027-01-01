#!/usr/bin/python3
"""The test of rouge-answers, inside the guest (os/services/answers/README.md;
task T1733). Run as root by os/tests/accounts.py, part AN, on the TEST image.

    answers-guest.py first    makes the accounts an1, an2 and an3, signs the
                              first two in, and runs AN1 to AN5, and AN9
    answers-guest.py apps     (after `first`) AN8, with rouge-apps and a small
                              signed repository (flatpak-repo.sh, beside this
                              file), served to this machine alone
    answers-guest.py saves N  (after `first`) as an1, saves yes and no in turn
                              for ever, in the background; ends after N with
                              the last revision that was answered. The machine
                              is then cut
    answers-guest.py second REVISION
                              after the cut: AN6, and AN7 with an4, a new
                              account with the number that an3 had
    answers-guest.py call METHOD PARAMETERS
                              (as anybody) one call; prints the reply
    answers-guest.py boxed METHOD PARAMETERS
                              (as a person) the same, in a sandbox of an app
    answers-guest.py loop     (as an1) the saves
    answers-guest.py pair REVISION
                              (as an1) two switches at the same moment, both
                              drawn at REVISION; prints both replies
    answers-guest.py told REVISION
                              (as an1) fifty saves from REVISION on, and what
                              the person's file in /run says at each reply
    answers-guest.py five     (as an1) a fifth connection beside four that say
                              nothing, and one more after them
    answers-guest.py job METHOD PARAMETERS
                              (as an1) a change by rouge-apps, to its end

Prints one JSON object on its last line: {"results": [[id, passed, evidence],
...]}. A result passes only when every one of its checks ran and held.
"""
import json
import os
import pwd
import re
import socket
import subprocess
import sys
import threading
import time

SOCKET = "/run/rouge-answers/answers"
STATE = "/var/lib/rouge/area/services/rouge-answers"
CHANGED = "/run/rouge/answers"
UNIT = "rouge-answers.service"
MASK = "/run/systemd/user/rouge-apps.service"
ME = os.path.abspath(__file__)
PASSWORD = "an-Tested-7713"
APP, OTHER = "org.example.Maps", "org.example.Chat"
CHECKS = {
    "AN1": ["starts", "user", "capabilities", "locks", "threads", "state", "limit"],
    "AN2": ["first", "saved", "other-none", "other-all", "other-own", "once", "stale", "forgotten", "kept", "links"],
    "AN3": ["nobody-reads", "together", "fifth", "other-served", "stopped", "socket-stays"],
    "AN4": ["person", "root", "system", "sandbox"],
    "AN5": ["closed", "opened", "held", "opened-again", "after"],
    "AN6": ["read", "not-older", "whole", "no-leftover", "on"],
    "AN7": ["gone", "same-number", "none", "file"],
    "AN8": ["installed", "said", "removed", "reinstalled", "kept", "outside", "inside"],
    "AN9": ["before-reply", "own-only", "refused", "started-again", "full", "gone"],
}
done = {}


def note(tid, key, good, line):
    assert key in CHECKS[tid], (tid, key)
    done.setdefault(tid, {})[key] = (bool(good), str(line))
    print(f"{tid} {key} {'ok' if good else 'FAIL'}: {line}", file=sys.stderr, flush=True)


def results(ids):
    out = []
    for tid in ids:
        seen = done.get(tid, {})
        lines = [("" if seen[k][0] else "FAIL: ") + f"[{k}] {seen[k][1]}" if k in seen else f"FAIL: [{k}] not reached" for k in CHECKS[tid]]
        out.append([tid, all(k in seen and seen[k][0] for k in CHECKS[tid]), "\n".join(lines)])
    print(json.dumps({"results": out}))


def sh(cmd, timeout=90, env=None):
    try:
        r = subprocess.run(cmd, shell=True, capture_output=True, text=True, timeout=timeout, env={**os.environ, **(env or {})})
    except subprocess.TimeoutExpired:
        return 124, f"{cmd}: did not end in {timeout} s"
    return r.returncode, (r.stdout + r.stderr).strip()


def must(cmd, env=None):
    rc, out = sh(cmd, env=env)
    if rc != 0:
        raise RuntimeError(f"{cmd}: {rc}: {out[-600:]}")
    return out


def once(method, parameters, path=SOCKET, interface="com.rougeos.Answers"):
    """The reply on one connection, or None when it ends without one."""
    s = socket.socket(socket.AF_UNIX)
    s.settimeout(100)
    s.connect(path)
    buf = b""
    try:
        s.sendall(json.dumps({"method": f"{interface}.{method}", "parameters": parameters}).encode() + b"\0")
        while not buf.endswith(b"\0"):
            b = s.recv(65536)
            if not b:
                return None
            buf += b
    except (ConnectionResetError, BrokenPipeError):
        return None
    return json.loads(buf[:-1])


def call(method, parameters):
    """The reply; a connection that ends without one is tried again."""
    end = time.monotonic() + 15
    while True:
        r = once(method, parameters)
        if r is not None:
            return r
        if time.monotonic() > end:
            return {"closed": True}
        time.sleep(0.1)


def run_as(prefix, how, method, parameters):
    rc, out = sh(f"{prefix} /usr/bin/python3 -I {ME} {how} {method} '{json.dumps(parameters)}'")
    try:
        return json.loads(out.splitlines()[-1])
    except (ValueError, IndexError):
        return {"rc": rc, "out": out[-400:]}


def person(user, method, how="call", unit="", **parameters):
    """A call by a program in a unit of the person's own manager."""
    return run_as(f"systemd-run -M {user}@ --user --collect --wait -q -P {unit}", how, method, parameters)


def error(name):
    return {"error": f"com.rougeos.Answers.{name}", "parameters": {}}


def said(reply, app=APP):
    """(state, may_ask, revision) of notifications for the one app in a reply,
    or the reply. Nothing here answers about another word."""
    p = reply.get("parameters") or {}
    apps = p.get("apps") or [p.get("app")]
    if len(apps) != 1 or not apps[0] or apps[0]["id"] != app:
        return reply
    words = {w["word"]: (w["state"], w["may_ask"]) for w in apps[0]["words"]}
    word = words.pop("notifications", None)
    if word is None or set(words.values()) - {("unanswered", True)}:
        return reply
    return *word, p["revision"]


def save(user, yes, origin="alone", app=APP, **more):
    return person(user, "Save", app=app, origin=origin, answers=[{"word": "notifications", "yes": yes}], **more)


def show(name):
    return must(f"systemctl show -P {name} {UNIT}")


def uid(user):
    return pwd.getpwnam(user).pw_uid


def account(user):
    must(f"rouge-accounts create {user} --size 1G", {"NEWPASSWORD": PASSWORD})


def sign_in(user):
    must(f"rouge-accounts signin {user}", {"PASSWORD": PASSWORD})
    must(f"loginctl enable-linger {user}")
    must(f"systemctl start user@{uid(user)}.service")


def as_uid(user, cmd):
    return sh(f"setpriv --reuid={uid(user)} --regid={uid(user)} --clear-groups {cmd}")


def on_disk(user):
    return os.path.exists(f"{STATE}/{uid(user)}.json")


def an1():
    r = person("an1", "Read")
    note("AN1", "starts", r == {"parameters": {"apps": [], "revision": 0}}, r)
    pid = show("MainPID")
    status = dict(l.split(":\t", 1) for l in open(f"/proc/{pid}/status").read().splitlines() if ":\t" in l)
    note("AN1", "user", status["Uid"].split() == ["856"] * 4, f"uid {status['Uid']}")
    note("AN1", "capabilities", all(int(status[c], 16) == 0 for c in ("CapInh", "CapPrm", "CapEff", "CapBnd", "CapAmb")) and status["NoNewPrivs"] == "1",
         f"CapBnd {status['CapBnd']}, NoNewPrivs {status['NoNewPrivs']}")
    rc, out = sh(f"systemd-analyze security --no-pager {UNIT} | tail -1")
    score = float(out.split(":")[1].split()[0]) if ":" in out else 99
    note("AN1", "locks", rc == 0 and score <= 1.0 and status["Seccomp"] == "2", out)
    note("AN1", "threads", status["Threads"] == "37" and show("TasksMax") == "37", f"{status['Threads']} threads, TasksMax {show('TasksMax')}")
    st = os.stat(STATE)
    note("AN1", "state", (st.st_uid, st.st_mode & 0o777) == (856, 0o700) and os.path.ismount("/var/lib/rouge/area"), f"{st.st_uid} {st.st_mode & 0o777:o}")
    line = open("/usr/lib/rouge/area.d/rouge-answers.conf").read().splitlines()[-1]
    note("AN1", "limit", line == "services/rouge-answers 1M", line)


def an2():
    r = said(person("an1", "Read", app=APP))
    note("AN2", "first", r == ("unanswered", True, 0), r)
    r = said(save("an1", True))
    note("AN2", "saved", r == ("yes", False, 1), r)
    r = said(person("an2", "Read", app=APP))
    note("AN2", "other-none", r == ("unanswered", True, 0), r)
    r = person("an2", "Read")
    note("AN2", "other-all", r == {"parameters": {"apps": [], "revision": 0}}, r)
    r = [said(save("an2", False, app=OTHER), OTHER), said(person("an1", "Read"))]
    note("AN2", "other-own", r == [("no", False, 1), ("yes", False, 1)], r)
    r = [save("an1", False), said(person("an1", "Read"))]
    note("AN2", "once", r == [error("AlreadyAsked"), ("yes", False, 1)], r)
    r = [said(save("an1", False, "settings", revision=1)), save("an1", True, "settings", revision=1)]
    note("AN2", "stale", r == [("no", False, 2), error("Changed")], r)
    r = [person("an1", "Forget", app=APP), save("an1", True, "settings", revision=2), said(person("an1", "Read", app=APP))]
    note("AN2", "forgotten", r == [{"parameters": {}}, error("Changed"), ("unanswered", True, 3)], r)
    first = said(save("an1", False))
    was = show("InvocationID")
    must(f"systemctl kill -s KILL {UNIT}")
    r = [first, said(person("an1", "Read")), said(person("an2", "Read"), OTHER)]
    now = show("InvocationID")
    note("AN2", "kept", r == [("no", False, 4), ("no", False, 4), ("no", False, 1)] and was and now and was != now,
         f"killed, then: {r}; the service's start before {was}, after {now}")
    chosen = {"scheme": "an-link", "id": APP, "source": "example", "installation": "1f-2"}
    r = [person("an1", "SaveLink", **chosen), person("an1", "ReadLink", scheme="an-link"), person("an2", "ListLinks"),
         person("an1", "ForgetLink", scheme="an-link"), person("an1", "ListLinks")]
    note("AN2", "links", r == [{"parameters": {"link": chosen}}, {"parameters": {"link": chosen}}, {"parameters": {"links": []}},
                               {"parameters": {}}, {"parameters": {"links": []}}], r)


def by(user, args):
    """What this script prints as `user`, in a unit of their own manager."""
    rc, out = sh(f"systemd-run -M {user}@ --user --collect --wait -q -P /usr/bin/python3 -I {ME} {args}", timeout=150)
    try:
        return json.loads(out.splitlines()[-1])
    except (ValueError, IndexError):
        return {"rc": rc, "out": out[-400:]}


def pair(revision):
    gate, replies = threading.Barrier(2), []

    def switch():
        gate.wait()
        replies.append(once("Save", {"app": APP, "origin": "settings", "answers": [{"word": "notifications", "yes": False}], "revision": revision}))
    both = [threading.Thread(target=switch) for _ in range(2)]
    for t in both:
        t.start()
    for t in both:
        t.join()
    return replies


def five():
    four = [socket.socket(socket.AF_UNIX) for _ in range(4)]
    for s in four:
        s.connect(SOCKET)
    time.sleep(0.5)
    fifth = once("Read", {})
    # Another person's call, meanwhile: the test makes it while this file is there.
    open("/tmp/an-four", "w").close()
    end = time.monotonic() + 8
    while os.path.exists("/tmp/an-four") and time.monotonic() < end:
        time.sleep(0.05)
    in_time = not os.path.exists("/tmp/an-four")
    for s in four:
        s.close()
    return {"fifth": fifth, "in_time": in_time, "after": call("Read", {})}


def an3():
    r = [as_uid("an1", f"ls {STATE}"), as_uid("an1", f"cat {STATE}/{uid('an1')}.json"), as_uid("an2", f"cat {STATE}/{uid('an1')}.json")]
    note("AN3", "nobody-reads", all(rc != 0 and "Permission denied" in out for rc, out in r), r)
    r = by("an1", "pair 4")
    ok = isinstance(r, list) and len(r) == 2 and None not in r
    note("AN3", "together", ok and sorted(map(said, r), key=str) == [("no", False, 5), error("Changed")] and said(person("an1", "Read")) == ("no", False, 5), r)
    sh("rm -f /tmp/an-four")
    p = subprocess.Popen(["systemd-run", "-M", "an1@", "--user", "--collect", "--wait", "-q", "-P", "/usr/bin/python3", "-I", ME, "five"], stdout=subprocess.PIPE, text=True)
    end = time.monotonic() + 20
    while not os.path.exists("/tmp/an-four") and time.monotonic() < end:
        time.sleep(0.05)
    other = said(person("an2", "Read"), OTHER)
    sh("rm -f /tmp/an-four")
    out = p.communicate(timeout=60)[0]
    r = json.loads(out.splitlines()[-1]) if out.strip() else {}
    note("AN3", "fifth", "fifth" in r and r["fifth"] is None and said(r["after"]) == ("no", False, 5), r)
    note("AN3", "other-served", other == ("no", False, 1) and r.get("in_time"), f"while an1 held four: {other}")
    must(f"systemctl stop {UNIT}")
    note("AN3", "stopped", show("ActiveState") == "inactive" and os.path.exists(SOCKET), f"{show('ActiveState')}, socket there: {os.path.exists(SOCKET)}")
    r = said(person("an1", "Read"))
    note("AN3", "socket-stays", r == ("no", False, 5) and show("ActiveState") == "active", r)


def an4():
    r = said(person("an1", "Read"))
    note("AN4", "person", r == ("no", False, 5), r)
    r = call("Read", {})
    note("AN4", "root", r == error("NotAllowed"), r)
    r = run_as("systemd-run --wait -q -P -p User=rouge-example", "call", "Read", {})
    note("AN4", "system", r == error("NotAllowed"), r)
    # In an app's scope and in a sandbox with Flatpak's mark, with the socket's
    # folder given to it.
    r = person("an1", "Read", how="boxed")
    note("AN4", "sandbox", r == error("NotAllowed"), r)


def an5():
    """The folder closed and opened again: first with nothing holding it, then
    with a program that keeps a file of it open."""
    u = uid("an1")
    must("rouge-accounts signout an1")
    must(f"systemctl start user@{u}.service")
    r = person("an1", "Read")
    note("AN5", "closed", r == error("Failed"), f"their manager runs, their folder is closed: {r}")
    sign_in("an1")
    r = said(person("an1", "Read"))
    note("AN5", "opened", r == ("no", False, 5), r)
    # Root's, so that the sign-out does not end it: it holds the folder, and this
    # sign-out is slow on purpose (10 s; RT-AN counts it only without the cut).
    p = subprocess.Popen(["sleep", "300"], cwd="/home/an1/files")
    rc, out = sh("rouge-accounts signout an1")
    sign_in("an1")
    # Both at once: the first opening, retired and still held, and the live one,
    # on one file system.
    seen = must("for f in /sys/fs/btrfs/*-*; do for d in $f/devices/*; do echo ${f##*/} $(cat $f/metadata_uuid) $(cat /sys/block/${d##*/}/dm/name 2>/dev/null || echo -); done; done")
    rows = [line.split() for line in seen.splitlines()]
    live = [uuid for _, uuid, name in rows if re.fullmatch(r"home-an1(\.\d+)?", name)]
    held = [uuid for _, uuid, name in rows if name.startswith("home-an1.retired-")]
    note("AN5", "held", rc == 0 and p.poll() is None and len(live) == 1 and held == live,
         f"signout: {rc} {out[-300:]}; live {live}, held {held}; file systems (name, UUID, device):\n{seen}")
    r = said(person("an1", "Read"))
    note("AN5", "opened-again", r == ("no", False, 5), r)
    p.kill()
    p.wait()
    r = said(save("an1", True, "settings", revision=5))
    note("AN5", "after", r == ("yes", False, 6), r)


def told(revision):
    """Saves one after the other, by the person, who looks at each reply what the
    file says: how many, and where it was not the number of the reply."""
    late = []
    for n in range(50):
        r = call("Save", {"app": APP, "origin": "settings", "answers": [{"word": "notifications", "yes": n % 2 == 0}], "revision": revision})
        with open(f"{CHANGED}/{os.getuid()}.json") as f:
            says = f.read()
        revision = r["parameters"]["revision"]
        if says != json.dumps({"version": 1, "revision": revision}, separators=(",", ":")) + "\n":
            late.append((says, revision))
    return {"last": revision, "late": late}


def number(user):
    """The number that the folder in /run has for a person; None: no file."""
    try:
        with open(f"{CHANGED}/{uid(user)}.json") as f:
            return json.load(f)["revision"]
    except FileNotFoundError:
        return None


def an9():
    """The file that says that a person's answers have changed."""
    path = f"{CHANGED}/{uid('an1')}.json"
    folder = os.stat(CHANGED)
    r = by("an1", "told 6")
    note("AN9", "before-reply", r == {"last": 56, "late": []}, r)
    st = os.stat(path)
    r = [as_uid("an1", f"cat {path}"), as_uid("an2", f"cat {path}"), as_uid("an2", f"dd if=/dev/null of={path}"), as_uid("an2", f"rm -f {path}"), as_uid("an1", f"rm -f {path}")]
    note("AN9", "own-only", (folder.st_uid, folder.st_mode & 0o777, st.st_uid, st.st_gid, st.st_mode & 0o777) == (856, 0o755, 856, 856, 0o640)
         and r[0] == (0, '{"version":1,"revision":56}') and all(rc != 0 for rc, _ in r[1:]) and number("an1") == 56, (oct(folder.st_mode), oct(st.st_mode), r))

    r = [save("an1", True), save("an1", True, "settings", revision=1), call("Forget", {"app": APP}), person("an1", "Forget"), said(person("an1", "Read"))]
    now = os.stat(path)
    note("AN9", "refused", r == [error("AlreadyAsked"), error("Changed"), error("NotAllowed"), error("BadRequest"), ("no", False, 56)]
         and (now.st_ino, now.st_mtime_ns) == (st.st_ino, st.st_mtime_ns), r)

    # The service ends and starts again: the folder is the same one, so a watch
    # on it holds, and the file from before is taken away. Whoever follows the
    # file reads when it goes (com.rougeos.Answers.varlink), as the person's
    # rouge-person-net does, and that writes the number anew: at any moment
    # after, there is none, or the number that is true, never the file from before.
    def is_from_before():
        try:
            return os.stat(path).st_mtime_ns == st.st_mtime_ns
        except FileNotFoundError:
            return False

    was = show("InvocationID")
    must(f"systemctl kill -s KILL {UNIT}")
    end = time.monotonic() + 20
    while (show("InvocationID") == was or show("ActiveState") != "active" or is_from_before()) and time.monotonic() < end:
        time.sleep(0.1)
    r = [is_from_before(), number("an1"), said(person("an1", "Read")), number("an1")]
    note("AN9", "started-again", r[0] is False and r[1] in (None, 56) and r[2:] == [("no", False, 56), 56]
         and os.stat(CHANGED).st_ino == folder.st_ino, r)

    # A folder with room for nothing more, once the service has started: then it
    # takes away what is there.
    must(f"systemctl stop {UNIT} && mount -t tmpfs -o size=4k,mode=755,uid=856,gid=856 tmpfs {CHANGED}")
    person("an1", "Read")
    must(f"rm {path} && head -c 4096 /dev/zero > {CHANGED}/filler")
    since = must("date +%s")
    r = [said(save("an1", True, "settings", revision=56)), said(save("an1", False, "settings", revision=57)), number("an1")]
    must("journalctl --sync")
    lines = [line for line in must(f"journalctl -b --no-pager -o cat -u {UNIT} --since @{since}").splitlines() if "is not told of changes" in line]
    must(f"rm {CHANGED}/filler")
    r += [said(person("an1", "Read")), number("an1")]
    must(f"systemctl stop {UNIT} && umount {CHANGED}")
    note("AN9", "full", r == [("yes", False, 57), ("no", False, 58), None, ("no", False, 58), 58] and len(lines) == 1, (r, lines))


def job(method, parameters):
    """A change that rouge-apps makes, followed to its end: its last row."""
    path = f"/run/user/{os.getuid()}/rouge-apps/apps"

    def ask(m, p):
        r = once(m, p, path, "com.rougeos.Apps") or {}
        return r.get("parameters") or {} if "error" not in r else r
    if method == "Install":
        parameters["commit"] = ask("Look", parameters).get("commit", "")
    if method == "Remove":
        app = next((a for a in ask("List", {}).get("apps", []) if a["id"] == parameters["id"]), {})
        parameters["installations"] = [app.get("installation")]
    begun = ask(method, parameters)
    end = time.monotonic() + 120
    while "job" in begun and time.monotonic() < end:
        # The first message of a Watch is the list as it is.
        row = next((j for j in ask("Watch", {}).get("jobs", []) if j["job"] == begun["job"]), {})
        if row.get("step") in ("done", "failed", "cancelled"):
            return row
        time.sleep(0.2)
    return {"asked": parameters, "said": begun}


def an8():
    """An app's answers go with it: through rouge-apps, by another way, and at
    an install after which an old answer would count for a new app."""
    here = os.path.dirname(ME)
    app, stays, system = "org.rouge.Test", "org.rouge.Test.Greedy", "com.rougeos.Nothing"
    source, port, remotes = "an-test", 8013, "/usr/share/rouge/flatpak/remotes"
    as_an1 = "systemd-run -M an1@ --user --collect --wait -q -P"

    def state(of):
        r = said(person("an1", "Read", app=of), of)
        return r[:2] if isinstance(r, tuple) else r

    def yes(of):
        revision = person("an1", "Read")["parameters"]["revision"]
        return said(save("an1", True, "settings", app=of, revision=revision), of)[0]

    def change(method, of):
        r = by("an1", f"job {method} '{json.dumps({'id': of, 'source': source} if method == 'Install' else {'id': of})}'")
        return r.get("step"), r
    fresh = ("unanswered", True)
    must(f"bash {here}/flatpak-repo.sh {here}/repo")
    must(f"mkdir -p {here}/remotes && cp {remotes}/*.flatpakrepo {here}/remotes/ && printf '[Flatpak Repo]\nTitle=The test\n' > {here}/remotes/{source}.flatpakrepo")
    # Nothing answers for Flathub or Flatport: no install waits for them.
    must("echo 127.0.0.1 dl.flathub.org dl.flatport.org >> /etc/hosts")
    must(f"systemd-run --unit=an-web python3 -m http.server {port} --bind 127.0.0.1 -d {here}/repo/repo && mount --bind {here}/remotes {remotes}")
    must(f"{as_an1} flatpak remote-add --user --gpg-import={here}/repo/key.gpg {source} http://127.0.0.1:{port}/")
    os.unlink(MASK)
    must("systemctl --user -M an1@ daemon-reload")
    must("systemctl --user -M an1@ restart rouge-apps.service")
    r = [change("Install", app), change("Install", stays)]
    note("AN8", "installed", [x[0] for x in r] == ["done"] * 2, r)
    r = [yes(app), yes(stays), state(app)]
    note("AN8", "said", r == ["yes", "yes", ("yes", False)], r)

    r = change("Remove", app), state(app), state(stays)
    note("AN8", "removed", r[0][0] == "done" and r[1:] == (fresh, ("yes", False)), r)
    # An answer to an app that is not there: the next one of that name is asked
    # about anew.
    r = yes(app), state(app), change("Install", app), state(app), state(stays)
    note("AN8", "reinstalled", r[:2] == ("yes", ("yes", False)) and r[2][0] == "done" and r[3:] == (fresh, ("yes", False)), r)

    # Gone by the flatpak command: forgotten at the service's next start. What
    # is installed is kept, and so is the system's own, which Flatpak does not
    # list.
    before = [yes(app), yes(system)]
    must(f"{as_an1} flatpak uninstall --user -y --noninteractive {app}")
    before.append(state(app))
    must("systemctl --user -M an1@ restart rouge-apps.service")
    end = time.monotonic() + 20
    while state(app) != fresh and time.monotonic() < end:
        time.sleep(0.2)
    r = before, [state(app), state(stays), state(system)]
    note("AN8", "kept", r == (["yes", "yes", ("yes", False)], [fresh, ("yes", False), ("yes", False)]), r)

    # The service's own unit, which reads what sources send, has no way here.
    pid = must("systemctl --user -M an1@ show -P MainPID rouge-apps.service")
    u = uid("an1")
    probe = ("import socket,sys\nfor p in sys.argv[1:]:\n s = socket.socket(socket.AF_UNIX)\n try: s.connect(p); print('connected')\n except OSError as e: print(e.strerror)")
    paths = f"{SOCKET} /run/user/{u}/rouge-apps/bus"
    out = sh(f"setpriv --reuid={u} --regid={u} --clear-groups python3 -I -c \"{probe}\" {paths}")
    note("AN8", "outside", out == (0, "connected\nconnected"), out)
    out = sh(f"nsenter -t {pid} -U -m --preserve-credentials --setuid {u} --setgid {u} python3 -I -c \"{probe}\" {paths}")
    note("AN8", "inside", out == (0, "Permission denied\nconnected"), out)
    must(f"umount {remotes}; systemctl stop an-web; sed -i '/dl.flathub.org/d' /etc/hosts")


def without_rouge_apps():
    """At a person's sign-in it has the answers forgotten to every app that is
    not installed, as those of AN1 to AN7 are not. Before anybody signs in."""
    os.makedirs(os.path.dirname(MASK), exist_ok=True)
    os.symlink("/dev/null", MASK)


def first():
    without_rouge_apps()
    for user in ("an1", "an2", "an3"):
        account(user)
    for user in ("an1", "an2", "an3"):
        sign_in(user)
    try:
        an1()
        an2()
        an3()
        an4()
        an5()
        # For `second`: an3 has an answer, and is removed.
        r = said(save("an3", True))
        if r != ("yes", False, 1) or not on_disk("an3"):
            raise RuntimeError(f"an3: {r}")
        an9()
        said(person("an3", "Read"))
        path, had = f"{CHANGED}/{uid('an3')}.json", [number("an3")]
        # On the disk before the cut.
        with open(f"{STATE}/../an3-was", "w") as f:
            f.write(str(uid("an3")))
            f.flush()
            os.fsync(f.fileno())
        folder = os.open(f"{STATE}/..", os.O_RDONLY)
        os.fsync(folder)
        os.close(folder)
        must("rouge-accounts signout an3")
        had.append(os.path.exists(path))
        must("rouge-accounts wipe an3")
        had.append(os.path.exists(path))
        note("AN9", "gone", had == [1, False, False], f"with the answers, signed out, removed: {had}")
    finally:
        results(["AN1", "AN2", "AN3", "AN4", "AN5", "AN9"])


def loop():
    """Saves for ever, yes when the revision it makes is even."""
    revision = call("Read", {})["parameters"]["revision"]
    while True:
        r = call("Save", {"app": APP, "origin": "settings", "answers": [{"word": "notifications", "yes": revision % 2 == 1}], "revision": revision})
        revision = r["parameters"]["revision"]
        with open("/tmp/an-revision.new", "w") as f:
            f.write(str(revision))
        os.rename("/tmp/an-revision.new", "/tmp/an-revision")


def saves(n):
    sh("rm -f /tmp/an-revision")
    must(f"systemd-run -M an1@ --user -q -u an-loop /usr/bin/python3 -I {ME} loop")
    end = time.monotonic() + 60
    start = None
    while time.monotonic() < end:
        try:
            now = int(open("/tmp/an-revision").read())
        except (OSError, ValueError):
            now = None
        start = start or now
        if now and now >= start + n:
            print(json.dumps({"revision": now}))
            return
        time.sleep(0.01)
    raise RuntimeError(f"no {n} saves in 60 s: {sh('journalctl -b -n 20 --no-pager')[1]}")


def second(revision):
    without_rouge_apps()
    was = int(open(f"{STATE}/../an3-was").read())
    os.unlink(f"{STATE}/../an3-was")
    sign_in("an1")
    names = os.listdir(STATE)
    r = said(person("an1", "Read", app=APP))
    ok = isinstance(r, tuple)
    note("AN6", "read", ok, r)
    if ok:
        note("AN6", "not-older", r[2] >= revision, f"revision {r[2]}; {revision} was answered before the cut")
        note("AN6", "whole", r[0] == ("yes" if r[2] % 2 == 0 else "no"), f"the answer that belongs to it: {r}")
        note("AN6", "no-leftover", not [n for n in os.listdir(STATE) if n.startswith(".")], f"before the first call {names}, after it {os.listdir(STATE)}")
        s = said(save("an1", False, "settings", revision=r[2]))
        note("AN6", "on", s == ("no", False, r[2] + 1), s)
    note("AN7", "gone", f"{was}.json" in names and not os.path.exists(f"{STATE}/{was}.json"), f"{was}.json at the start: {f'{was}.json' in names}")
    # What the first account with this number would have left, had the service
    # not been there when it was removed.
    left = {"version": 1, "folder": "11111111-2222-3333-4444-555555555555", "revision": 7, "apps": {APP: {"notifications": "yes"}}}
    path = f"{STATE}/{was}.json"
    with open(path, "w") as f:
        json.dump(left, f)
    os.chown(path, 856, 856)
    os.chmod(path, 0o600)
    account("an4")
    sign_in("an4")
    note("AN7", "same-number", uid("an4") == was, f"an3 had {was}, an4 has {uid('an4')}")
    r = [person("an4", "Read"), said(person("an4", "Read", app=APP))]
    note("AN7", "none", r == [{"parameters": {"apps": [], "revision": 7}}, ("unanswered", True, 7)], r)
    r = said(save("an4", False, app=OTHER), OTHER)
    kept = json.load(open(path))
    note("AN7", "file", r == ("no", False, 8) and list(kept["apps"]) == [OTHER] and kept["folder"] != left["folder"], kept)
    results(["AN6", "AN7"])


def boxed(method, parameters):
    """The call from a sandbox as Flatpak makes one: its mark is a file bound
    over /.flatpak-info, and its control group is the app's scope."""
    top = f"/sys/fs/cgroup/user.slice/user-{os.getuid()}.slice/user@{os.getuid()}.service/app.slice/app-flatpak-org.example.Maps-77.scope"
    os.makedirs(top, exist_ok=True)
    with open(f"{top}/cgroup.procs", "w") as f:
        f.write(str(os.getpid()))
    r, w = os.pipe()
    os.write(w, b"[Application]\nname=org.example.Maps\n")
    os.close(w)
    os.set_inheritable(r, True)
    os.execv("/usr/bin/bwrap", [
        "bwrap", "--tmpfs", "/", "--ro-bind", "/usr", "/usr", "--ro-bind", "/etc", "/etc", "--ro-bind", "/run", "/run",
        "--symlink", "usr/bin", "/bin", "--symlink", "usr/lib", "/lib", "--symlink", "usr/lib64", "/lib64",
        "--proc", "/proc", "--dev", "/dev", "--ro-bind", ME, "/answers-guest.py", "--ro-bind-data", str(r), "/.flatpak-info",
        "/usr/bin/python3", "-I", "/answers-guest.py", "call", method, parameters])


def main():
    cmd, args = sys.argv[1], sys.argv[2:]
    if cmd == "call":
        try:
            print(json.dumps(call(args[0], json.loads(args[1]))))
        except OSError as e:
            print(json.dumps({"oserror": str(e)}))
    elif cmd == "boxed":
        boxed(*args)
    elif cmd == "loop":
        loop()
    elif cmd == "pair":
        print(json.dumps(pair(int(args[0]))))
    elif cmd == "told":
        print(json.dumps(told(int(args[0]))))
    elif cmd == "five":
        print(json.dumps(five()))
    elif cmd == "job":
        print(json.dumps(job(args[0], json.loads(args[1]))))
    elif cmd == "first":
        first()
    elif cmd == "apps":
        try:
            an8()
        finally:
            results(["AN8"])
    elif cmd == "saves":
        saves(int(args[0]))
    elif cmd == "second":
        second(int(args[0]))
    else:
        sys.exit(__doc__)


main()
