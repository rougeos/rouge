#!/usr/bin/env python3
"""A folder in the dock (T774) as it ships, in the desktop's one program under our compositor. Downloads has
1,000 files as the desktop starts:

- it stands last in the row, after a line of its own; with no such folder there is neither, and it goes and
  comes back with the folder;
- a press opens its card, which is whole from its first picture on: the newest 60 in their order, the count of
  all, and the files' small pictures;
- on a low screen it is as high as there is room, its title in sight;
- a file that comes, is renamed or goes does so in the open card;
- one that is still being written has its kind's icon, with no flicker, and its picture once it is whole;
- the card opened with the pointer has the keyboard: Return and Space on Open Folder and on an item press it, Tab shows the ring,
  Escape and a press elsewhere give the window the keyboard back (T3048);
- a press on an item opens that file and no other, also one with an odd name, in the app for its kind; Open
  Folder opens the folder; the card is away at once. One that no app opens is left to Files;
- a file whose app ends before it has a window leaves the mark for that on the app's tile;
- as a list it is a standard menu of the newest files, and no card with it; it stays so after a restart;
- no file's name is in the program's log;
- what it costs while nobody opens it: the processor's time for 1,000 files that arrive in a second.

The picture helper is a stand-in (pictureStandIn.py), which a copy of the program's bundle names in its place.
A folder that may not be read is in the plain tests alone (folderItems.test.mjs): the checks may run as root.

The compositor's binary as for the dock's check. Linux:

    python3 ../desktop/apps/shell-dock/test/folders.py

Each check prints PASS or FAIL with what it saw; the exit status is the number of failures."""
import os, shutil, sqlite3, struct, sys, time, zlib

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from dock import BUNDLE, COMPOSITOR, FAKE_UNITS, FILES, KEPT, KIT, MAIL, RIGHT, SCREEN, Dock, Manager, ask, check, failures, near, pixel, wait_for, within  # noqa: E402
from pixels import png_rows  # noqa: E402

FOLDER = "folder-downloads"
ITEM, CARD = f"dock-{FOLDER}", f"dock-{FOLDER}-card"
READER = "org.example.Reader"
HELPER = "/usr/libexec/rouge/picture-helper"
RED, BLUE = (210, 40, 40), (40, 60, 210)
# In the name of a file here: no log may have it.
PRIVATE = "Quarterly"
ODD = f"{PRIVATE} 50% #1 'plan'\n--and; $(more) é.txt"


def png(color, side=64):
    raw = b"".join(b"\0" + bytes((*color, 255)) * side for _ in range(side))
    chunk = lambda kind, data: struct.pack(">I", len(data)) + kind + data + struct.pack(">I", zlib.crc32(kind + data))  # noqa: E731
    return b"\x89PNG\r\n\x1a\n" + chunk(b"IHDR", struct.pack(">IIBBBBB", side, side, 8, 6, 0, 0, 0)) + chunk(b"IDAT", zlib.compress(raw)) + chunk(b"IEND", b"")


def write(path, data=b"x"):
    with open(path, "wb") as f:
        f.write(data)


