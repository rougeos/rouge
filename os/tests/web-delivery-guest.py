#!/usr/bin/env python3
"""DL6 to DL8 (task T1662), the part that runs inside the machine, as root: the
web engine as an extension of its own, shared by the apps with a web view
(os/docs/web-engine-delivery.md). It stands on os/tests/app-delivery-guest.py,
which is on the same disk, with the source, the keys and the user that it
makes.

    web-delivery-guest.py setup REPO PUBLISH   before the user's sign-in
    web-delivery-guest.py install USER         DL6
    web-delivery-guest.py draws USER           DL7: the app open, its page drawn
    web-delivery-guest.py crash USER           DL7: the page's process crashes
    web-delivery-guest.py replace USER         DL8: another engine, the app open
    web-delivery-guest.py after USER           DL8: the next start, what is left
    web-delivery-guest.py itself USER          DL10: the service fetches a newer engine
    web-delivery-guest.py sizes USER...        each account's disk, written down

/run/apprepo/web is the repository of os/elements/delivery/web-test-repo.bst:
the engine's extension, which holds a Chromium that is not our build (so the
publisher refuses it without its flag), and the TEST app with a web view. The
last line of each call is JSON, as the base script's.
"""
import hashlib
import importlib.util
import json
import os
import re
import shlex
import sys
import time
import traceback

spec = importlib.util.spec_from_file_location("app_delivery", "/run/apprepo/app-delivery-guest.py")
base = importlib.util.module_from_spec(spec)
spec.loader.exec_module(base)
# Whether a page is shut in (T2783), beside this script on the disk.
spec = importlib.util.spec_from_file_location("web_walls", "/run/apprepo/web-walls.py")
walls = importlib.util.module_from_spec(spec)
spec.loader.exec_module(walls)

WEB = "/run/apprepo/web"
APP = "com.rougeos.TestWeb"
ENGINE = "com.rougeos.Platform.Web"
UNIT = "web-delivery-app"
checks, note, sh = base.checks, base.note, base.sh


def refs(repo):
    return sh(f"ostree --repo={repo} refs", check=True)[1].split()


def setup(repo, tool):
    base.setup(repo, tool)
    work = base.WORK
    sh(f"cp -a {WEB} {work}/web", check=True)
    web = f"{work}/web"
    engine = next(r for r in refs(web) if r.startswith(f"runtime/{ENGINE}/"))
    app = next(r for r in refs(web) if r.startswith(f"app/{APP}/"))
    keys = f"--key {base.key('a')} --one-key"

    def refused(built, words):
        """The publisher refuses BUILT with these words, and adds nothing."""
        before = sorted(refs(base.STATE))
        args = keys + "".join(f" --release {r.split('/')[1]}={base.RELEASE}" for r in refs(built) if r.startswith("app/"))
        rc, out = sh(f"{work}/app-publish sign {built} {base.STATE} {args}")
        note(f"publishing {built}: rc {rc}", out)
        return rc != 0 and words in out and sorted(refs(base.STATE)) == before

    checks["the engine as it is, a ready-made Chromium, is refused without the flag for tests"] = refused(web, "ready-made files")
    alone = f"{work}/web-app-alone"
    sh(f"ostree --repo={alone} init --mode=archive && ostree --repo={alone} pull-local {web} {app}", check=True)
    checks["an app with a web view is refused when no repository holds its engine"] = refused(alone, "names runtime/" + ENGINE)
    note("the web engine and its app, published for the test", base.publish(web, "a", extra="--allow-ready-made"))
    checks["and with the flag both are published"] = {engine, app} <= set(refs(base.STATE))


