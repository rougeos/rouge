"""H. What waits for a real machine after image 40: Preview (T103, T643, T2646), Cosmos (T503),
Task Manager's pick just after an app's start (T3067) and, last, Developer Mode off under an open
shell (T2868). Everything it opens it makes itself. The network is never switched off."""
import os
import subprocess
import time

import environments as envs
import part_b
import part_c
import part_f
import picture
from report import check, fact, skip
from session import App, until
from shell import Shell

FILES, PREVIEW, COSMOS, SETTINGS = ("com.rougeos." + n for n in ("Files", "Preview", "Cosmos", "Settings"))
# The person's programs have a network of their own, loopback included; this enters it.
ENTER = "/usr/libexec/rouge-person-net/enter"
PNG, JPG, PDF, BAD_PNG, BAD_PDF = "air-h-picture.png", "air-h-photo.jpg", "air-h-pages.pdf", "air-h-broken.png", "air-h-broken.pdf"
CYAN, ORANGE, MAGENTA, GREEN, BLUE = (0, 255, 255), (255, 128, 0), (255, 0, 255), (0, 255, 0), (0, 0, 255)
PORT, WEB = 8767, "air-h-web"

# A small orange photograph.
JPEG = "/9j/4AAQSkZJRgABAQAASABIAAD/4QBMRXhpZgAATU0AKgAAAAgAAYdpAAQAAAABAAAAGgAAAAAAA6ABAAMAAAABAAEAAKACAAQAAAABAAAAQKADAAQAAAABAAAAMAAAAAD/7QA4UGhvdG9zaG9wIDMuMAA4QklNBAQAAAAAAAA4QklNBCUAAAAAABDUHYzZjwCyBOmACZjs+EJ+/8AAEQgAMABAAwEiAAIRAQMRAf/EAB8AAAEFAQEBAQEBAAAAAAAAAAABAgMEBQYHCAkKC//EALUQAAIBAwMCBAMFBQQEAAABfQECAwAEEQUSITFBBhNRYQcicRQygZGhCCNCscEVUtHwJDNicoIJChYXGBkaJSYnKCkqNDU2Nzg5OkNERUZHSElKU1RVVldYWVpjZGVmZ2hpanN0dXZ3eHl6g4SFhoeIiYqSk5SVlpeYmZqio6Slpqeoqaqys7S1tre4ubrCw8TFxsfIycrS09TV1tfY2drh4uPk5ebn6Onq8fLz9PX29/j5+v/EAB8BAAMBAQEBAQEBAQEAAAAAAAABAgMEBQYHCAkKC//EALURAAIBAgQEAwQHBQQEAAECdwABAgMRBAUhMQYSQVEHYXETIjKBCBRCkaGxwQkjM1LwFWJy0QoWJDThJfEXGBkaJicoKSo1Njc4OTpDREVGR0hJSlNUVVZXWFlaY2RlZmdoaWpzdHV2d3h5eoKDhIWGh4iJipKTlJWWl5iZmqKjpKWmp6ipqrKztLW2t7i5usLDxMXGx8jJytLT1NXW19jZ2uLj5OXm5+jp6vLz9PX29/j5+v/bAEMAAgICAgICAwICAwUDAwMFBgUFBQUGCAYGBgYGCAoICAgICAgKCgoKCgoKCgwMDAwMDA4ODg4ODw8PDw8PDw8PD//bAEMBAgICBAQEBwQEBxALCQsQEBAQEBAQEBAQEBAQEBAQEBAQEBAQEBAQEBAQEBAQEBAQEBAQEBAQEBAQEBAQEBAQEP/dAAQABP/aAAwDAQACEQMRAD8A9cooor/Ks/0oCiiigAooooAKKKKAP//Q9cooor/Ks/0oCiiigAooooAKKKKAP//R9cooor/Ks/0oCiiigAooooAKKKKAP//Z"

