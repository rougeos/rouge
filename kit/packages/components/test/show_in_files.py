#!/usr/bin/env python3
""""Show in Files" (T1041; docs/proposals/show-in-files.md), in the shard's sway session and its
session bus: the real asker (show_asker.mjs, `showInFiles`) and a stand-in for Files
(app/showFiles.tsx, `serveShowRequests`) over a made-up Files in memory.

- **not-running**: a call to the name has the bus start Files with no window (`--from-bus`); a
  changed item and a folder that leads out of Files open none; the item then asked for opens it, with
  the caller's press.
- **shown**: with a window open whose filter hides every row: two items with one label, one of them
  not text, each by its exact bytes; an item directly in Files; one edited in place.
- **changed**: gone, replaced under the same name and size, a hard link to it in a replaced folder:
  the window's place is as it was, and nothing comes forward.
- **refused**: a folder that is a link out of Files, before Files' code hears of it; a second request
  meanwhile (`busy`), the first still answered; a caller in a sandbox.
- **unconfirmed**: no proof; a handler that fails, or settles late, whose `comeForward` moves
  nothing; no handler; Files stopped (which does nothing once it runs again), or gone.
- **no-press**, **later**: a window comes forward only with its request's own press, while it lives.
- **left**, **hung**, **stuck**: a caller that leaves, handlers that never settle, looks that never return.
- **unserved**: the serving thread ends under a request the app's code has: still answered.
- **unowned**, **did-not-start**: a start without the name yet takes nothing; a Files that fails to start
  is `DidNotStart`, not a Files without the request.
- **not-supported**: an app that holds Files' name and does not know the request.
- **bounds**: fields that no asker of ours sends are refused by the bus method itself.
- **logs**: no name, path or identity in any answer or log line of all of these.

Linux:

    python3 packages/components/test/show_in_files.py     # after building test/app/showFiles.tsx

Each check prints PASS or FAIL with what it saw; the exit status is the number of failures."""
import json, os, shutil, signal, struct, subprocess, sys, tempfile, time

HERE = os.path.dirname(os.path.abspath(__file__))
KIT = os.path.abspath(os.path.join(HERE, "..", "..", ".."))
sys.path.insert(0, HERE)
sys.path.insert(0, os.path.join(KIT, "tests", "lib"))
from checks import check, failures  # noqa: E402
from kitapp import CLI, NODE, PAINTER_ENV, window_rect  # noqa: E402
from compositor import wait_for  # noqa: E402
from launches import Manager, Wire, as_bus_proxy, bus_connection, call_as, env, marshal, owner_pid, raw_call, strings  # noqa: E402

BUNDLE = os.path.join(HERE, "app", "dist", "showFiles.mjs")
ASKER = os.path.join(HERE, "show_asker.mjs")
STAND_IN = os.path.join(KIT, "packages", "apps", "test", "standIn.py")
ID, PATH, INTERFACE = "com.rougeos.Files", "/com/rougeos/Files", "com.rougeos.ShowItem1"
DECLARED = {"id": ID, "runsWithoutWindow": True, "opens": ["inode/directory"], "opensWithin": "home", "size": [400, 300]}
# Every name has this in it, so that a log that says one is found.
MARK = "kitshow"
TOKEN = "kit-test-token"