class Folders(Dock):
    # Not in /tmp: no app is given a file from there (packages/apps, `temporaryFolder`).
    made_in = os.path.expanduser("~")

    def __init__(self, fill=lambda path: None, **more):
        bundle = os.path.join(os.path.dirname(BUNDLE), "folders.mjs")
        with open(BUNDLE) as f:
            text = f.read()
        assert text.count(HELPER) == 1, f"the bundle names the picture helper {text.count(HELPER)} times"
        with open(bundle, "w") as f:
            f.write(text.replace(HELPER, os.path.join(KIT, "..", "desktop", "apps", "shell-dock", "test", "pictureStandIn.py")))

        def prepare(desktop):
            for id, kind in ((READER, "text/plain"), (FILES, "inode/directory"), (MAIL, "application/pdf")):
                script = desktop.at(f"{id}.open.sh")
                with open(script, "w") as f:
                    f.write(f'printf "%s" "$1" >{desktop.at(id)}.new; mv {desktop.at(id)}.new {desktop.at(id)}.opened\n')
                desktop.install(id, id.split(".")[-1], f"/bin/sh {script} %f", image=True)
                with open(desktop.at("image", "share", "applications", f"{id}.desktop"), "a") as f:
                    f.write(f"MimeType={kind};\n")
            # What the image says of a file's kind, by its name.
            kinds = desktop.at("image", "share", "mime")
            os.makedirs(kinds, exist_ok=True)
            write(os.path.join(kinds, "globs2"), b"50:application/pdf:*.pdf\n50:image/png:*.png\n50:text/plain:*.txt\n")
            fill(desktop.downloads())

        super().__init__(downloads=prepare, bundle=bundle, **more)

    def folder(self):
        return self.node(ITEM)

    def card(self):
        return self.node(CARD)

    def items(self):
        """The card's, by their names, in their order."""
        return {node["label"]: node for node in within(self.card() or {}) if (node.get("id") or "").startswith(f"{CARD}-item-")}

    def title(self):
        return [node.get("label") for node in within(self.node(f"{CARD}-title") or {}) if node.get("label")]

    def thumb(self, item):
        """The middle of an item's picture, on the screen."""
        x, y, w, _ = item["bounds"]
        return round(x + w / 2), round(SCREEN[1] - (self.usable() + 28 + 36) + y + 8 + 28 + 14)

    def color(self, point, data=None):
        """At a point of the first line. Only the rows down to it are read: all take a second."""
        x, y = point
        return pixel(png_rows(data or ask(self.ctl, {"cmd": "picture"})["png"], y + 1), x, y)

    def click(self, x, y):
        for state in ("press", "release"):
            ask(self.ctl, {"cmd": "test_button", "x": x, "y": y, "state": state})

    def open_card(self):
        self.press(FOLDER)
        return bool(wait_for(self.items, 5, 0.01))

    def opened(self, id, timeout=5):
        """The path that the app was given; then it is forgotten."""
        told = self.at(f"{id}.opened")
        if not wait_for(lambda: os.path.exists(told), timeout, 0.02):
            return None
        with open(told, "rb") as f:
            path = f.read()
        os.remove(told)
        return path

    def pick_view(self, value):
        self.press(FOLDER, RIGHT)
        row = f"{ITEM}-place-menu-{value}"
        is_there = wait_for(lambda: self.node(row), 5, 0.02)
        if is_there:
            self.app.act(row, surface="dock")
        return bool(is_there) and bool(wait_for(lambda: self.node(row) is None, 5, 0.02))

    def processes(self):
        """The desktop's program: node with this check's bundle, and none of what it started."""
        found = []
        for pid in filter(str.isdigit, os.listdir("/proc")):
            try:
                with open(f"/proc/{pid}/cmdline", "rb") as f:
                    if b"folders.mjs" in f.read() and os.path.basename(os.readlink(f"/proc/{pid}/exe")).startswith("node"):
                        found.append(pid)
            except OSError:
                pass  # It ended.
        assert found, "the program is not among the processes"
        return found

    def seconds(self):
        """The processor's time that the program has taken, in all of its threads."""
        total = 0
        for pid in self.processes():
            with open(f"/proc/{pid}/stat") as f:
                fields = f.read().rsplit(")", 1)[1].split()
            total += int(fields[11]) + int(fields[12])
        return total / os.sysconf("SC_CLK_TCK")

    def megabytes(self):
        total = 0
        for pid in self.processes():
            with open(f"/proc/{pid}/smaps_rollup") as f:
                total += next(int(line.split()[1]) for line in f if line.startswith("Pss:"))
        return total / 1024


def thousand(path):
    for i in range(984):
        write(os.path.join(path, f"old {i}.txt"))
    time.sleep(0.02)
    for i in range(16):
        write(os.path.join(path, f"photo {i:02}.png"), png(RED if i % 2 else BLUE))
        time.sleep(0.005)