# Runs as the test account: the documents, in Downloads, and two pages for Cosmos.
MAKE = r'''
import base64, os, struct, sys, zlib
JPEG = sys.argv[1]
home = os.path.expanduser("~/files")


def png(w, h, c):
    part = lambda n, d: struct.pack(">I", len(d)) + n + d + struct.pack(">I", zlib.crc32(n + d))
    return (b"\x89PNG\r\n\x1a\n" + part(b"IHDR", struct.pack(">IIBBBBB", w, h, 8, 2, 0, 0, 0))
            + part(b"IDAT", zlib.compress((b"\0" + bytes(c) * w) * h)) + part(b"IEND", b""))


def pdf(colours):
    n = len(colours)
    kids = " ".join("%d 0 R" % (3 + 2 * i) for i in range(n))
    objects = ["<< /Type /Catalog /Pages 2 0 R >>", "<< /Type /Pages /Kids [%s] /Count %d >>" % (kids, n)]
    for i, c in enumerate(colours):
        paint = "%d %d %d rg 0 0 300 200 re f" % c
        objects.append("<< /Type /Page /Parent 2 0 R /MediaBox [0 0 300 200] /Resources << >> /Contents %d 0 R >>" % (4 + 2 * i))
        objects.append("<< /Length %d >>\nstream\n%s\nendstream" % (len(paint), paint))
    out, places = b"%PDF-1.4\n", []
    for number, body in enumerate(objects, 1):
        places.append(len(out))
        out += ("%d 0 obj\n%s\nendobj\n" % (number, body)).encode()
    table = len(out)
    out += ("xref\n0 %d\n0000000000 65535 f \n" % (len(objects) + 1)).encode() + "".join("%010d 00000 n \n" % a for a in places).encode()
    return out + ("trailer\n<< /Size %d /Root 1 0 R >>\nstartxref\n%d\n%%%%EOF\n" % (len(objects) + 1, table)).encode()


files = {"Downloads/air-h-picture.png": png(320, 240, (0, 255, 255)), "Downloads/air-h-pages.pdf": pdf([(1, 0, 1), (0, 1, 0), (0, 0, 1)]),
         "Downloads/air-h-broken.png": png(200, 150, (9, 9, 9))[:45], "Downloads/air-h-broken.pdf": b"%PDF-1.4\nnot a document\n",
         "Downloads/air-h-photo.jpg": base64.b64decode(JPEG)}
page = '<!doctype html><title>air article %s</title><body style="margin:0;background:%s"><a href="%s" style="position:fixed;inset:0;color:#000;font-size:40px">go on</a>'
files["air-h-web/first.html"] = (page % ("one", "#00ff00", "second.html")).encode()
files["air-h-web/second.html"] = (page % ("two", "#ff00ff", "first.html")).encode()
for name, data in files.items():
    path = os.path.join(home, name)
    os.makedirs(os.path.dirname(path), exist_ok=True)
    with open(path, "wb") as f:
        f.write(data)
'''


def hashes(person):
    rc, out = person.run("sh", "-c", 'cd "$HOME/files/Downloads" && sha256sum air-h-*')
    return sorted(out.split("\n")) if rc == 0 else []


def front(desk, ident):
    return bool((desk.window(ident) or {}).get("focused"))


def bring(box, ident, word):
    """An open app to the front, as a person brings it from Command-Space."""
    desk = box.desk
    if front(desk, ident):
        return True
    desk.key("meta+spc")
    time.sleep(0.8)
    desk.type(word)
    time.sleep(1.2)
    desk.key("ret")
    return bool(until(lambda: front(desk, ident), 15, 0.3))


def drawn(box, name, colours):
    """A picture, and in Preview's front window the count of each colour."""
    desk = box.desk
    w = desk.window(PREVIEW)
    path = desk.shot(name)
    if not w or not path:
        return [0] * len(colours)
    return picture.count(path, (w["x"] / desk.width, w["y"] / desk.height, w["width"] / desk.width, w["height"] / desk.height), colours)


def menu_items(app):
    return [n for n in app.nodes() if str(n.get("role", "")).startswith("menuitem")]


def opens_by_files(box, files):
    """Whether Files opens documents on this system: its menu of a file's row offers Open (image 42)."""
    row = until(lambda: part_c.row(files, PNG), 20)
    if not row:
        raise LookupError(f"{PNG} is not listed in Downloads")
    files.press(row, right=True)
    items = until(lambda: menu_items(files), 6) or []
    names = [str(n.get("label") or n.get("value")) for n in items]
    box.desk.key("esc")
    time.sleep(0.5)
    fact("H.preview: the menu of a file's row in Files", names)
    return any(n == "Open" or n.startswith("Open ") for n in names)