def install(user):
    u = base.User(user)
    note("the unit's result at sign-in", u.settle())

    def listed():
        return u("flatpak list --user --columns=ref,origin")[1]

    def got(cmd):
        rc, out = u(f"flatpak install --user -y --noninteractive {base.NAME} {cmd}", timeout=900)
        note(f"install {cmd} (rc {rc})", out)
        return rc == 0

    ok = got(base.APP)
    without = listed()
    note("installed, the app without a web view", without)
    checks["an app without a web view brings no web engine"] = ok and ENGINE not in without
    ok = got(APP)
    with_web = listed()
    note("installed, the app with one", with_web)
    branch = next(r.split("/")[3] for r in refs(base.STATE) if r.startswith(f"runtime/{ENGINE}/"))
    checks["the app with one brings the engine, in the branch of the interface's number"] = (
        ok and branch.startswith("1-") and bool(re.search(rf"^{re.escape(ENGINE)}/[^/]+/{re.escape(branch)}\s+{base.NAME}$", with_web, re.M)))
    seen = u(f"flatpak run --user --command=/app/lib/kit/bin/node {APP} -e "
             "'const fs=require(\"fs\");console.log(fs.existsSync(\"/app/lib/web-engine/kit-web-engine\"),"
             "fs.existsSync(\"/app/lib/web-engine/lib/web-engine/.ref\"))' 2>&1")[1]
    note("what the app sees where the engine is mounted", seen)
    checks["and it sees the engine's program where the framework looks, with the lock file"] = seen.split()[-2:] == ["true", "true"]


def pids(pattern):
    return [int(p) for p in sh(f"pgrep -f -- '{pattern}'")[1].split()]


def page_processes():
    """The processes that draw the app's pages."""
    return walls.pages(APP)


def shown(u):
    """Whether the app's window has a size: one that never drew has none."""
    return any(w[0] == APP and w[1] > 0 for w in u.windows("width") or [])


def inside():
    """The open app's root folder as the machine reaches it, or None."""
    _, out = sh("for p in $(pgrep -f -- /app/); do [ -e /proc/$p/root/.flatpak-info ] && "
                f"grep -q '^name={APP}$' /proc/$p/root/.flatpak-info && {{ echo /proc/$p/root; break; }}; done")
    return out or None


def shut_in(u, when):
    """The checks of web-walls.py, each name followed by `when`. The person's
    file that they look for is one in the app's own data, which it sees."""
    out = u(f"flatpak run --user --command=sh {APP} -c {shlex.quote('echo the person > \"$XDG_DATA_HOME/canary\" && echo \"kept=$XDG_DATA_HOME/canary\"')} 2>&1")[1]
    kept = re.search(r"^kept=(/\S+)", out, re.M)
    got, seen = walls.look(APP, [kept.group(1) if kept else "/nowhere"])
    note(f"what a page's process reaches{when}", f"{out}\n{seen}")
    checks.update({name + when: ok for name, ok in got.items()})


def framework_checks(u):
    """The framework's own checks (kit/crates/web/tests/walls.rs, all three),
    run in the TEST app's sandbox on the installed extension."""
    launcher = "/app/lib/web-engine/kit-web-engine"
    # Read from outside the sandbox: the stand-in Platform has few programs, and
    # the user's service manager would take a shell's variables for its own.
    where = u(f"flatpak info --user --show-location {ENGINE}")[1].splitlines()[-1]
    said = sh(f"sed -n 's/^d=//p' {shlex.quote(where + '/files/kit-web-engine')}")[1]
    found = re.search(r"^/app/lib/web-engine/[0-9a-f]{32}$", said, re.M)
    note("the engine's folder, as the launcher names it", said)
    at = found.group(0) if found else "/nowhere"

    def passes(test, engine, settings=""):
        # The engine's log apart from the program's own words: in one stream, a
        # line of the log once stood in the middle of "test result: ok. 1 passed".
        mark = "=== the engine's log"
        rc, out = u(f"log=$(mktemp); timeout 200 flatpak run --user --env=KIT_WEB_ENGINE={engine} --env=KIT_WEB_ENGINE_ERRORS=1 {settings} "
                    f"--command=/app/bin/walls {APP} {test} --exact --ignored --test-threads=1 --nocapture 2>\"$log\"; rc=$?; "
                    f"echo; echo {shlex.quote(mark)}; tail -n 30 \"$log\"; rm -f \"$log\"; exit $rc",
                    timeout=240)
        note(f"{test} {settings} (rc {rc})", out)
        return rc == 0 and "test result: ok. 1 passed" in out.partition(mark)[0]

    checks["the framework's check: a page's process is shut in"] = passes("a_pages_process_is_shut_in", launcher)
    checks["and no switch of the app's environment opens it"] = passes(
        "a_pages_process_is_shut_in", launcher, "--env=KIT_WEB_FLAGS=--no-sandbox")
    checks["the framework's check: a page's process that ends is told"] = passes("a_pages_process_ends_and_is_told", launcher)
    # The program with no helper before it: a package with no way.
    checks["the framework's check: with no way no page is shown, and why is said"] = passes(
        "with_no_way_no_page_is_shown", f"{at}/kit-web-engine",
        "--env=KIT_WEB_WHY=" + shlex.quote("this package gives the web engine no way to shut pages in"))