class World:
    """A made-up account in memory, where each file is proven to be itself."""

    def __init__(self):
        self.root = tempfile.mkdtemp(prefix="kit-show-", dir="/dev/shm")
        self.home = os.path.join(self.root, "account")
        self.said = []
        for folder in ("files/kitshow-folder", "files/kitshow-old", "outside", "image/applications", "units"):
            os.makedirs(os.path.join(self.home if folder.startswith("files") else self.root, folder))
        with open(os.path.join(self.root, "image", "applications", ID + ".desktop"), "w") as f:
            f.write("[Desktop Entry]\nType=Application\nName=Files\nExec=/bin/false\nDBusActivatable=true\n")
        open(os.path.join(self.root, "units", f"app-{ID}.service"), "w").close()
        open(os.path.join(self.root, "units", f"{ID}.service"), "w").close()
        os.symlink(os.path.join(self.root, "outside"), self.path(b"kitshow-out"))
        self.env = env(HOME=self.home, KIT_TEST_IMAGE_SHARE=os.path.join(self.root, "image"),
                       KIT_TEST_IMAGE_UNITS=os.path.join(self.root, "units"), KIT_TEST_OWNER_UNCHECKED="1", KIT_TEST_PRESS_TOKEN=TOKEN)

    def path(self, folder, name=None):
        parts = [os.fsencode(self.home), b"files", folder] + ([name] if name is not None else [])
        return b"/".join(p for p in parts if p)

    def write(self, folder, name, text=b"eight by"):
        with open(self.path(folder, name), "wb") as f:
            f.write(text)

    def node(self, *args, timeout=40):
        p = subprocess.run([NODE, ASKER, *args], env=self.env, capture_output=True, text=True, timeout=timeout)
        return p.stdout.strip() or p.stderr.strip()[-600:]

    def measure(self, folder, name):
        """What a storage reading keeps of an item."""
        return (folder, name, *json.loads(self.node("identify", folder.hex(), name.hex())))

    def asking(self, measured):
        folder, name, folder_was, item_was = measured
        return subprocess.Popen([NODE, ASKER, "ask", folder.hex(), name.hex(), folder_was, item_was], env=self.env,
                                stdout=subprocess.PIPE, stderr=subprocess.PIPE, text=True)

    def heard(self, asking, timeout=40):
        out, err = asking.communicate(timeout=timeout)
        self.said.append(out + err)
        try:
            return json.loads(out)
        except ValueError:
            return err.strip()[-600:]

    def ask(self, measured):
        return self.heard(self.asking(measured))


class Files:
    """The stand-in, started as its package.json declares it."""

    def __init__(self, world, label, mode="", extra=None):
        self.world = world
        self.dir = os.path.join(world.root, label)
        os.makedirs(self.dir)
        with open(os.path.join(self.dir, "package.json"), "w") as f:
            json.dump({"name": "show-" + label, "private": True, "kit": DECLARED}, f)
        self.out, self.err = os.path.join(self.dir, "out.jsonl"), os.path.join(self.dir, "app.err")
        open(self.out, "w").close()
        self.go = os.path.join(self.dir, "go")
        self.variables = {"SHOW_OUT": self.out, "SHOW_MODE": mode, "SHOW_GO": self.go, "KIT_TRACE_WINDOW": "1",
                          "HOME": world.home, **PAINTER_ENV["cpu"], **(extra or {})}
        self.p = None

    def start(self):
        self.p = subprocess.Popen([NODE, CLI, "start", "--bundle", BUNDLE], cwd=self.dir, env=env(**self.variables),
                                  stdout=subprocess.DEVNULL, stderr=open(self.err, "a"))
        is_up = wait_for(lambda: owner_pid(ID) and window_rect(owner_pid(ID)) and "connected" in self.log(), 30, 0.05)
        if not is_up:
            raise RuntimeError(f"the stand-in did not start: {self.log()[-800:]}")
        return self

    def log(self):
        return open(self.err, errors="replace").read() if os.path.exists(self.err) else ""

    def events(self, kind=None):
        events = [json.loads(line) for line in open(self.out) if line.strip()]
        return [e for e in events if kind is None or e["event"] == kind]

    def forwards(self):
        """Each time the window was brought forward, and whether with a press."""
        return [json.loads(line)["press"] for line in self.log().splitlines() if '"what":"come-forward"' in line]

    def stop(self):
        pid = owner_pid(ID)
        if pid:
            os.kill(pid, signal.SIGCONT)
            os.kill(pid, signal.SIGTERM)
        if not wait_for(lambda: owner_pid(ID) is None, 10, 0.05) and pid:
            os.kill(pid, signal.SIGKILL)
        if self.p:
            self.p.wait(10)