def from_card(box, name):
    """A press on the file in the card of the dock's Downloads, the way on image 41."""
    desk = box.desk
    shell = Shell(box.person)
    tile = part_c.named(shell, "Downloads")
    if not tile:
        raise LookupError("the Downloads tile is not in the dock")
    desk.click(*part_c.dock_place(desk, shell, *tile))
    item = until(lambda: part_c.named(shell, name), 10, 1)
    place = item and part_c.card_point(desk, shell, tile, item)
    if not place:
        desk.shot("H-card")
        desk.key("esc")
        raise LookupError(f"{name} cannot be pressed in the Downloads card")
    desk.click(*place[0])


def open_document(box, files, name, by_files):
    """Opens NAME; true when a new window of Preview's is in front."""
    desk = box.desk
    had = len(desk.windows(PREVIEW))
    if by_files:
        if not front(desk, FILES):
            # By its icon in the dock, which asks for no new window.
            shell = Shell(box.person)
            icon = part_c.named(shell, "Files")
            if not icon:
                raise LookupError("Files is not in the dock")
            desk.click(*part_c.dock_place(desk, shell, *icon))
            if not until(lambda: front(desk, FILES), 15, 0.3):
                raise LookupError("Files did not come to the front")
        files.press(until(lambda: part_c.row(files, name), 10) or name, count=2)
    else:
        from_card(box, name)
    came = until(lambda: len(desk.windows(PREVIEW)) > had and front(desk, PREVIEW), 45, 0.3)
    time.sleep(3)
    return bool(came)


def close_window(box):
    desk = box.desk
    had = len(desk.windows(PREVIEW))
    desk.key("mod+w")
    return bool(until(lambda: len(desk.windows(PREVIEW)) < had, 10))


def pictures(box, files, by_files, how):
    desk = box.desk
    for name, colour, kind in ((PNG, CYAN, "PNG"), (JPG, ORANGE, "JPEG")):
        came = open_document(box, files, name, by_files)
        seen = drawn(box, f"H-{kind}", [colour])[0] if came else 0
        if not check(f"H.preview: a {kind} opens {how} in a window in front, and it is drawn", came and seen > 300,
                     {"window": came, "pixels of its colour": seen, "windows": [w.get("title") for w in desk.windows(PREVIEW)]}):
            desk.shot(f"H-{kind}-not-drawn")
        if came:
            close_window(box)


def pages(box, files, by_files, how):
    desk = box.desk
    preview = App(desk, PREVIEW, "preview")
    if not check(f"H.preview: a PDF of three pages opens {how}", open_document(box, files, PDF, by_files),
                 [w.get("title") for w in desk.windows(PREVIEW)]):
        desk.shot("H-PDF-not-opened")
        return
    three = [MAGENTA, GREEN, BLUE]
    for step, key, want in (("first page", None, 0), ("forward", "pgdn", 1), ("forward again", "pgdn", 2), ("back", "pgup", 1), ("back again", "pgup", 0)):
        if key:
            desk.key(key)
            time.sleep(2.5)
        got = drawn(box, f"H-PDF-{step}", three)
        said = [t for t in preview.texts() if "Page " in t][:2]
        if not check(f"H.preview: PDF, {step}: page {want + 1} is drawn", got[want] > 300 and got[want] == max(got),
                     {"pixels of each page's colour": got, "the window says": said}):
            desk.shot(f"H-PDF-{step}-wrong")
    close_window(box)


def two_and_quit(box, files, by_files, how):
    desk = box.desk
    preview = App(desk, PREVIEW, "preview")
    first = open_document(box, files, PNG, by_files)
    second = first and open_document(box, files, PDF, by_files)
    titles = sorted(str(w.get("title")) for w in desk.windows(PREVIEW))
    if not check(f"H.preview: two documents opened {how} are two windows", second and len(titles) == 2, titles):
        desk.shot("H-two-windows")
    desk.key("mod+q")
    gone = until(lambda: not desk.windows(PREVIEW), 15)
    if not check("H.preview: Command-Q quits it with both windows (needs image 41: T3061)", first and gone,
                 {"windows left": len(desk.windows(PREVIEW)), "units": len(preview.units())}):
        desk.shot("H-quit")
        preview.quit_hard()


def damaged(box, files, by_files, how):
    desk = box.desk
    preview = App(desk, PREVIEW, "preview")
    for name, kind in ((BAD_PNG, "PNG"), (BAD_PDF, "PDF")):
        came = open_document(box, files, name, by_files)
        said = until(lambda: [t for t in preview.texts() if "t open this document" in t], 15) if came else []
        fact(f"H.preview: what a damaged {kind} says", [t for t in preview.texts() if len(t) > 20][:4] if came else [])
        if not check(f"H.preview: a damaged {kind} tells its sentence", said, {"window": came}):
            desk.shot(f"H-damaged-{kind}")
        if came:
            desk.shot(f"H-damaged-{kind}-says")
            close_window(box)