def start(u):
    """The app, opened as a launcher does, and what it has said of its page."""
    u("find ~/apps ~/.var -name web.json -delete 2>/dev/null; true")
    u.background(UNIT, f"exec flatpak run --user {APP}")
    said = {}
    for _ in range(90):
        _, out = u(f"find ~/apps/{APP} ~/.var/app/{APP} -name web.json -exec cat {{}} + 2>/dev/null")
        try:
            said = json.loads(out)
        except ValueError:
            pass
        if said.get("title") == "web page drawn" and "firstFrameMs" in said:
            break
        time.sleep(1)
    note("what the app says of its page", said)
    note("its journal", u.direct("journalctl", "--user", "-u", UNIT, "-o", "cat", "--no-pager", "-n", "30")[1])
    if "firstFrameMs" not in said:
        diagnose(u)
    return said


def diagnose(u):
    """What nobody sees from outside when no page came."""
    note("open sandboxes", u("flatpak ps --columns=application,pid,child-pid 2>&1")[1])
    note("processes of the app's and the engine's", sh("ps -eo pid,stat,etimes,args | grep -E '/app/|flatpak|bwrap|type=' | grep -v grep | cut -c1-200")[1])
    note("its unit", u.direct("systemctl", "--user", "status", UNIT, "--no-pager", "-n", "0")[1])
    note("the system's log", sh("journalctl -b -o cat --no-pager | grep -iE 'segfault|trap |dumped core|kit-web|libcef|TestWeb|oom|denied' | tail -20")[1])
    listed = ("for f in /app/lib/web-engine/*/kit-web-engine /app/lib/web-engine/*/libcef.so /app/lib/web-engine/*/zypak/*; do echo \"== $f\"; "
              "ld=/lib64/ld-linux-x86-64.so.2; [ -e $ld ] || ld=/lib/ld-linux-aarch64.so.1; $ld --list $f 2>&1 | while read -r l; do case $l in *'not found'*|*rror*) echo $l ;; esac; done; done")
    note("libraries the engine lacks in the sandbox", u(f"flatpak run --user --command=bash {APP} -c {shlex.quote(listed)} 2>&1")[1])
    note("the engine started by hand", u(f"timeout 20 flatpak run --user --command=/app/lib/web-engine/kit-web-engine {APP} 2>&1; echo rc=$?")[1])
    u(f"flatpak kill {APP}; true")
    note("the app run in the foreground", u(f"timeout 40 flatpak run --user --env=KIT_WEB_DEBUG=1 {APP} 2>&1 | tail -30; echo rc=$?")[1])
    u(f"flatpak kill {APP}; true")


def stop(u):
    u(f"flatpak kill {APP}")
    u.direct("systemctl", "--user", "stop", UNIT)
    for _ in range(30):
        if not inside():
            break
        time.sleep(1)


