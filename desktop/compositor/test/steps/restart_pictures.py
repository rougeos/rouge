"""The windows' pictures that are kept over a restart (T426, T2695; restart_pictures.rs):
when they are taken, of which apps, and that each is gone from the disk and from memory as
soon as it is not needed. The store is the checks' folder; a build for people has none.
Each rule of deletion was seen to fail with it taken out."""

import json
import os
import struct
import time
import zlib

SECONDS = (8, 8)  # pixman and gles, as measured in a build machine

MAIL, WEB = "org.example.Mail", "org.example.Web"
COLOR = (0xaa, 0x55, 0x33, 255)


def middle(path):
    """The size of one of the pictures, and its pixel in the middle (PNG, RGBA, 8 bits)."""
    data = open(path, "rb").read()
    at, packed, size = 8, b"", None
    while at < len(data):
        length, kind = struct.unpack(">I4s", data[at:at + 8])
        if kind == b"IHDR":
            size = struct.unpack(">II", data[at + 8:at + 16])
        elif kind == b"IDAT":
            packed += data[at + 8:at + 8 + length]
        at += 12 + length
    w, h = size
    raw, stride, above, rows = zlib.decompress(packed), w * 4, bytearray(w * 4), []
    for y in range(h):
        kind, row = raw[y * (stride + 1)], bytearray(raw[y * (stride + 1) + 1:(y + 1) * (stride + 1)])
        for i in range(stride):
            a, b, c = row[i - 4] if i >= 4 else 0, above[i], above[i - 4] if i >= 4 else 0
            p = a + b - c
            paeth = min((abs(p - a), 0, a), (abs(p - b), 1, b), (abs(p - c), 2, c))[2]
            row[i] = (row[i] + (0, a, b, (a + b) // 2, paeth)[kind]) & 255
        rows.append(row)
        above = row
    return size, tuple(rows[h // 2][(w // 2) * 4:(w // 2) * 4 + 4])


def step(hc, renderer, target, work):
    rt = os.path.join(work, f"{renderer}-restart-pictures")
    kept, pics, flatpak, folder, tools, creds = (os.path.join(rt, d) for d in ("state", "pictures", "flatpak", "shell.d", "bin", "creds"))
    for d in (rt, kept, folder, tools, creds):
        os.mkdir(d, 0o700)
    for app, categories in ((MAIL, "Network;Email;"), (WEB, "Network;WebBrowser;")):
        active = os.path.join(flatpak, "app", app, "current", "active")
        os.makedirs(os.path.join(active, "export", "share", "applications"))
        with open(os.path.join(active, "metadata"), "w") as f:
            f.write(f"[Application]\nname={app}\n")
        with open(os.path.join(active, "export", "share", "applications", app + ".desktop"), "w") as f:
            f.write(f"[Desktop Entry]\nCategories={categories}\n")
    probe = os.path.abspath(os.path.join(target, "examples", "probe-client"))
    listener = hc.socket.socket(hc.socket.AF_UNIX, hc.socket.SOCK_STREAM)
    listener.bind(os.path.join(rt, "desk.sock"))
    listener.listen(4)
    with open(os.path.join(folder, "desk.shell"), "w") as f:
        f.write(f"command = {probe} --connect {os.path.join(rt, 'desk.sock')}\nfeed = yes\nrestores = yes\n")
    note = hc.socket.socket(hc.socket.AF_UNIX, hc.socket.SOCK_DGRAM)
    note.bind(os.path.join(rt, "notify"))
    with open(os.path.join(tools, "systemctl"), "w") as f:
        f.write("#!/bin/sh\nexit 0\n")
    os.chmod(os.path.join(tools, "systemctl"), 0o755)
    record = os.path.join(kept, "windows.json")
    now, opened, n = {}, [], [0]

    def says(ok, what):
        return hc.check(ok, f"{renderer}: {what} (T2695)")

    def begin(speed=None, shift=False):
        n[0] += 1
        env = {"ROUGE_COMPOSITOR_TEST_INPUT": "1", "ROUGE_COMPOSITOR_TEST_PICTURES": pics, "STATE_DIRECTORY": kept, "FLATPAK_USER_DIR": flatpak,
               "NOTIFY_SOCKET": note.getsockname(), "PATH": tools + ":" + os.environ.get("PATH", ""), "DBUS_SYSTEM_BUS_ADDRESS": f"unix:path={rt}/bus-{n[0]}",
               "CREDENTIALS_DIRECTORY": creds}
        if speed:
            env["ROUGE_COMPOSITOR_TEST_RESTORE_SPEED"] = str(speed)
        permit = os.path.join(creds, "permit")
        if shift:
            env["ROUGE_COMPOSITOR_TEST_SHIFT"] = "1"
            with open(permit, "w") as f:
                f.write(str(time.clock_gettime_ns(time.CLOCK_BOOTTIME) // 1000 + 15_000_000))
        elif os.path.exists(permit):
            os.remove(permit)
        now["login"] = hc.LoginBus(f"{rt}/bus-{n[0]}")
        now["name"] = f"wayland-pics-{renderer}-{n[0]}"
        now["comp"], now["ctl"], now["env"], now["log"] = hc.start(renderer, target, rt, now["name"], env, ("--shell-folders", folder))
        now["desk"] = hc.ShellProbe(listener)
        hc.wait_for(lambda: now["login"].lines, 5)

    def end(kill=False):
        if kill:
            now["comp"].kill()
            now["comp"].wait()
            now["log"].close()
        else:
            hc.stop(now["comp"], now["log"])
        now["desk"].close()
        for p, box in opened:
            p.close()
            box.close()
        opened.clear()

    def app(id):
        """A window of the app in a sandbox of its own, once it has been seen."""
        box = hc.Sandbox(rt, f"box-{n[0]}-{len(opened)}", os.path.join(rt, now["name"]), engine="org.flatpak", app=id, instance=f"{n[0]}{len(opened)}")
        p = hc.Probe(target, {k: v for k, v in dict(now["env"], WAYLAND_DISPLAY=box.path).items() if k != "PROBE_CONTROL"})
        opened.append((p, box))
        p(f"s open w{len(opened)} 300 200 aa5533 server")
        x = 20 + 340 * (len(opened) - 1)
        title = f"title of w{len(opened)}"
        hc.wait_for(lambda: any(w["title"] == title and w["mapped"] for w in windows()), 5)
        w = next(w for w in windows() if w["title"] == title)
        hc.ask(now["ctl"], {"cmd": "test_drag", "x": w["x"] + 100, "y": w["y"] - 10, "to_x": x + 100, "to_y": 50})
        hc.wait_for(lambda: any(w["title"] == title and w["seen"] for w in windows()), 5)

    def windows():
        return hc.ask(now["ctl"], {"cmd": "windows"})["windows"]

    def files():
        return sorted(os.listdir(pics))

    def held():
        return hc.ask(now["ctl"], {"cmd": "test_places"})["pictures"]["held"]

    def numbers():
        """The pictures' numbers in the record, by app."""
        return {e["app"]: str(e["picture"]) for e in json.load(open(record))["entries"] if "picture" in e}

    def shuts_down(is_so=True):
        now["login"].stops(is_so)

    def answered():
        return now["login"].is_let_go(0)

    def restarted():
        """A session with a window of each app, restarted: what lies in the store then."""
        begin()
        app(MAIL)
        shuts_down()
        answered()
        end()
        return files()

    try:
        # Which, and when.
        begin()
        app(MAIL)
        app(WEB)
        time.sleep(0.3)
        says(files() == [], f"nothing is pictured while the person works: {files()}")
        began = time.monotonic()
        shuts_down()
        let = answered()
        took = time.monotonic() - began
        got = files()
        entries = sorted(e["app"] for e in json.load(open(record))["entries"])
        says(let and took < 1.5 and entries == [MAIL, WEB] and list(numbers()) == [MAIL] and got == [numbers()[MAIL]],
             f"a restart keeps both apps and one picture, none of the browser, within its second: {entries} {numbers()} {got} {took:.2f} s")
        picture = middle(os.path.join(pics, got[0])) if got else None
        says(picture == ((150, 100), COLOR), f"it is the window at half its size: {picture}")
        says(os.stat(pics).st_mode & 0o777 == 0o700 and all(os.stat(os.path.join(pics, f)).st_mode & 0o777 == 0o600 for f in got), "the folder and its files are the person's alone")
        shuts_down(False)
        says(bool(hc.wait_for(lambda: files() == [], 3)), f"a shutdown that is called off removes it at once: {files()}")
        end()

        # A sign-out takes none.
        begin()
        app(MAIL)
        s = hc.socket.socket(hc.socket.AF_UNIX, hc.socket.SOCK_STREAM)
        s.connect(os.path.join(rt, "rouge-compositor", "session"))
        s.sendall(b'{"method":"com.rougeos.Session.Ending"}\0')
        s.settimeout(3)
        s.recv(4096)
        says(files() == [] and numbers() == {}, f"a sign-out takes no picture: {files()} {numbers()}")
        end()

        # The box without its tick, and the setting off, said after the end was.
        for word, more, what in (("end", {"on": False}, "the box without its tick"), ("setting", {"on": False}, "the setting off")):
            begin()
            app(MAIL)
            shuts_down()
            answered()
            had = files()
            now["desk"]("feed-write " + (json.dumps({"restore": word, **more}) + "\n").encode().hex())
            says(len(had) == 1 and bool(hc.wait_for(lambda: files() == [], 3)), f"{what} removes what was taken: {had} {files()}")
            end()
        # (The setting is on again for what follows.)
        with open(record) as f:
            kept_as = json.load(f)
        kept_as["is_on"] = True
        with open(record, "w") as f:
            json.dump(kept_as, f)

        # Read and deleted; in memory until the window is there.
        had = restarted()
        says(len(had) == 1, f"a restart has its picture on the disk: {had}")
        begin()
        says(bool(hc.wait_for(lambda: files() == [] and len(held()) == 1, 3)), f"the next start reads it and removes its file: {files()} {held()}")
        start = lambda: json.loads(json.loads(now["desk"]("feed"))["lines"][-1])["restore"]["start"]
        says(bool(hc.wait_for(lambda: start() == [MAIL], 3)), f"and then the app is to be started: {start()}")
        app(MAIL)
        says(held() == [], f"its window there, the picture is gone from memory: {held()}")
        end()

        # The compositor ends in the middle.
        restarted()
        begin()
        hc.wait_for(lambda: len(held()) == 1, 3)
        end(kill=True)
        left = files()
        begin()
        time.sleep(0.3)
        says(left == [] and files() == [] and held() == [], f"ended with the picture in memory, nothing is left for the next: {left} {files()} {held()}")
        end()

        # Never back.
        restarted()
        begin(speed=40)
        had = bool(hc.wait_for(lambda: len(held()) == 1, 2))
        says(had and bool(hc.wait_for(lambda: held() == [], 8)), f"a window that never comes back loses its picture with its turn: {had} {held()}")
        end()

        # Unreadable.
        got = restarted()
        with open(os.path.join(pics, got[0]), "w") as f:
            f.write("no picture")
        begin()
        time.sleep(0.5)
        says(files() == [] and held() == [], f"one that cannot be read is removed: {files()} {held()}")
        end()

        # Shift, the setting off, and a file that no entry names.
        for shift, is_on, what in ((True, True, "with Shift held"), (False, False, "with the setting off")):
            os.path.exists(record) and os.remove(record)
            restarted()
            with open(record) as f:
                kept_as = json.load(f)
            kept_as["is_on"] = is_on
            with open(record, "w") as f:
                json.dump(kept_as, f)
            had = files()
            begin(shift=shift)
            says(len(had) == 1 and bool(hc.wait_for(lambda: files() == [], 3)) and not hc.wait_for(lambda: held(), 0.5), f"{what} the file is removed and nothing kept: {had} {files()} {held()}")
            end()
        os.remove(record)
        with open(os.path.join(pics, "12345"), "w") as f:
            f.write("left by nobody")
        begin()
        says(bool(hc.wait_for(lambda: files() == [], 3)), f"a file that no entry names is removed: {files()}")
        end()
    finally:
        if now.get("comp") and now["comp"].poll() is None:
            end(kill=True)
        listener.close()
        note.close()