def preview_checks(box):
    desk, person = box.desk, box.person
    preview, files = App(desk, PREVIEW, "preview"), App(desk, FILES, "files")
    preview.quit_hard()
    # Lets the part read Preview's window; taken back at the end.
    person.run("mkdir", "-p", "-m", "700", preview.folder)
    person.in_manager("flatpak", "override", "--user", f"--env=KIT_INSPECT={preview.socket}", PREVIEW)
    before = hashes(person)
    try:
        if not check("H.preview: Files opens", files.start() is not None):
            return
        files.press("files-sidebar-Downloads")
        by_files = opens_by_files(box, files)
        how = "by a double click in Files" if by_files else "from the dock's Downloads card"
        if not by_files:
            skip("H.preview: a double click in Files", "Files offers no Open on this system: it opens documents from image 42 (T2992)")
        for name, fn in (("pictures", pictures), ("pages", pages), ("two windows", two_and_quit), ("damaged", damaged)):
            preview.quit_hard()
            box.step(f"H.preview {name}", lambda: fn(box, files, by_files, how))
        check("H.preview: the five files are unchanged (sha256)", len(before) == 5 and hashes(person) == before,
              {"before": len(before), "after": len(hashes(person))})
    finally:
        preview.quit_hard()
        files.quit_hard()
        person.in_manager("flatpak", "override", "--user", "--reset", PREVIEW)


def said_at(app, ident):
    n = app.ids().get(ident)
    return " ".join(dict.fromkeys(part_f.words(n))) if n else ""


def titled(app, word, seconds=30):
    return until(lambda: word in f'{said_at(app, "cosmos-title")} {said_at(app, "cosmos-tab")}', seconds, 0.5)


def engine(person):
    got = subprocess.run(["pgrep", "-u", str(person.uid), "-f", "kit-web-engine|com[.]rougeos[.]Cosmos"], capture_output=True, text=True)
    return len(got.stdout.split())


def visit(box, cosmos, address):
    cosmos.press("cosmos-address")
    box.desk.key("mod+a")
    box.desk.type(address, enter=True)


def colour_in_window(box, name, colour):
    desk = box.desk
    w, path = desk.window(COSMOS), desk.shot(name)
    if not w or not path:
        return 0
    return picture.count(path, (w["x"] / desk.width, w["y"] / desk.height, w["width"] / desk.width, w["height"] / desk.height), [colour])[0]


def press_page(box):
    w = box.desk.window(COSMOS)
    box.desk.click(w["x"] + w["width"] / 2, w["y"] + w["height"] * 0.6)


def quits(box, cosmos, where):
    desk = box.desk
    desk.key("mod+q")
    gone = until(lambda: not desk.windows(COSMOS), 15)
    ended = until(lambda: not engine(box.person), 15, 1)
    if not check(f"H.cosmos: Command-Q from {where} quits it, engine and all", gone and ended,
                 {"windows left": len(desk.windows(COSMOS)), "processes left": engine(box.person)}):
        desk.shot(f"H-cosmos-quit")
        cosmos.quit_hard()