def draws(user):
    u = base.User(user)
    # A window of the demo or of Tasks, where one is up, lies over a window that opens under it.
    u("systemctl --user stop 'app-com.rougeos.Demo@*.service' 'app-com.rougeos.Tasks@*.service'")
    framework_checks(u)  # before the app is open: each starts an engine of its own
    said = start(u)
    note("the windows", u.windows("title", "focused", "in_sight", "width", "height"))
    note("the processes", sh("ps -eo pid,ppid,stat,args | grep -E 'web-engine|kit|type=' | grep -v grep | cut -c1-220")[1])
    checks["the app's page is drawn and reports its title"] = said.get("title") == "web page drawn" and "firstFrameMs" in said
    # With a graphics driver that runs on the processor the first picture of a
    # window takes a while (under half a minute in the run that measured it).
    for _ in range(90):
        if shown(u):
            break
        time.sleep(1)
    time.sleep(3)
    checks["its window is shown"] = shown(u)
    checks["the engine runs, with a process for the page, from the extension"] = bool(page_processes())
    # An engine that ends soon after its start is started once more and draws the
    # page all the same: only what the view says of it shows that (T2435).
    ended = sh("journalctl -b -o cat --no-pager | grep -F 'kit: the web engine'")[1]
    note("what the view said of the engine", ended or "nothing")
    checks["the engine did not stop by itself during its start"] = not ended
    shut_in(u, "")


def crash(user):
    """The page's process killed; the app is left open, for the screen to be read."""
    u = base.User(user)
    before = inside()
    renderers = page_processes()
    for p in renderers:
        sh(f"kill -SEGV {p}")
    time.sleep(8)
    note("the page's processes, before and after", f"{renderers} -> {page_processes()}")
    checks["the page's process crashed"] = bool(renderers) and not set(renderers) & set(page_processes())
    checks["and the app stays, with its window"] = before is not None and inside() is not None and shown(u)
    # In the record whether DL7 passes or not, for both of its halves: a page
    # that went by itself in `draws` is said here too (T2435).
    # The view's own lines apart, so that the dumps of several processes cannot push them out of the
    # record; of each entry the first line alone, so that a dump's stack cannot.
    log = "journalctl -b -o short-monotonic --no-pager | grep '^\\[' | cut -c1-200 | "
    said = sh(log + "grep -F 'kit: ' | tail -8")[1]
    note("what the view and the framework said", said or "nothing")
    note("what else the system's log says of the engine's processes",
         sh(log + "grep -E 'kit-web|libcef|segfault|trap |dumped core|Out of memory|oom-kill' | tail -10")[1] or "nothing")
    checks["the journal says how the page's process ended"] = "kit: a web page's process ended: " in said


def folder(root):
    """The engine's folder that the launcher of that tree names, below /app."""
    return sh(f"sed -n 's/^d=//p' {root}/app/lib/web-engine/kit-web-engine")[1]


def program(root):
    return sh(f"sha256sum {root}{folder(root)}/kit-web-engine | cut -c1-64")[1]


def has_files(root, at):
    """Whether the open app still reads the library of the folder it started from."""
    return bool(at) and folder(root) == at and sh(f"test -s {root}{at}/libcef.so")[0] == 0


def sizes(*users):
    for name in users:
        u = base.User(name)
        note(f"disk of {name} in MB: the installation, the engine's checkouts, what waits to be removed",
             u(f'cd "$FLATPAK_USER_DIR" && du -sm . && du -sm runtime/{ENGINE}; du -sm .removed 2>/dev/null')[1])


def removed(u):
    return u('ls -A "$FLATPAK_USER_DIR/.removed" 2>/dev/null')[1].split()


