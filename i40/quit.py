"""T103/T2995 on image 40: Preview as an app of its own, opened from Files by real presses."""
import json
import os
import sys
import time

sys.path.insert(0, os.path.join(os.getcwd(), "i40") if os.path.isdir("i40") else os.path.dirname(os.path.abspath(__file__)))
from head import *  # noqa: E402,F401,F403

d = D  # noqa: F821
p = begin(d, OUT)  # noqa: F821
PIC, DOC, JPG = "Été à la mer – photo 1.png", "Résumé final (v2).pdf", "Orange.jpg"
MAKE = r'''
python3 - <<'PY'
import base64, struct, zlib
def png(w, h, c):
    part = lambda n, d: struct.pack(">I", len(d)) + n + d + struct.pack(">I", zlib.crc32(n + d))
    return b"\x89PNG\r\n\x1a\n" + part(b"IHDR", struct.pack(">IIBBBBB", w, h, 8, 2, 0, 0, 0)) + part(b"IDAT", zlib.compress((b"\0" + bytes(c) * w) * h)) + part(b"IEND", b"")
def pdf(colours):
    n = len(colours)
    objects = ["<< /Type /Catalog /Pages 2 0 R >>", "<< /Type /Pages /Kids [%s] /Count %d >>" % (" ".join("%d 0 R" % (3 + 2 * i) for i in range(n)), n)]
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
files = {"Documents/second.png": png(120, 90, (255, 255, 0)), "Downloads/@PIC@": png(200, 150, (0, 255, 255)), "Downloads/@DOC@": pdf([(1, 0, 1), (0, 1, 0), (0, 0, 1)]),
         "Downloads/broken.png": png(200, 150, (9, 9, 9))[:45], "Downloads/broken.pdf": b"%PDF-1.4\nnot a document\n",
         "Documents/keep.txt": b"kept\n", "Downloads/@JPG@": base64.b64decode("@B64@")}
for name, data in files.items():
    open(name, "wb").write(data)
PY
'''
d.sh(MAKE.replace("@PIC@", PIC).replace("@DOC@", DOC).replace("@JPG@", JPG).replace("@B64@", "/9j/4AAQSkZJRgABAQAASABIAAD/4QBMRXhpZgAATU0AKgAAAAgAAYdpAAQAAAABAAAAGgAAAAAAA6ABAAMAAAABAAEAAKACAAQAAAABAAAAQKADAAQAAAABAAAAMAAAAAD/7QA4UGhvdG9zaG9wIDMuMAA4QklNBAQAAAAAAAA4QklNBCUAAAAAABDUHYzZjwCyBOmACZjs+EJ+/8AAEQgAMABAAwEiAAIRAQMRAf/EAB8AAAEFAQEBAQEBAAAAAAAAAAABAgMEBQYHCAkKC//EALUQAAIBAwMCBAMFBQQEAAABfQECAwAEEQUSITFBBhNRYQcicRQygZGhCCNCscEVUtHwJDNicoIJChYXGBkaJSYnKCkqNDU2Nzg5OkNERUZHSElKU1RVVldYWVpjZGVmZ2hpanN0dXZ3eHl6g4SFhoeIiYqSk5SVlpeYmZqio6Slpqeoqaqys7S1tre4ubrCw8TFxsfIycrS09TV1tfY2drh4uPk5ebn6Onq8fLz9PX29/j5+v/EAB8BAAMBAQEBAQEBAQEAAAAAAAABAgMEBQYHCAkKC//EALURAAIBAgQEAwQHBQQEAAECdwABAgMRBAUhMQYSQVEHYXETIjKBCBRCkaGxwQkjM1LwFWJy0QoWJDThJfEXGBkaJicoKSo1Njc4OTpDREVGR0hJSlNUVVZXWFlaY2RlZmdoaWpzdHV2d3h5eoKDhIWGh4iJipKTlJWWl5iZmqKjpKWmp6ipqrKztLW2t7i5usLDxMXGx8jJytLT1NXW19jZ2uLj5OXm5+jp6vLz9PX29/j5+v/bAEMAAgICAgICAwICAwUDAwMFBgUFBQUGCAYGBgYGCAoICAgICAgKCgoKCgoKCgwMDAwMDA4ODg4ODw8PDw8PDw8PD//bAEMBAgICBAQEBwQEBxALCQsQEBAQEBAQEBAQEBAQEBAQEBAQEBAQEBAQEBAQEBAQEBAQEBAQEBAQEBAQEBAQEBAQEP/dAAQABP/aAAwDAQACEQMRAD8A9cooor/Ks/0oCiiigAooooAKKKKAP//Q9cooor/Ks/0oCiiigAooooAKKKKAP//R9cooor/Ks/0oCiiigAooooAKKKKAP//Z"))
# Lets the check read Preview's tree; it changes nothing a person is given.
d.sh("systemd-run --user --wait --pipe --quiet --collect -- flatpak override --user --env=KIT_INSPECT=$XDG_RUNTIME_DIR/app/com.rougeos.Preview/inspect.sock com.rougeos.Preview")
FIRST = d.disk()