def cosmos_pages(box, cosmos, local):
    desk, person = box.desk, box.person
    took = cosmos.start()
    if not check("H.cosmos: opens from Command-Space", took is not None and cosmos.wait("cosmos-address", 40), took):
        desk.shot("H-cosmos-no-window")
        return
    if person.run("getent", "hosts", "example.com")[0]:
        skip("H.cosmos: first paint of a public page", "the computer does not resolve a public name")
    else:
        began = time.monotonic()
        visit(box, cosmos, "https://example.com")
        came = titled(cosmos, "Example Domain", 40)
        seconds = round(time.monotonic() - began, 1)
        time.sleep(1.5)
        desk.shot("H-cosmos-public")
        check("H.cosmos: a public page is painted first, by its title (the picture is kept)", came,
              {"seconds": seconds, "title": said_at(cosmos, "cosmos-title")})
    if not local:
        skip("H.cosmos: address, link, Back, Forward, offline", "the part's page server did not answer")
        return
    visit(box, cosmos, f"127.0.0.1:{PORT}/first.html")
    refused = until(lambda: [t for t in cosmos.texts() if "Enter an HTTP or HTTPS address" in t], 8)
    check("H.cosmos: an address without http is refused with a sentence and stays", refused and "first.html" in said_at(cosmos, "cosmos-address"),
          {"field": said_at(cosmos, "cosmos-address")[-60:]})
    # As a person corrects it: a press in the field, to its start, and what was missing.
    cosmos.press("cosmos-address")
    desk.key("home")
    desk.type("http://")
    time.sleep(0.5)
    fact("H.cosmos: the corrected field", said_at(cosmos, "cosmos-address")[-60:])
    desk.key("ret")
    came = titled(cosmos, "air article one")
    time.sleep(1)
    seen = colour_in_window(box, "H-cosmos-one", GREEN)
    if not check("H.cosmos: corrected, the page opens and is drawn", came and seen > 300, {"pixels of its colour": seen}):
        fact("H.cosmos: what the window says", cosmos.texts()[:14])
        fact("H.cosmos: what the page server was asked", person.run("journalctl", "--user", "-u", f"{WEB}.service", "-n", "5", "-o", "cat", "--no-pager")[1][-500:])
    press_page(box)
    came = titled(cosmos, "air article two")
    time.sleep(1)
    seen = colour_in_window(box, "H-cosmos-link", MAGENTA)
    check("H.cosmos: a link goes to the next page", came and seen > 300, {"pixels of its colour": seen, "title": said_at(cosmos, "cosmos-title")})
    cosmos.press("cosmos-back")
    check("H.cosmos: Back returns", titled(cosmos, "air article one"), said_at(cosmos, "cosmos-title"))
    cosmos.press("cosmos-forward")
    check("H.cosmos: Forward goes on", titled(cosmos, "air article two"), said_at(cosmos, "cosmos-title"))
    # A name that never resolves stands for no network (RFC 2606): the computer's network is not touched.
    visit(box, cosmos, "http://air-no-such-host.invalid/")
    time.sleep(8)
    desk.shot("H-cosmos-offline")
    title, field = said_at(cosmos, "cosmos-title"), said_at(cosmos, "cosmos-address")
    check("H.cosmos: a name that does not resolve leaves the address and a working window",
          "air article" not in title and "air-no-such-host" in field and desk.windows(COSMOS), {"title": title, "field": field})
    cosmos.press("cosmos-back")
    check("H.cosmos: Back from there returns to the page", titled(cosmos, "air article two"), said_at(cosmos, "cosmos-title"))


def cosmos_checks(box):
    desk, person = box.desk, box.person
    cosmos = App(desk, COSMOS, "cosmos")
    # The two pages, served by a unit of the test account's on the loopback that its apps see.
    enter = [ENTER] if os.path.exists(ENTER) else []
    person.systemctl("stop", f"{WEB}.service")
    person.run("systemd-run", "--user", "--quiet", "--collect", f"--unit={WEB}", "--", *enter, "/usr/bin/python3", "-I", "-m", "http.server",
               str(PORT), "--bind", "127.0.0.1", "--directory", str(person.user / WEB))
    ask = f"import urllib.request; urllib.request.urlopen('http://127.0.0.1:{PORT}/first.html', timeout=3).read()"
    local = until(lambda: person.in_manager(*enter, "/usr/bin/python3", "-I", "-c", ask)[0] == 0, 10, 1)
    try:
        cosmos_pages(box, cosmos, local)
        if desk.windows(COSMOS):
            cosmos.press("cosmos-address")
            desk.key("mod+a")
            desk.type("draft")
            quits(box, cosmos, "the address field")
        if local and cosmos.start() is not None and cosmos.wait("cosmos-address", 40):
            visit(box, cosmos, f"http://127.0.0.1:{PORT}/first.html")
            titled(cosmos, "air article one")
            time.sleep(1)
            press_page(box)
            titled(cosmos, "air article two")
            quits(box, cosmos, "the page")
    finally:
        cosmos.quit_hard()
        person.systemctl("stop", f"{WEB}.service")


def task_manager(box):
    desk, person = box.desk, box.person
    victim, app = App(desk, part_f.VICTIM, "notes"), App(desk, part_f.APP, "task manager")
    had = person.run("test", "-e", f"{person.home}/apps/{part_f.VICTIM}/data")[0] == 0
    try:
        if not check("H.taskmanager: Notes and Task Manager open", victim.start() is not None and app.start() is not None):
            return
        part_f.at_once(box, app, victim, part="H", must_keep=True)
    finally:
        app.quit_hard()
        victim.quit_hard()
        if not had:
            person.run("rm", "-rf", f"{person.home}/apps/{part_f.VICTIM}/data")