def another_engine(n):
    """Publishes one more engine in the same branch, its program and its files
    others than any before, in a folder of another name. Its ref, and the
    program's SHA-256."""
    work = base.WORK
    ref = next(r for r in refs(f"{work}/web") if r.startswith(f"runtime/{ENGINE}/"))
    d, built = f"{work}/engine-{n}", f"{work}/built-engine-{n}"
    sh(f"ostree --repo={work}/web checkout -U {ref} {d}", timeout=1800, check=True)
    was = sh(f"sed -n 's/^d=//p' {d}/files/kit-web-engine", check=True)[1].rsplit("/", 1)[1]
    now = hashlib.sha256(f"{was} {n}".encode()).hexdigest()[:32]
    # Bytes after the end of the program: another file, which still runs. The
    # files are copied before they change, as they are the repository's own.
    sh(f"mv {d}/files/{was} {d}/files/{now} && sed -i s/{was}/{now}/ {d}/files/kit-web-engine && chmod 755 {d}/files/kit-web-engine && "
       f"cp --remove-destination $(readlink -f {d}/files/{now}/kit-web-engine) {d}/program && echo another build {n} >> {d}/program && "
       f"chmod 755 {d}/program && mv {d}/program {d}/files/{now}/kit-web-engine && echo {n} > {d}/files/build-{n} && "
       f"flatpak build-export --disable-sandbox --no-update-summary --runtime --files=files --timestamp=2012-12-12T12:12:1{n}Z {built} {d} {ref.split('/')[-1]}",
       timeout=1800, check=True)
    note("another engine, published", base.publish(built, "a", extra="--allow-ready-made"))
    return ref, sh(f"ostree --repo={base.STATE} cat {ref} /files/{now}/kit-web-engine | sha256sum | cut -c1-64")[1]


def replace(user):
    """Another engine in the same branch: its program and its files are others."""
    u = base.User(user)
    work = base.WORK
    stop(u)  # DL7's, still open
    said = start(u)
    root = inside()
    old, at = (program(root), folder(root)) if root else ("", "")
    app = u.installed(APP)
    ref, new = another_engine(2)
    rc, out = u(f"flatpak update --user -y --noninteractive {ENGINE}", timeout=900)
    note(f"the engine updated, the app open (rc {rc})", out)
    checks["the other engine is installed with the app open"] = rc == 0 and new != old and u.installed(ENGINE) == base.published(ref)
    checks["no app was rebuilt or replaced"] = u.installed(APP) == app
    now = inside()
    checks["the open app still has its old files"] = bool(now) and bool(old) and program(now) == old and has_files(now, at)
    checks["and it can see that a newer engine is there (.updated)"] = bool(now) and sh(f"test -e {now}/app/lib/web-engine/.updated")[0] == 0
    note("what waits to be removed, the app open", removed(u))
    sizes(user)
    open(f"{work}/engines.json", "w").write(json.dumps({"old": old, "new": new}))
    stop(u)


def after(user):
    u = base.User(user)
    engines = json.load(open(f"{base.WORK}/engines.json"))
    said = start(u)
    root = inside()
    checks["the next start has the new engine"] = bool(root) and program(root) == engines["new"]
    checks["which draws the page"] = said.get("title") == "web page drawn" and "firstFrameMs" in said
    shut_in(u, ", with the new engine")
    stop(u)
    # The old checkout goes with the next operation after the app closed.
    rc, out = u(f"flatpak install --user -y --noninteractive --reinstall {base.NAME} {base.APP}", timeout=900)
    note(f"the next operation (rc {rc}); what waits to be removed after it", f"{out}\n{removed(u)}")
    checks["after the next operation the old checkout is gone"] = rc == 0 and not removed(u)
    sizes(user)