def gv(data):
    return "[" + ", ".join(f"byte 0x{b:02x}" for b in data) + "]" if data else "@ay []"


def call(world, fields, platform="{}"):
    """The bus method as any program of the person's may call it."""
    p = subprocess.run(["gdbus", "call", "--session", "--timeout", "30", "--dest", ID, "--object-path", PATH, "--method",
                        f"{INTERFACE}.Show", *map(gv, fields), platform], capture_output=True, text=True, timeout=40)
    said = (p.stdout + p.stderr).strip()
    world.said.append(said)
    return said


def wire(measured):
    folder, name, folder_was, item_was = measured
    return [folder, name, bytes.fromhex(folder_was), bytes.fromhex(item_was)]


def refused(reason):
    return {"kind": "refused", "reason": reason}


def unconfirmed(reason):
    return {"kind": "unconfirmed", "reason": reason}


SHOWN, CHANGED = {"kind": "shown"}, {"kind": "changed"}


def not_running(world, one, gone):
    services = os.path.join(os.environ["XDG_RUNTIME_DIR"], "dbus-1", "services")
    os.makedirs(services, exist_ok=True)
    files = Files(world, "not-running")
    script, starts = os.path.join(files.dir, "start.sh"), os.path.join(files.dir, "starts")
    with open(script, "w") as f:
        f.write("#!/bin/sh\n")
        for k in ("WAYLAND_DISPLAY", "XDG_RUNTIME_DIR", "DBUS_SESSION_BUS_ADDRESS", "PATH"):
            f.write(f"export {k}='{os.environ.get(k, '')}'\n")
        f.write("".join(f"export {k}='{v}'\n" for k, v in files.variables.items()))
        f.write(f"unset KIT_NEW_INSTANCE\ncd '{files.dir}'\necho start >> '{starts}'\n")
        f.write(f"'{NODE}' '{CLI}' start --bundle '{BUNDLE}' --windowless --from-bus 2>>'{files.err}'\n")
    service = os.path.join(services, ID + ".service")
    with open(service, "w") as f:
        f.write(f"[D-BUS Service]\nName={ID}\nExec=/bin/sh {script}\n")
    subprocess.run(["gdbus", "call", "--session", "--dest", "org.freedesktop.DBus", "--object-path", "/org/freedesktop/DBus",
                    "--method", "org.freedesktop.DBus.ReloadConfig"], capture_output=True, timeout=10)
    try:
        press = f"{{'activation-token': <'{TOKEN}'>}}"
        out = call(world, wire((b"kitshow-out", *one[1:])), press)
        pid = owner_pid(ID)
        was_changed = call(world, wire(gone), press)
        time.sleep(0.5)
        before = (files.events("place"), files.forwards(), bool(pid and window_rect(pid)), [e["name"] for e in files.events("request")])
        shown = call(world, wire(one), press)
        window = wait_for(lambda: window_rect(pid), 10, 0.02)
        check("show-in-files.not-running", "'refused', 'notInHome'" in out and "'changed', ''" in was_changed
              and before == ([], [], False, [gone[1].hex()]) and "'shown', ''" in shown and bool(window)
              and files.forwards() == [True] and files.events("place")[-1]["place"]["selected"] == one[1].hex()
              and open(starts).read() == "start\n" and owner_pid(ID) == pid,
              {"out": out, "changed": was_changed, "before": before, "shown": shown, "window": window,
               "forwards": files.forwards(), "log": files.log()[-600:]})
    finally:
        files.stop()
        os.remove(service)
    return files


def body(measured):
    """The method's arguments as they go on the bus."""
    out = bytearray()
    for field in wire(measured):
        marshal(out, "ay", list(field))
    return bytes(marshal(out, "a{sv}", []))