def running(command):
    return len(subprocess.run(["pgrep", "-f", command], capture_output=True, text=True).stdout.split())


def developer_off(box, settings):
    settings.quit_hard()
    if settings.start() is None:
        raise RuntimeError("Settings did not open")
    settings.press("settings-area-account")
    settings.press("settings-developer-mode")
    if not settings.wait("settings-developer-stop-confirm", 10):
        raise RuntimeError("no question came for turning Developer Mode off")
    box.desk.shot("H-developer-off-question")
    fact("H.devmode: the question says", [t for t in settings.texts() if "stop" in t or "folders" in t][:3])
    settings.press("settings-developer-stop-confirm")


def developer_mode(box):
    desk, person = box.desk, box.person
    term, settings = part_b.Terminal(desk), App(desk, SETTINGS, "settings")
    said = envs.developer_mode(person, True)
    ids = until(lambda: envs.records(person), 30, 1)
    if not check("H.devmode: on, with an environment", said in ("done", "already") and ids, {"said": said}):
        return
    ident = ids[0]
    if not check("H.devmode: its download is there", until(lambda: envs.is_ready(person, ident), 420, 3), envs.fetching(person, ident)):
        return
    try:
        if not part_b.shell_opens(box, term, ident) or not check("H.devmode: a shell takes typing", term.listen()):
            return
        term.line("date +%s >air-h-kept; sleep 7777")
        began = until(lambda: running("sleep [7]777"), 10, 0.5)
        if not check("H.devmode: a command runs in the shell", began):
            return
        kept = person.read("Projects/air-h-kept")
        developer_off(box, settings)
        ended = until(lambda: not running("sleep [7]777") and not running("rouge-env [e]ngine|[c]onmon"), 30, 1)
        check("H.devmode: off, the running command and the engine end", ended,
              {"command": running("sleep [7]777"), "engine": running("rouge-env [e]ngine|[c]onmon")})
        check("H.devmode: off, Environments leaves Settings", until(lambda: "settings-area-environments" not in settings.ids(), 10))
        check("H.devmode: off, the folder and its file stay, and the environment's record", kept and person.read("Projects/air-h-kept") == kept
              and envs.records(person) == ids, {"environments": len(envs.records(person))})
        settings.quit_hard()
        if bring(box, term.id, "terminal"):
            time.sleep(2)
            desk.shot("H-terminal-after-off")
            texts = [t for t in term.texts() if len(t) > 12]
            fact("H.devmode: Terminal says under the open shell", texts[:8])
            check("H.devmode: Terminal does not leave the ended shell without a word",
                  any(w in t for t in texts for w in ("mode is off", "Connection lost", "ended", "closed")), "see the picture")
        else:
            fact("H.devmode: Terminal after off", "no window to bring to the front")
        term.quit_hard()
        if not envs.is_ready(person, ident):
            skip("H.devmode: on again", "the environment's download did not stay: on again would fetch it a second time")
            return
        said = envs.developer_mode(person, True)
        check("H.devmode: on again, the same environment, with nothing to fetch",
              said == "done" and envs.records(person) == ids and envs.is_ready(person, ident) and not envs.fetching(person, ident), {"said": said})
        if part_b.shell_opens(box, term, ident):
            check("H.devmode: on again, a shell opens and takes typing", term.listen())
    finally:
        term.quit_hard()
        settings.quit_hard()
        person.run("rm", "-f", str(term.folder / "air-h-kept"))


def run(box):
    person = box.person
    rc, out = person.run("python3", "-I", "-c", MAKE, JPEG)
    if not check("H: the part's own files are made", not rc, out[-300:]):
        return
    try:
        # Developer Mode off is last: nothing after it here needs it.
        for name, fn in (("preview", preview_checks), ("cosmos", cosmos_checks), ("taskmanager", task_manager),
                         ("devmode", developer_mode)):
            if not box.only or name in box.only:
                box.step(f"H.{name}", lambda: fn(box))
    finally:
        person.run("sh", "-c", f'rm -rf "$HOME/files/{WEB}" "$HOME"/files/Downloads/air-h-* {person.trash}/files/air-h-* {person.trash}/info/air-h-*')