def itself(user):
    """DL10: the engine is updated by the apps service alone. No command of
    Flatpak's installs or updates here. The service's waits are cut short as
    the other tests of it do: the note of its last round goes and it starts
    again, so its first look, two minutes later, makes a round. It puts an
    engine that an open app uses off while somebody is at the computer (D540),
    so the computer is said to be in use first, and then not."""
    u = base.User(user)
    state = "~/config/xdg/state/rouge-apps"

    def there(is_there):
        """What the session's compositor tells the login service, said for it."""
        _, out = sh(f"loginctl show-user {user} -P Sessions")
        rcs = [sh(f"busctl call org.freedesktop.login1 $(busctl call org.freedesktop.login1 /org/freedesktop/login1 "
                  f"org.freedesktop.login1.Manager GetSession s {one} | cut -d'\"' -f2) org.freedesktop.login1.Session "
                  f"SetIdleHint b {'false' if is_there else 'true'}") for one in out.split()]
        said = sh(f"loginctl show-user {user} -P IdleHint")[1]
        note(f"the sessions told that somebody {'is' if is_there else 'is not'} there", f"{rcs}; the person's IdleHint={said}")
        return said == ("no" if is_there else "yes")

    def installed():
        return u(f'basename "$(readlink -f "$FLATPAK_USER_DIR/runtime/{ENGINE}/{arch}/{branch}/active")"')[1]

    def wait(right, seconds):
        end = time.time() + seconds
        while not right() and time.time() < end:
            time.sleep(2)
        return right()

    stop(u)
    said = start(u)
    root = inside()
    old, at = (program(root), folder(root)) if root else ("", "")
    ref, new = another_engine(3)
    arch, branch = ref.split("/")[2:]
    before, app, newest = installed(), u.installed(APP), base.published(ref)
    checks["the app is open with a web view, and a newer engine is in the source"] = (
        said.get("title") == "web page drawn" and bool(old) and new != old and before != newest)
    checks["somebody is at the computer"] = there(True)
    begun = time.time()
    u(f"rm -f {state}/round {state}/held")
    checks["the service starts again"] = u.direct("systemctl", "--user", "restart", "rouge-apps.service")[0] == 0
    # The round is over once it is written down.
    checks["the service makes a round by itself"] = wait(lambda: u(f"test -s {state}/round")[0] == 0, 400)
    note(f"the round written down after {time.time() - begun:.0f} s; what waits", u(f"cat {state}/held")[1])
    checks["and puts the engine off while the app is open and somebody is there"] = (
        installed() == before and '""' in u(f"cat {state}/held")[1])
    begun = time.time()
    checks["then nobody is at the computer"] = there(False)
    # It looks at what it put off every minute.
    checks["and the service fetches it by itself, the app open"] = wait(lambda: installed() == newest, 300) and inside() is not None
    note(f"fetched {time.time() - begun:.0f} s after", f"{before} -> {installed()}, published {newest}")
    note("the service's journal", u.direct("journalctl", "--user", "-u", "rouge-apps*", "-o", "cat", "--no-pager", "-n", "20")[1])
    there(True)
    now = inside()
    checks["no app was replaced"] = u.installed(APP) == app
    checks["the open app keeps its old files"] = bool(now) and program(now) == old and has_files(now, at)
    stop(u)
    said = start(u)
    root = inside()
    checks["and its next start has the new engine, which draws the page"] = (
        bool(root) and program(root) == new and said.get("title") == "web page drawn" and "firstFrameMs" in said)
    stop(u)


if __name__ == "__main__":
    # Standard input is the machine's console, on which the test talks to it:
    # nothing run from here may read it.
    os.dup2(os.open(os.devnull, os.O_RDONLY), 0)
    try:
        {"setup": setup, "install": install, "draws": draws, "crash": crash, "replace": replace, "after": after,
         "itself": itself, "sizes": sizes}[sys.argv[1]](*sys.argv[2:])
    except Exception:  # noqa: BLE001
        checks[f"{sys.argv[1]} ran to its end"] = False
        note("stopped", traceback.format_exc())
    print(json.dumps({"checks": base.checks, "evidence": "\n".join(base.evidence)}))