def as_a_card():
    d = Folders(thousand)
    path = d.downloads()
    try:
        d.is_there()
        there = wait_for(d.folder, 10)
        wait_for(lambda: d.row() == KEPT, 10)
        left = {id: d.node(f"dock-{id}")["bounds"][0] for id in (KEPT[-1], FOLDER)}
        bar = d.bar()["bounds"]
        check("folders.last-after-a-line", bool(there) and there.get("label") == "Downloads" and left[FOLDER] - left[KEPT[-1]] == 48 + 12 + 1 + 12 and bar[0] + bar[2] - left[FOLDER] == 48 + 12,
              {"folder": there and {k: there.get(k) for k in ("label", "role", "bounds")}, "lefts": left, "bar": bar})

        # The pictures are read ahead: two seconds after the files were written, and one by one.
        time.sleep(6)
        before = ask(d.ctl, {"cmd": "picture"})["png"]
        at = time.monotonic()
        d.press(FOLDER)
        seen, end = [], time.monotonic() + 1.2
        while time.monotonic() < end:
            seen.append((round((time.monotonic() - at) * 1000), ask(d.ctl, {"cmd": "picture"})["png"]))
        items = d.items()
        want = [f"photo {i:02}.png" for i in reversed(range(16))]
        names = list(items)
        check("folders.the-newest-in-their-order", names[:16] == want and len(names) == 60 and all(name.startswith("old ") for name in names[16:]) and d.title() == ["Downloads", "1,000 items"],
              {"first": names[:3], "count": len(names), "title": d.title()})
        # In each picture that has the card, all that is in sight of the first line is there. While the card
        # comes all of it is a part of the way from the desktop to its color, the same part for all: so a
        # picture's place is nearer to the picture on that way than to the card without one.
        first = [d.thumb(items[name]) for name in want[:4]]
        ground = (first[0][0] - 40, first[0][1])
        points = [ground, *first]
        read = {}

        def colors(data):
            """Many are the same picture, and one takes half a second to read."""
            rows = read[data] = read.get(data) or png_rows(data, ground[1] + 1)
            return [pixel(rows, *point) for point in points]

        under, rest = colors(before), colors(seen[-1][1])
        far = max(range(3), key=lambda c: abs(rest[0][c] - under[0][c]))
        shown, whole = [], []
        for ms, data in seen:
            if len(shown) == 12:
                break  # The entrance is over.
            now = colors(data)
            if not near(now[0], under[0], 24):
                shown.append(ms)
                part = (now[0][far] - under[0][far]) / (rest[0][far] - under[0][far])
                on_the_way = lambda at, to: [a + part * (b - a) for a, b in zip(at, to)]
                off = lambda a, b: sum(abs(p - q) for p, q in zip(a, b))
                if all(off(now[i], on_the_way(under[i], rest[i])) < off(now[i], on_the_way(under[i], rest[0])) for i in range(1, 5)):
                    whole.append(ms)
        at_rest = all((r > b if i % 2 == 0 else b > r) and abs(r - b) > 24 for i, (r, _, b) in enumerate(rest[1:]))
        check("folders.whole-from-its-first-picture", at_rest and len(shown) > 0 and shown == whole, {"ms_after_the_press": shown[:4], "pictures": len(shown), "whole": len(whole), "at_rest": rest})
        print(f"MEASURE folders: with 1,000 files the card is on the screen {shown[0] if shown else None} ms after the press, at the latest", flush=True)

        # What changes while it is open.
        write(os.path.join(path, "came.txt"))
        came = wait_for(lambda: list(d.items())[:1] == ["came.txt"] and d.title()[1:] == ["1,001 items"], 3, 0.02)
        id = d.items().get("came.txt", {}).get("id")
        os.rename(os.path.join(path, "came.txt"), os.path.join(path, "renamed.txt"))
        renamed = wait_for(lambda: list(d.items())[:1] == ["renamed.txt"], 3, 0.02)
        same = d.items().get("renamed.txt", {}).get("id") == id
        os.remove(os.path.join(path, "renamed.txt"))
        went = wait_for(lambda: list(d.items())[:1] == [want[0]] and d.title()[1:] == ["1,000 items"], 3, 0.02)
        check("folders.a-file-that-comes-is-renamed-and-goes", bool(came and renamed and same and went), {"came": bool(came), "renamed": bool(renamed), "the_same_item": same, "went": bool(went)})

        # On a screen of 600x400 points: its title is in sight, and its list gives way.
        d.key(1)
        wait_for(lambda: d.card() is None, 2, 0.01)
        ask(d.ctl, {"cmd": "set_scale", "scale": 2})
        time.sleep(0.5)
        d.app.act(f"{ITEM}", surface="dock")
        wait_for(d.items, 5, 0.02)
        time.sleep(0.6)
        _, top, _, height = (d.card() or {"bounds": [0, 0, 0, 0]})["bounds"]
        title = (d.node(f"{CARD}-title") or {"bounds": [0, 0, 0, 0]})["bounds"]
        over = 400 - 152
        check("folders.no-higher-than-its-room", height > 200 and over + top >= 28 and top + height == 32 + 36 and title[1] > top, {"from_the_screens_top": over + top, "high": height, "title_under_its_top": title[1] - top})
        d.key(1)
        ask(d.ctl, {"cmd": "set_scale", "scale": 1})
        time.sleep(0.5)
        d.open_card()
        time.sleep(0.6)

        # A picture that is written a part at a time.
        whole = png(RED, 160)
        slow = os.path.join(path, "slow.png")
        taken = []
        with open(slow, "wb") as f:
            for i in range(12):
                f.write(whole[i * len(whole) // 12:(i + 1) * len(whole) // 12])
                f.flush()
                time.sleep(0.25)
                item = d.items().get("slow.png")
                if item:
                    taken.append((d.thumb(item), ask(d.ctl, {"cmd": "picture"})["png"]))
        after = time.monotonic()
        is_red = lambda: near(d.color(d.thumb(d.items()["slow.png"])), RED, 8)  # noqa: E731
        pictured = wait_for(is_red, 8, 0.1)
        waited = time.monotonic() - after
        colors = {d.color(point, data) for point, data in taken}  # Read now: it takes longer than the writer's pauses may.
        check("folders.one-being-written-has-no-picture-and-no-flicker", len(colors) == 1 and not near(next(iter(colors)), RED, 60), {"colors_while_written": sorted(colors)})
        check("folders.its-picture-once-it-is-whole", bool(pictured) and waited > 1.5, {"seconds_after_the_last_write": round(waited, 1)})
        # And one that changes keeps its picture until there is the new one: in every picture that differs.
        point, taken = d.thumb(d.items()["slow.png"]), {}
        write(slow, png(BLUE, 160))
        end = time.monotonic() + 5
        while time.monotonic() < end:
            taken.setdefault(ask(d.ctl, {"cmd": "picture"})["png"])
        colors = {d.color(point, data) for data in taken}
        check("folders.one-that-changes-keeps-its-picture-meanwhile", len(colors) == 2 and all(near(c, RED, 8) or near(c, BLUE, 8) for c in colors), {"colors": sorted(colors), "pictures": len(taken)})
        os.remove(slow)

        # Opening.
        write(os.path.join(path, ODD))
        shown = ODD.replace("\n", " ")
        wait_for(lambda: shown in d.items(), 3, 0.02)
        d.app.act(d.items()[shown]["id"], surface="dock")
        away = wait_for(lambda: d.card() is None, 1, 0.01)
        given = d.opened(READER)
        # The app's own, and not Files, which has what no app opens.
        files = d.opened(FILES, 0.5)
        check("folders.a-press-opens-that-file", given == os.path.join(path, ODD).encode() and files is None and bool(away), {"given": given, "files": files, "card_away": bool(away)})
        d.open_card()
        d.app.act(f"{CARD}-files", surface="dock")
        given = d.opened(FILES)
        check("folders.open-folder", given == path.encode() and bool(wait_for(lambda: d.card() is None, 1, 0.01)), {"given": given})
        # No app here opens a picture, and the stand-in for Files cannot be asked to show one.
        d.open_card()
        d.app.act(d.items()[want[0]]["id"], surface="dock")
        at = time.monotonic()
        given = d.opened(FILES, 25)
        check("folders.one-that-no-app-opens-is-left-to-files", given == path.encode(), {"given": given, "seconds": round(time.monotonic() - at, 1)})
        d.open_card()
        d.key(1)
        check("folders.escape-closes-it", bool(wait_for(lambda: d.card() is None, 2, 0.01)), {})

        # Closed, and 1,000 files arrive. The stand-in for Files shows no window, so the dock says for 2 s
        # that it opens: that is over first, with its sign.
        before = d.said(FILES)
        wait_for(lambda: d.said(FILES) is None, 5, 0.05)
        time.sleep(1)
        # The menu bar's clock draws one of its own a little after each minute begins (minute.ts), so nothing
        # is counted around that: the count takes 4 to 5 s.
        into = time.time() % 60
        time.sleep(61 - into if into > 51 else max(0, 1 - into))
        frames, spent, size = d.app.frames(), d.seconds(), d.megabytes()
        began = time.monotonic()
        for i in range(1000):
            write(os.path.join(path, f"burst {i}.txt"))
            if i % 10 == 9:
                time.sleep(max(0, began + (i + 1) / 1000 - time.monotonic()))
        lasted = time.monotonic() - began
        time.sleep(3)
        cost = d.seconds() - spent
        print(f"MEASURE folders: 1,000 files in {lasted:.1f} s cost the closed dock {cost * 1000:.0f} ms of the processor and {d.app.frames() - frames} frames; "
              f"the program has {size:.0f} MB before and {d.megabytes():.0f} MB after", flush=True)
        # (40 to 80 ms; a folder that is read without a pause costs 500.)
        check("folders.a-burst-costs-little", cost < 0.2 and d.app.frames() - frames <= 2, {"processor_ms": round(cost * 1000), "frames": d.app.frames() - frames, "files_before": before, "files_now": d.said(FILES)})

        # The folder itself goes, and comes.
        os.rename(path, path + "-old")
        gone = wait_for(lambda: d.folder() is None, 5, 0.05)
        row = d.row()
        os.makedirs(path)
        back = wait_for(d.folder, 5, 0.05)
        time.sleep(0.3)  # The row takes a press where it is drawn: its frame comes after the tree.
        d.press(FOLDER)
        note = wait_for(lambda: d.node(f"{CARD}-note"), 5, 0.02) or {}
        check("folders.goes-and-comes-with-the-folder", bool(gone) and row == KEPT and bool(back), {"gone": bool(gone), "row": row, "back": bool(back)})
        check("folders.an-empty-one-says-so", note.get("label") == "This folder is empty" and d.title() == ["Downloads", "0 items"], {"note": note.get("label"), "title": d.title()})
        d.key(1)
        check("folders.no-name-in-the-log", len(d.text()) > 0 and PRIVATE not in d.text() and "photo 0" not in d.text(), {"characters": len(d.text())})
    finally:
        d.stop("folders")


def as_a_list():
    def fill(path):
        for i in range(20):
            write(os.path.join(path, f"file {i:02}.txt"))
            time.sleep(0.005)

    d = Folders(fill)
    file = None
    try:
        d.is_there()
        wait_for(d.folder, 10)
        chosen = d.pick_view("list")
        d.press(FOLDER)
        rows = lambda: [r["label"] for r in within(d.node(f"{ITEM}-menu") or {}) if r.get("role") == "menuitem"]  # noqa: E731
        wait_for(rows, 5, 0.02)
        time.sleep(0.4)
        want = [f"file {i:02}.txt" for i in reversed(range(9, 20))]
        check("folders.as-a-list-it-is-a-menu-alone", chosen and rows() == [*want, "Open Folder"] and d.card() is None, {"chosen": chosen, "rows": rows(), "card_too": d.card() is not None})
        # Its lines stay while it is open.
        write(os.path.join(d.downloads(), "later.txt"))
        time.sleep(1.2)
        stayed = rows()[:1] == want[:1]
        row = next((r for r in within(d.node(f"{ITEM}-menu") or {}) if r.get("label") == want[2]), None)
        if row:
            d.app.act(row["id"], surface="dock")
        given, files = d.opened(READER), d.opened(FILES, 0.5)
        check("folders.a-line-opens-its-file", stayed and given == os.path.join(d.downloads(), want[2]).encode() and files is None, {"lines_stayed": stayed, "given": given, "files": files})
        time.sleep(0.5)
        file = copy_of(d)
    finally:
        d.stop("folders-list")

    second = Folders(fill, file=file)
    try:
        second.is_there()
        wait_for(second.folder, 10)
        second.press(FOLDER)
        check("folders.stays-a-list-over-a-restart", bool(wait_for(lambda: second.node(f"{ITEM}-menu"), 5, 0.02)) and second.card() is None, {})
    finally:
        second.stop("folders-second")


def with_an_app_that_fails():
    if FAKE_UNITS is None:
        check("folders.its-app-could-not-open", False, "no stand-in for the service manager (kit-system-fake-units) beside the system helper")
        return
    manager, d = Manager(FAKE_UNITS), None
    try:
        d = Folders(lambda path: write(os.path.join(path, "paper.pdf")), compositor_env={"DBUS_SESSION_BUS_ADDRESS": manager.address, "ROUGE_COMPOSITOR_TEST_LATE_MS": "10000"})
        d.is_there()
        wait_for(d.folder, 10)
        wait_for(lambda: d.row() == KEPT, 10)
        d.open_card()
        time.sleep(0.6)
        d.press(None, at=d.thumb(d.items()["paper.pdf"]))  # A real press: the compositor tells of an opening by its token.
        asked = manager.runs(MAIL, "8" * 32)
        opening = d.comes(MAIL, "Mail is opening")
        time.sleep(0.3)
        manager.tells(MAIL, "8" * 32, "failed", "exit-code", 1, 1)
        told = d.comes(MAIL, "Mail could not open")
        marked = bool(wait_for(lambda: d.is_marked(MAIL), 2, 0.05))
        check("folders.its-app-could-not-open", asked and opening and told and marked, {"asked": asked, "opening": opening, "said": d.said(MAIL), "marked": marked})
    finally:
        if d is not None:
            d.stop("folders-fails")
        manager.stop()


ESC, TAB, ENTER, CTRL, KEY_D, SHIFT, SPACE, F3 = 1, 15, 28, 29, 32, 42, 57, 61
OTHER_APP = "org.example.Settings"


def by_the_pointer():
    """The card opened with the pointer has the keyboard as long as it is open (T3048), with real keys."""
    d = Folders(lambda path: [write(os.path.join(path, name)) for name in ("first.txt", "second.txt")])
    button = f"{CARD}-files"

    def focused():
        return [node.get("id") for node in within(d.tree() or {}) if "focused" in (node.get("states") or []) and str(node.get("id", "")).startswith(CARD)]

    def ring():
        """Whether the button has a ring: the accent somewhere in its edges."""
        x, y = d.place(button.removeprefix("dock-"))
        w, h = d.node(button)["bounds"][2:]
        rows = png_rows(ask(d.ctl, {"cmd": "picture"})["png"], round(y + h / 2 + 5))
        pixels = [pixel(rows, px, py)[:3] for px in range(round(x - w / 2 - 4), round(x + w / 2 + 4)) for py in (round(y - h / 2 - 2), round(y - h / 2 - 1), round(y - h / 2), round(y), round(y + h / 2), round(y + h / 2 + 1), round(y + h / 2 + 2))]
        return sum(max(p) - min(p) > 60 for p in pixels) > 8

    def opened_by_pointer():
        d.press(FOLDER)
        there = bool(wait_for(lambda: focused() == [button], 5, 0.02))
        time.sleep(0.6)
        return there

    try:
        d.is_there()
        wait_for(d.folder, 10)
        wait_for(lambda: d.row() == KEPT, 10)
        window = d.open(OTHER_APP)
        wait_for(lambda: d.front() == OTHER_APP, 5)
        time.sleep(1)
        there = opened_by_pointer()
        print("MEASURE folders-keys:", {"input": ask(d.ctl, {"cmd": "input"}), "info": ask(d.ctl, {"cmd": "info"})["grabs"], "focused": focused(), "front": d.front()}, flush=True)
        check("folders-keys.pointer-has-the-keyboard", there and d.front() is None and not ring(), {"focused": focused(), "front": d.front(), "ring": ring()})
        d.key(TAB)
        d.key(SHIFT, "press")
        d.key(TAB)
        d.key(SHIFT, "release")
        on = bool(wait_for(lambda: focused() == [button] and ring(), 3, 0.05))
        check("folders-keys.a-key-shows-the-ring", on, {"focused": focused(), "ring": ring()})
        d.key(ESC)
        gone = bool(wait_for(lambda: d.card() is None, 2, 0.02))
        check("folders-keys.escape-gives-it-back", gone and bool(wait_for(lambda: d.front() == OTHER_APP, 3, 0.02)), {"gone": gone, "front": d.front()})
        for name, code in (("return", ENTER), ("space", SPACE)):
            there = opened_by_pointer()
            d.key(code)
            given = d.opened(FILES, 10)
            gone = bool(wait_for(lambda: d.card() is None, 2, 0.02))
            check(f"folders-keys.{name}-opens-the-folder", there and given == d.downloads().encode() and gone, {"focused": there, "given": given, "card_away": gone, "front": d.front()})
            if not gone:
                d.key(ESC)
                wait_for(lambda: d.card() is None, 2, 0.02)
            wait_for(lambda: d.said(FILES) is None, 5, 0.05)
            wait_for(lambda: d.front() == OTHER_APP, 5, 0.02)
        # On an item, Return and Space open that item, and not the folder.
        for name, code in (("return", ENTER), ("space", SPACE)):
            there = opened_by_pointer()
            d.key(TAB)
            wait_for(lambda: focused() not in ([], [button]), 3, 0.02)
            on = focused()
            label = next((label for label, node in d.items().items() if node["id"] in on), None)
            d.key(code)
            given, files = d.opened(READER, 10), d.opened(FILES, 0.5)
            gone = bool(wait_for(lambda: d.card() is None, 2, 0.02))
            check(f"folders-keys.{name}-on-an-item-opens-it", there and label is not None and given == os.path.join(d.downloads(), label).encode() and files is None and gone,
                  {"on": on, "label": label, "given": given, "files": files, "card_away": gone})
            if not gone:
                d.key(ESC)
                wait_for(lambda: d.card() is None, 2, 0.02)
            wait_for(lambda: d.front() == OTHER_APP, 5, 0.02)
        # Opened by the keyboard, from the dock: the same Return.
        d.key(CTRL, "press")
        d.key(F3)
        d.key(CTRL, "release")
        time.sleep(0.5)
        d.key(KEY_D)
        time.sleep(0.3)
        d.key(ENTER)
        there = bool(wait_for(lambda: focused() == [button], 5, 0.02))
        time.sleep(0.6)
        d.key(ENTER)
        given = d.opened(FILES, 10)
        gone = bool(wait_for(lambda: d.card() is None, 2, 0.02))
        check("folders-keys.by-key-return-opens-the-folder", there and given == d.downloads().encode() and gone, {"focused": there, "given": given, "card_away": gone})
        if not gone:
            d.key(ESC)
        d.key(ESC)
        wait_for(lambda: d.front() == OTHER_APP, 5, 0.02)
        opened_by_pointer()
        d.click(600, 200)
        gone = bool(wait_for(lambda: d.card() is None, 2, 0.02))
        check("folders-keys.a-press-elsewhere-closes-it", gone and bool(wait_for(lambda: d.front() == OTHER_APP, 3, 0.02)), {"gone": gone, "front": d.front()})
        window.close()
    finally:
        d.stop("folders-keys")


def copy_of(desktop):
    """The desktop's file, from a copy: the program has the file for itself."""
    folder = desktop.at("copy")
    os.mkdir(folder)
    for name in os.listdir(os.path.dirname(desktop.file())):
        if name.startswith("desktop.db"):
            shutil.copy(os.path.join(os.path.dirname(desktop.file()), name), folder)
    db = sqlite3.connect(os.path.join(folder, "desktop.db"))
    try:
        return db.serialize()
    finally:
        db.close()


def main():
    if not os.access(COMPOSITOR, os.X_OK):
        required = os.path.exists(os.path.join(KIT, "target", "compositor", "required"))
        print(f"{'FAIL' if required else 'UNJUDGED'} folders: no compositor at {COMPOSITOR}", flush=True)
        return int(required)
    for part in (by_the_pointer, as_a_card, as_a_list, with_an_app_that_fails):
        part()
    return len(failures)


if __name__ == "__main__":
    sys.exit(main())