def send_show(sock, dest, measured):
    return sock.send(dest, PATH, INTERFACE, "Show", "ayayayaya{sv}", body(measured))


def did_not_start(world, one):
    """A Files that fails to start: what its unit runs as it stops answers the request the bus holds."""
    services = os.path.join(os.environ["XDG_RUNTIME_DIR"], "dbus-1", "services")
    os.makedirs(services, exist_ok=True)
    service = os.path.join(services, ID + ".service")
    with open(service, "w") as f:
        f.write(f"[D-BUS Service]\nName={ID}\nExec=/bin/sleep 60\n")
    subprocess.run(["gdbus", "call", "--session", "--dest", "org.freedesktop.DBus", "--object-path", "/org/freedesktop/DBus",
                    "--method", "org.freedesktop.DBus.ReloadConfig"], capture_output=True, timeout=10)
    manager, w = Manager(), Wire()
    try:
        asked = send_show(w, ID, one)
        w.settled()
        t = time.monotonic_ns() // 1000
        manager.run = ["deactivating", "stop-post", t - 300_000, t - 400_000, t - 5_000_000, t - 290_000]
        p = subprocess.run([NODE, CLI, "did-not-start", ID], capture_output=True, text=True, timeout=20,
                           env={**world.env, "KIT_TEST_OWN_UNIT": "1"})
        answer = w.reply(asked, 5)
        check("show-in-files.did-not-start", p.returncode == 0 and answer and answer[0] == f"{INTERFACE}.Error.DidNotStart",
              {"answer": answer, "said": p.stderr[-300:]})
    finally:
        os.remove(service)
        manager.close()
        w.s.close()


def unowned(world, one):
    """A start that does not have the name yet takes nothing sent to its unique name."""
    holder = Wire()
    holder.own(ID)
    files = Files(world, "unowned")
    try:
        files.p = subprocess.Popen([NODE, CLI, "start", "--bundle", BUNDLE], cwd=files.dir, env=env(**files.variables),
                                   stdout=subprocess.DEVNULL, stderr=open(files.err, "a"))
        kind, serial, fields, _ = holder.next(30)
        while kind != 1:
            kind, serial, fields, _ = holder.next(30)
        # The start waits for this launch's answer, and reads its connection meanwhile.
        answer = holder.reply(send_show(holder, fields[7], one), 5)
        holder.answer(fields[7], serial, "", b"")
        files.p.wait(30)
        check("show-in-files.unowned", answer and answer[0] == f"{INTERFACE}.Error.Ending", {"answer": answer, "log": files.log()[-600:]})
    finally:
        holder.s.close()
        if files.p.poll() is None:
            files.p.kill()
            files.p.wait()
    return files