def pv(u):
    return windows(u, PREVIEW)


def tree(u, title):
    return next((s["nodes"] for s in surfaces(u, "preview").values() if s["title"] == title), None)


def all_words(u):
    return {s["title"]: words(s["nodes"]) for s in surfaces(u, "preview").values()}


def folder(name):
    p.close_files()
    p.open_files()
    p.sidebar_to(name)


def front_files():
    u = p.ui()
    if not any(w["focused"] and w["app_id"] == APP for w in u["windows"]):
        p.press_shell(p.shell_node(FILES)) if False else d.click(*p.dock_point(p.shell_node(FILES)))
        time.sleep(2)


def close_preview():
    for _ in range(6):
        u = p.ui()
        if not pv(u):
            return
        if not any(w["focused"] for w in pv(u)):
            w = pv(u)[-1]
            d.click(w["x"] + w["width"] // 2, w["y"] + w["height"] - 40)
            time.sleep(1)
        d.key("ctrl+w")
        time.sleep(2)


def close_files():
    for _ in range(4):
        u = p.ui()
        ws = windows(u, APP)
        if not ws:
            return
        if not any(w["focused"] for w in ws):
            d.click(ws[-1]["x"] + 300, ws[-1]["y"] + 10)
            time.sleep(1)
        d.key("ctrl+w")
        time.sleep(1.5)


p.close_files = close_files


def opened(step, name, how, colour=None):
    before = len(pv(p.ui()))
    if how == "double press":
        p.pick(p.win(), name, count=2)
    elif how == "ctrl+o":
        p.pick(p.win(), name)
        d.key("ctrl+o")
    else:
        p.pick(p.win(), name, button="right")
        u = p.until("row menu", lambda u: any(str(m[2]).startswith("Open") for m in p.menu_items(u)), 10)
        d.shot(step + "-menu")
        print("row menu", [m[2] for m in p.menu_items(u)], flush=True)
        d.click(*next(m for m in p.menu_items(u) if str(m[2]) == "Open" or str(m[2]).startswith("Open "))[5])
    end = time.monotonic() + 60
    while time.monotonic() < end and len(pv(p.ui())) <= before:
        time.sleep(1)
    time.sleep(6)
    u = p.ui()
    seen = pixels(p, step, colour) if colour else None
    got = [{"title": w["title"], "focused": w["focused"], "size": [w["width"], w["height"]]} for w in pv(u)]
    print(step, "windows", json.dumps(got), "bar", bar(u), "words", json.dumps(all_words(u), ensure_ascii=False), "errors", u["errors"], flush=True)
    return u, got, seen


def unchanged(step):
    now = d.disk()
    bad = diff(FIRST, now, "Documents") + [x for x in diff(FIRST, now, "Downloads") if x[0] == "trash"]
    bad = [x for x in bad if x[1] not in ("Documents", "Downloads")]
    verdict(step + ": no file changed, added or removed", not bad, bad=bad[:5])


def good_one(step, folder_, name, how, colour):
    def run():
        close_preview()
        folder(folder_)
        u, got, seen = opened(step, name, how, colour)
        verdict(f"{step}: {how} opens {name!r} in a window of Preview's in front, and it is drawn",
                len(got) == 1 and got[0]["title"] == name and got[0]["focused"] and seen > 300, windows=got, pixels=seen, bar=bar(u))
        close_preview()
        time.sleep(1)
        u = p.ui()
        verdict(f"{step}: Ctrl+W closes it; Files is in front again", not pv(u) and any(w["focused"] and w["app_id"] == APP for w in u["windows"]),
                windows=[[w["app_id"], w["focused"]] for w in u["windows"]])
        front_files()
        other = "keep.txt" if folder_ == "Documents" else "second.png" if name != "second.png" else JPG
        p.pick(p.win(), other)
        verdict(f"{step}: Files takes the next press", p.selected(p.win()) == [other], selected=p.selected(p.win()))
    part(p, step, run)


def pdf_pages():
    close_preview()
    folder("Documents")
    u, got, seen = opened("pdf", DOC, "double press", (255, 0, 255))
    verdict("pdf: opens and page one is drawn", len(got) == 1 and seen > 300, windows=got, pixels=seen)
    nodes = tree(u, DOC) or []
    print("pdf tree", json.dumps([[n[0], n[1], n[2], n[4]] for n in nodes if n[0] or n[2]], ensure_ascii=False), flush=True)
    titles = bar(u)
    for t in titles:
        items, _ = p.menu(t, "", press=False)
        print("preview menu", t, items, flush=True)
    for key, colour, name in (("pgdn", (0, 255, 0), "next"), ("pgdn", (0, 0, 255), "next again"), ("pgup", (0, 255, 0), "previous")):
        d.key(key)
        time.sleep(3)
        count = pixels(p, "pdf-" + name.replace(" ", "-"), colour)
        print("after", key, count, {t: w[:8] for t, w in all_words(p.ui()).items()}, flush=True)
    for key in ("right", "left", "down", "spc"):
        d.key(key)
        time.sleep(1.5)
        u = p.ui()
        print("after key", key, {t: w[:8] for t, w in all_words(u).items()}, [pixels(p, "pdf-key-" + key, c) for c in ((255, 0, 255), (0, 255, 0), (0, 0, 255))], flush=True)
    for item in ("Zoom In", "Zoom to Fit"):
        if "View" in titles:
            p.menu("View", item)
            time.sleep(2)
            d.shot("pdf-" + item.replace(" ", "-"))
            print(item, {t: w[:8] for t, w in all_words(p.ui()).items()}, flush=True)
    d.key("ctrl+w")
    time.sleep(2)
    verdict("pdf: Ctrl+W closes it", not pv(p.ui()), windows=pv(p.ui()))


def several():
    """Two open at once, from two folders; each closes on its own."""
    close_preview()
    folder("Documents")
    opened("two-a", PIC, "double press")
    front_files()
    p.sidebar_to("Downloads")
    u, got, _ = opened("two-b", "second.png", "double press", (255, 255, 0))
    verdict("two documents from two folders are two windows", sorted(w["title"] for w in got) == sorted([PIC, "second.png"]), windows=got)
    d.key("ctrl+w")
    time.sleep(2)
    u = p.ui()
    verdict("closing one leaves the other", [w["title"] for w in pv(u)] == [PIC], windows=pv(u), files=[w["title"] for w in windows(u, APP)])
    close_preview()


def damaged(name, how):
    def run():
        close_preview()
        folder("Documents")
        u, got, _ = opened("damaged-" + name.split(".")[1], name, how)
        said = [x for ws in all_words(u).values() for x in ws]
        verdict(f"damaged {name}: Preview says it can't open it", len(got) == 1 and any("Can’t open" in x for x in said), windows=got, said=said)
        close_preview()
        front_files()
        u2, got2, seen = opened("after-" + name.split(".")[1], PIC, "double press", (0, 255, 255))
        verdict(f"after damaged {name}: the next picture opens", len(got2) == 1 and seen > 300, windows=got2, pixels=seen)
        close_preview()
    part(p, "damaged " + name, run)


def quit_and_again():
    close_preview()
    folder("Documents")
    opened("quit-a", PIC, "double press")
    d.key("ctrl+q")
    time.sleep(3)
    u = p.ui()
    verdict("Ctrl+Q ends Preview and leaves Files", not pv(u) and bool(windows(u, APP)), windows=[[w["app_id"], w["title"]] for w in u["windows"]],
            running=d.call("root", "pgrep -u g38 -af rougeos.Preview | cut -c1-90; true")["out"])
    front_files()
    u, got, seen = opened("quit-b", PIC, "double press", (0, 255, 255))
    verdict("and it opens again after Quit", len(got) == 1 and seen > 300, windows=got)
    d.click(*p.dock_point(p.shell_node(FILES)))
    time.sleep(2)
    u = p.ui()
    d.shot("files-over-preview")
    verdict("Files comes to the front from the dock while a document is open", any(w["focused"] and w["app_id"] == APP for w in u["windows"]), bar=bar(u))
    print("dock", [[n[0], n[2]] for n in u["shell"] if (n[0] or "").startswith("dock-")], flush=True)
    close_preview()



def card(name):
    """A real press on a file in the Downloads card of the dock."""
    p.tile()
    items = [[n[0], n[2], n[3]] for n in p.u["shell"] if (n[0] or "").startswith(TILE + "-card-item-")]
    d.shot("card")
    stem = name.rsplit(".", 1)[0]
    found = next((i for i in items if i[1] == name), None) or next((i for i in items if str(i[1]).startswith(stem)), None)
    if not found:
        print("card items", json.dumps(items, ensure_ascii=False), flush=True)
        raise LookupError(name)
    x, y, w, h = found[2]
    d.click(x + w / 2, p.u["usable"][1] + p.u["usable"][3] - 28 + y + h / 2)


def shown(step, before, colour):
    end = time.monotonic() + 45
    while time.monotonic() < end and len(pv(p.ui())) <= before:
        time.sleep(1)
    time.sleep(6)
    u = p.ui()
    seen = pixels(p, step, colour) if colour else None
    got = [{"title": w["title"], "focused": w["focused"], "size": [w["width"], w["height"]]} for w in pv(u)]
    print(step, "windows", json.dumps(got, ensure_ascii=False), "bar", bar(u), "words", json.dumps(all_words(u), ensure_ascii=False),
          "shell", shell_words(u), "errors", u["errors"], flush=True)
    return u, got, seen


def from_card(step, name, colour):
    before = len(pv(p.ui()))
    card(name)
    return shown(step, before, colour)


def one(step, name, colour):
    def run():
        close_preview()
        u, got, seen = from_card(step, name, colour)
        verdict(f"{step}: a press in the Downloads card opens {name!r} in a window of Preview's, drawn",
                len(got) == 1 and got[0]["title"] == name and got[0]["focused"] and seen > 300, windows=got, pixels=seen, bar=bar(u))
        d.key("ctrl+w")
        time.sleep(2)
        verdict(f"{step}: Ctrl+W closes it", not pv(p.ui()), windows=pv(p.ui()))
    part(p, step, run)


def pages():
    close_preview()
    u, got, seen = from_card("pdf", DOC, (255, 0, 255))
    nodes = tree(u, DOC) or []
    print("pdf tree", json.dumps([[n[0], n[1], n[2], n[4]] for n in nodes if n[0] or n[2]], ensure_ascii=False), flush=True)
    for t in bar(u):
        items, _ = p.menu(t, "", press=False)
        print("preview menu", t, items, flush=True)
    colours = ((255, 0, 255), (0, 255, 0), (0, 0, 255))
    for i, key in enumerate(("pgdn", "pgdn", "pgup", "right", "left", "down", "spc", "ctrl+down", "pgdn", "pgdn", "pgdn", "pgup", "home", "end")):
        d.key(key)
        time.sleep(2)
        print("key", key, [pixels(p, f"pdf-{i}-{key.replace('+', '-')}", c) for c in colours],
              {t: [x for x in w if "Page" in x or " of " in x] for t, w in all_words(p.ui()).items()}, flush=True)
    for t, item in (("View", "Zoom In"), ("View", "Zoom to Fit"), ("File", "Close Window")):
        if t in bar(p.ui()):
            p.menu(t, item)
            time.sleep(2.5)
            d.shot("pdf-menu-" + item.replace(" ", "-"))
            print(item, [pixels(p, "pdf-menu-" + item.replace(" ", "-"), c) for c in colours], flush=True)
    verdict("pdf: File > Close Window closes it", not pv(p.ui()), windows=pv(p.ui()))


def two():
    close_preview()
    from_card("two-a", PIC, None)
    u, got, _ = from_card("two-b", JPG, (255, 128, 0))
    verdict("two documents are two windows", sorted(w["title"] for w in got) == sorted([PIC, JPG]), windows=got)
    d.key("ctrl+w")
    time.sleep(2)
    verdict("closing one leaves the other", [w["title"] for w in pv(p.ui())] == [PIC], windows=pv(p.ui()))
    p.open_files()
    u = p.ui()
    d.shot("files-beside-preview")
    verdict("Files comes in front from the dock with a document open", any(w["focused"] and w["app_id"] == APP for w in u["windows"]),
            bar=bar(u), windows=[[w["app_id"], w["title"], w["focused"]] for w in u["windows"]])
    p.pick(p.win(), "Documents")
    verdict("and takes a press", p.selected(p.win()) == ["Documents"], selected=p.selected(p.win()))
    close_files()
    close_preview()


def second_folder():
    """Not a press: asks the system to open it, as Files would (Files cannot yet)."""
    close_preview()
    open_js = "const h=require('/usr/lib/rouge/kit/kit_node_host.node'); h.openFiles([Buffer.from(process.argv[1])],undefined,new h.OpenRequest(1)).then(a=>{console.log(JSON.stringify(a));process.exit(0)})"
    said = d.sh(f"systemd-run --user --quiet --collect --pipe --wait --slice=app.slice --unit=app-org.example.opener@s.service node -e \"{open_js}\" /home/g38/files/Documents/second.png 2>&1 | tail -3; true")
    u, got, seen = shown("second-folder", 0, (255, 255, 0))
    verdict("a picture of another folder, asked of the system, opens", len(got) == 1 and seen > 300, said=said[-200:], windows=got)
    d.key("ctrl+q")
    time.sleep(3)
    left = d.call("root", "pgrep -u g38 -af rougeos.Preview | head -3 | cut -c1-90; true")["out"]
    verdict("Ctrl+Q ends Preview", not pv(p.ui()), left=left)


def damaged(name):
    def run():
        close_preview()
        u, got, _ = from_card("damaged-" + name.split(".")[1], name, None)
        said = [x for ws in all_words(u).values() for x in ws]
        verdict(f"damaged {name}: Preview says it can't open it", len(got) == 1 and any("Can’t open" in x for x in said), windows=got, said=said)
        close_preview()
    part(p, "damaged " + name, run)


def alone():
    close_preview()
    d.key("meta_l+spc")
    time.sleep(1.5)
    d.type("preview")
    time.sleep(2)
    d.shot("launcher-preview")
    d.key("ret")
    u, got, _ = shown("alone", 0, None)
    verdict("Preview opens by itself from the Launcher", len(got) == 1, windows=got, words=all_words(u))
    close_preview()



def procs():
    return d.call("root", "ps -u g38 -o pid=,args= | grep -i preview | grep -v grep | cut -c1-110; true")["out"]


def quit_by(step, how, count):
    def run():
        close_preview()
        from_card(step, PIC, None)
        if count == 2:
            from_card(step + "-b", JPG, None)
        before = [w["title"] for w in pv(p.ui())]
        print(step, "before", before, "processes", procs(), flush=True)
        if how == "ctrl+q":
            d.key("ctrl+q")
        else:
            p.menu("Preview", "Quit Preview")
        seen = []
        for _ in range(3):
            time.sleep(5)
            u = p.ui()
            seen.append([w["title"] for w in pv(u)])
        d.shot(step + "-after")
        verdict(f"{step}: {how} with {count} window(s) ends Preview", not seen[-1], before=before, after=seen, processes=procs(), bar=bar(u))
    part(p, step, run)


def alone():
    close_preview()
    d.key("meta_l+spc")
    time.sleep(1.5)
    d.type("preview")
    time.sleep(2)
    d.shot("launcher-preview")
    d.key("ret")
    u, got, _ = shown("alone", 0, None)
    d.shot("alone")
    verdict("Preview opens by itself from the Launcher", len(got) == 1, windows=got)
    close_preview()


try:
    quit_by("quit-key", "ctrl+q", 1)
    quit_by("quit-key-2", "ctrl+q", 2)
    quit_by("quit-menu", "menu", 1)
    part(p, "alone", alone)
finally:
    summary()