def main():
    world = World()
    folder = b"kitshow-folder"
    # Two names that show the same, one of them not text.
    odd, same, home_item = MARK.encode() + b"-\xff", (MARK + "-\ufffd").encode(), b"kitshow-at-home"
    for name in (odd, same, b"kitshow-gone", b"kitshow-replaced", b"kitshow-edited"):
        world.write(folder, name)
    world.write(b"", home_item)
    world.write(b"kitshow-old", b"kitshow-linked")
    one, other, at_home = world.measure(folder, odd), world.measure(folder, same), world.measure(b"", home_item)
    gone, replaced, edited = (world.measure(folder, b"kitshow-" + n) for n in (b"gone", b"replaced", b"edited"))
    linked = world.measure(b"kitshow-old", b"kitshow-linked")
    os.remove(world.path(folder, b"kitshow-gone"))
    # The same name and size, another file.
    world.write(folder, b"kitshow-new")
    os.rename(world.path(folder, b"kitshow-new"), world.path(folder, b"kitshow-replaced"))
    with open(world.path(folder, b"kitshow-edited"), "ab") as f:
        f.write(b" and more")
    # The same file, under its name, in another folder that took the old one's.
    os.rename(world.path(b"kitshow-old"), world.path(b"kitshow-moved"))
    os.mkdir(world.path(b"kitshow-old"))
    os.link(world.path(b"kitshow-moved", b"kitshow-linked"), world.path(b"kitshow-old", b"kitshow-linked"))
    out_of_home = (b"kitshow-out", *one[1:])
    apps = []
    try:
        apps.append(not_running(world, one, gone))

        files = Files(world, "open").start()
        apps.append(files)
        before = files.events("place"), files.forwards()
        answers = [world.ask(m) for m in (gone, replaced, linked)]
        check("show-in-files.changed", answers == [CHANGED] * 3 and (files.events("place"), files.forwards()) == before == ([], []),
              {"answers": answers, "places": files.events("place"), "forwards": files.forwards()})

        heard = len(files.events("request"))
        out = world.ask(out_of_home)
        check("show-in-files.not-in-home", out == refused("notInHome") and len(files.events("request")) == heard
              and files.events("place") == [] and files.forwards() == [], {"out": out, "requests": files.events("request")[heard:]})

        answers, places = [], []
        for measured in (one, other, at_home, edited):
            answers.append(world.ask(measured))
            place = (files.events("place") or [{"place": {}}])[-1]["place"]
            places.append([place.get("folder"), place.get("selected"), place.get("filter")])
        check("show-in-files.shown", answers == [SHOWN] * 4 and places == [[m[0].hex(), m[1].hex(), ""] for m in (one, other, at_home, edited)]
              and files.forwards() == [True] * 4, {"answers": answers, "places": places, "forwards": files.forwards()})

        # A call with no press: the place is visited, and no window comes forward, by no other token and
        # not by the app's own right.
        shown_before = files.log().count('"what":"show-window"')
        out = call(world, wire(other))
        time.sleep(0.5)
        check("show-in-files.no-press", "'shown', ''" in out and files.forwards()[4:] == [False] and files.log().count('"what":"show-window"') == shown_before,
              {"out": out, "forwards": files.forwards()})

        # Past a second, so that none of these is refused for the rate (10 calls a second).
        time.sleep(1.1)
        bad = [[b"/etc", *wire(one)[1:]], [folder, b"a/b", *wire(one)[2:]], [folder, odd, b"", wire(one)[3]],
               [folder, odd, bytes(257), wire(one)[3]]]
        said = [call(world, fields) for fields in bad]
        # A body over its bound: a folder of 70,000 bytes, three empty arrays and an empty table.
        long = struct.pack("<I", 70_000) + b"a" * 70_000 + b"\0" * 20
        said.append(call_as(lambda: None, "Show", "ayayayaya{sv}", long, to=(ID, PATH, INTERFACE)).get("said", ""))
        # However many are not taken, the log has one line a second.
        lines = files.log().count("is not taken")
        check("show-in-files.bounds", all(f"{INTERFACE}.Error.Failed" in s for s in said) and "too long" in said[-1] and 1 <= lines <= 2,
              {"said": [s[-160:] for s in said], "lines": lines})
        # Past 10 calls in a second from one caller: busy, and nothing is read.
        time.sleep(1.1)
        with bus_connection() as s:
            for serial in range(2, 18):
                raw_call(s, serial, ID, PATH, INTERFACE, "Show", "ayayayaya{sv}", b"\0" * 24)
            said, until = b"", time.monotonic() + 10
            s.settimeout(0.1)
            while time.monotonic() < until and said.count(b".Error.") < 16:
                try:
                    said += s.recv(65536)
                except TimeoutError:
                    pass
        busy, read = said.count(f"{INTERFACE}.Error.Busy".encode()), said.count(f"{INTERFACE}.Error.Failed".encode())
        check("show-in-files.rate", busy >= 6 and read <= 10 and busy + read == 16, {"busy": busy, "read": read})
        files.stop()

        files = Files(world, "hold", "hold").start()
        apps.append(files)
        first = world.asking(one)
        is_held = wait_for(lambda: files.events("request"), 10, 0.02)
        second = call(world, wire(other))
        open(files.go, "w").close()
        first = world.heard(first)
        check("show-in-files.busy", bool(is_held) and "'refused', 'busy'" in second and first == SHOWN and len(files.events("request")) == 1,
              {"first": first, "second": second, "requests": files.events("request")})
        files.stop()

        uid = os.getuid()
        files = Files(world, "sandbox", extra={"KIT_TEST_OWN_USERNS": f"{uid:>10} {uid:>10} {1:>10}\n"}).start()
        apps.append(files)
        # Nothing of its body is read: four empty arrays of bytes and an empty table.
        boxed = call_as(as_bus_proxy, "Show", "ayayayaya{sv}", b"\0" * 24, to=(ID, PATH, INTERFACE))
        check("show-in-files.sandboxed", "org.freedesktop.DBus.Error.AccessDenied" in boxed.get("said", "") and files.events() == [] and files.forwards() == [],
              {"sandbox": boxed, "events": files.events()})
        files.stop()

        for mode, expected in (("unproven", unconfirmed("noProof")), ("throw", unconfirmed("noAnswer")), ("superseded", unconfirmed("noAnswer"))):
            files = Files(world, mode, mode).start()
            apps.append(files)
            answer = world.ask(one)
            check(f"show-in-files.{mode}", answer == expected and files.events("place") == [] and files.forwards() == [],
                  {"answer": answer, "forwards": files.forwards()})
            files.stop()

        files = Files(world, "silent", "silent").start()
        apps.append(files)
        started = time.monotonic()
        answer = world.ask(one)
        took = time.monotonic() - started
        came = wait_for(lambda: files.events("came-late"), 10, 0.02)
        time.sleep(0.3)
        check("show-in-files.late", answer == unconfirmed("noAnswer") and 4.5 < took < 12 and bool(came) and came[0]["isWaitedFor"] is False
              and bool(files.events("aborted")) and files.forwards() == [],
              {"answer": answer, "took": round(took, 1), "events": files.events(), "forwards": files.forwards()})
        files.stop()

        files = Files(world, "stopped").start()
        apps.append(files)
        os.kill(owner_pid(ID), signal.SIGSTOP)
        started = time.monotonic()
        answer = world.ask(one)
        took = time.monotonic() - started
        os.kill(owner_pid(ID), signal.SIGCONT)
        time.sleep(2)
        check("show-in-files.stopped", answer == unconfirmed("noAnswer") and 15 < took < 30 and files.events() == [] and files.forwards() == [],
              {"answer": answer, "took": round(took, 1), "events": files.events(), "forwards": files.forwards()})
        files.stop()

        files = Files(world, "gone", "hold").start()
        apps.append(files)
        asking = world.asking(one)
        wait_for(lambda: files.events("request"), 10, 0.02)
        os.kill(owner_pid(ID), signal.SIGKILL)
        answer = world.heard(asking)
        check("show-in-files.gone", answer == unconfirmed("noAnswer"), {"answer": answer})
        files.stop()

        # A window asked for by its name that opens once the request is over: it does not come forward.
        files = Files(world, "later", "later").start()
        apps.append(files)
        answer = world.ask(one)
        came = wait_for(lambda: files.forwards(), 10, 0.02)
        time.sleep(0.3)
        check("show-in-files.later", answer == CHANGED and bool(came) and files.forwards() == [False], {"answer": answer, "forwards": files.forwards()})
        files.stop()

        # A caller that leaves ends its request at once.
        files = Files(world, "left", "hold").start()
        apps.append(files)
        caller = Wire()
        send_show(caller, ID, one)
        wait_for(lambda: files.events("request"), 10, 0.02)
        caller.s.close()
        aborted = wait_for(lambda: files.events("aborted"), 2, 0.02)
        check("show-in-files.left", bool(aborted), {"events": files.events()})
        files.stop()

        # Handlers that never settle: two at most. A caller whose request got no answer waits.
        files = Files(world, "hung", "hold").start()
        apps.append(files)
        answers = [world.ask(one), world.ask(one)]
        for _ in range(2):
            time.sleep(5.2)
            answers.append(world.ask(one))
        check("show-in-files.hung", answers == [unconfirmed("noAnswer"), refused("busy"), unconfirmed("noAnswer"), unconfirmed("noAnswer")]
              and len(files.events("request")) == 2, {"answers": answers, "requests": len(files.events("request"))})
        files.stop()

        # Looks that hang, on a folder that never answers, keep no launch from being judged.
        slow = os.path.join(world.home, "files", "kit-slow-kitshow")
        os.makedirs(slow)
        files = Files(world, "stuck", extra={"KIT_TEST_SLOW_STAT_MS": "60000"}).start()
        apps.append(files)
        answers = []
        for n in range(4):
            time.sleep(5.2 if n else 0)
            answers.append(call(world, [b"kit-slow-kitshow", *wire(one)[1:]]))
        opened = subprocess.run(["gdbus", "call", "--session", "--timeout", "10", "--dest", ID, "--object-path", PATH, "--method",
                                 "org.freedesktop.Application.Open", f"['file://{world.home}/files/kitshow-folder']", "{}"], capture_output=True, text=True, timeout=20)
        check("show-in-files.stuck", all("'unconfirmed', 'noProof'" in a for a in answers) and opened.returncode == 0,
              {"answers": [a[-80:] for a in answers], "open": opened.returncode, "said": opened.stderr[-200:]})
        files.stop()

        # The serving thread ends under a request that the app's code has: it is still answered.
        files = Files(world, "unserved", "hold", extra={"KIT_TEST_PANIC_IN_CALL": "Activate"}).start()
        apps.append(files)
        caller = Wire()
        asked = send_show(caller, ID, one)
        wait_for(lambda: files.events("request"), 10, 0.02)
        subprocess.run(["gdbus", "call", "--session", "--timeout", "5", "--dest", ID, "--object-path", PATH, "--method",
                        "org.freedesktop.Application.Activate", "{}"], capture_output=True, timeout=10)
        answer = caller.reply(asked, 10)
        check("show-in-files.unserved", answer is not None and answer[0] == "return" and strings(answer[1]) == ["unconfirmed", "noAnswer"],
              {"answer": str(answer)})
        caller.s.close()
        files.p.kill()
        files.stop()

        apps.append(unowned(world, one))
        did_not_start(world, one)

        taking = subprocess.Popen(["python3", STAND_IN, "taking", ID, os.path.join(world.root, "taken")], stdout=subprocess.DEVNULL)
        try:
            wait_for(lambda: owner_pid(ID), 10, 0.05)
            answer = world.ask(one)
            check("show-in-files.not-supported", answer == refused("notSupported"), {"answer": answer})
        finally:
            taking.kill()
            taking.wait()

        # What was said by both ends, and by every log: none of a name, a path or an identity.
        logs = "".join(app.log() for app in apps) + "".join(world.said)
        secrets = [MARK + "-", "kitshow-at-home", world.home, repr(odd)[2:-1], ",".join(map(str, odd))]
        secrets += [identity for m in (one, other, at_home, gone, replaced, linked) for identity in m[2:]]
        found = [s for s in secrets if s.lower() in logs.lower()]
        where = [line[-300:] for line in logs.splitlines() if any(s.lower() in line.lower() for s in found)][:4]
        check("show-in-files.logs", not found and "a request to show an item failed: Error EIO" in logs, {"found": found, "lines": where})
    finally:
        for app in apps:
            app.stop()
        shutil.rmtree(world.root, ignore_errors=True)
    return len(failures)


if __name__ == "__main__":
    sys.exit(main())
