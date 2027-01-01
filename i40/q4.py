"""Image 42: T3048 (keys on Open Folder), T3058 (a dialog takes the window's commands), T3044, T3055, T3060."""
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
files = {"Documents/@PIC@": png(200, 150, (0, 255, 255)), "Documents/@DOC@": pdf([(1, 0, 1), (0, 1, 0), (0, 0, 1)]),
         "Documents/broken.png": png(200, 150, (9, 9, 9))[:45], "Documents/broken.pdf": b"%PDF-1.4\nnot a document\n",
         "Documents/keep.txt": b"kept\n", "Downloads/@JPG@": base64.b64decode("@B64@"), "Downloads/second.png": png(120, 90, (255, 255, 0))}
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
import base64  # noqa: E402

ASK = open("os/tests/dialogs-guest.py").read().split("APP = r\'\'\'", 1)[1].split("\'\'\'", 1)[0]
d.call("root", f"mkdir -p /run/g7; echo {base64.b64encode(ASK.encode()).decode()} | base64 -d > /run/g7/ask.py; chmod 644 /run/g7/ask.py")
d.sh("mkdir -p Projects Downloads; printf 'x\\n' > Downloads/got.txt; printf 'k\\n' > Documents/keep.txt")
TERM = "com.rougeos.Terminal"


def files_w():
    u = p.ui()
    return [(w["title"], w["focused"]) for w in windows(u, APP)]


def dialog_words():
    u = p.ui()
    for w in u["wins"]:
        got = p.dialog(w)
        if got:
            return got
    return None


def t3048():
    for key in ("ret", "spc"):
        for round_ in (1, 2):
            close_files()
            p.tile()
            d.shot(f"card-{key}-{round_}")
            u = p.ui()
            card = [[n[0], n[2], n[4]] for n in u["shell"] if (n[0] or "").startswith(TILE + "-card")]
            print("card", json.dumps(card, ensure_ascii=False), flush=True)
            d.key(key)
            end = time.monotonic() + 20
            while time.monotonic() < end and not files_w():
                time.sleep(1)
            time.sleep(3)
            got = files_w()
            d.shot(f"after-{key}-{round_}")
            verdict(f"T3048 {key} on Open Folder in the dock's card opens Downloads, round {round_}", got and got[-1][0] == "Downloads" and got[-1][1], windows=got, card=card)
            if not got:
                d.key("esc")


def t3058():
    close_files()
    p.open_files()
    p.sidebar_to("Documents")
    d.sh("printf '\\0\\1' > Documents/blob.xyz"); time.sleep(3)
    p.pick(p.win(), "blob.xyz", count=2)
    p.until("a dialog", lambda u: any(p.dialog(w) for w in u["wins"]), 20)
    time.sleep(1)
    before = files_w()
    disk = d.disk()
    print("dialog", json.dumps(dialog_words(), ensure_ascii=False), flush=True)
    for chord in ("ctrl+n", "ctrl+shift+n", "ctrl+w", "ctrl+f", "delete", "ctrl+backspace", "ctrl+a", "ctrl+z", "alt+up", "ctrl+o"):
        d.key(chord)
        time.sleep(1.2)
    p.ui()
    d.shot("files-dialog-after-keys")
    after = files_w()
    verdict("T3058 Files with a dialog open: its shortcuts do nothing", after == before and dialog_words() and not [x for x in diff(disk, d.disk(), "Documents") if x[1] != "Documents"], before=before, after=after, dialog=dialog_words())
    for title in ("File", "Edit"):
        try:
            items, _ = p.menu(title, "", press=False)
        except Exception as e:  # noqa: BLE001
            items = str(e)
        print("menu with the dialog", title, items, flush=True)
    d.key("esc")
    time.sleep(2)
    p.ui()
    print("dialog after Escape:", dialog_words(), flush=True)
    d.key("ctrl+n")
    time.sleep(3)
    got = files_w()
    verdict("T3058 Files: all is back when the dialog closes (Ctrl+N makes a window)", len(got) == len(before) + 1, windows=got)
    d.key("ctrl+w")
    time.sleep(2)


def t3055():
    close_files()
    p.open_files()
    p.sidebar_to("Documents")

    def field():
        p.ui()
        return next(([n[0], n[2], n[4]] for n in p.front(p.u)["nodes"] if n[1] in ("searchbox", "textbox", "search") or (n[0] or "") == "files-search"), None)
    d.key("ctrl+f")
    time.sleep(1)
    p.type("keep") if hasattr(p, "type") else d.type("keep")
    time.sleep(2)
    p.pick(p.win(), "keep.txt")
    d.key("ctrl+f")
    time.sleep(1)
    d.type("z")
    time.sleep(2)
    got = field()
    d.shot("files-find")
    verdict("T3055 Files: Ctrl+F selects what is in the field; typing replaces it", got and got[1] == "z", field=got)
    d.key("esc")


def places(tag):
    u = p.ui()
    out = []
    for w in u["wins"]:
        out.append({"title": w["title"], "sidebar": [n[2] for n in w["nodes"] if str(n[0]).startswith(("files-sidebar-", "file-dialog-sidebar-", "file-dialog-place-")) and n[2]],
                    "ids": [n[0] for n in w["nodes"] if "sidebar" in str(n[0])][:16]})
    d.shot(tag)
    print(tag, json.dumps(out, ensure_ascii=False), flush=True)
    return out


def dialog_of(method, token):
    job = json.dumps({"method": method, "token": token, "options": {}}).replace('"', '\\"')
    d.sh(f"systemd-run --user --quiet --collect --unit=i42-{token} sh -c 'timeout 200 python3 /run/g7/ask.py \"{job}\" > $XDG_RUNTIME_DIR/{token}.log 2>&1'")
    time.sleep(8)
    u = p.ui()
    d.shot(token)
    for t, w in ((s["title"], words(s["nodes"])) for s in surfaces(u, "files").values()):
        print(token, "surface", json.dumps(t, ensure_ascii=False), json.dumps(w[:40], ensure_ascii=False), flush=True)
    print(token, "asker", d.sh(f"cat $XDG_RUNTIME_DIR/{token}.log | head -5 | cut -c1-200; true"), flush=True)
    d.key("esc")
    time.sleep(2)
    d.sh(f"systemctl --user stop i42-{token} 2>/dev/null; true")
    time.sleep(2)


def t3060():
    for lang in ("C", "de"):
        close_files()
        if lang == "de":
            d.call("root", "printf '[Service]\\nEnvironment=LANG=de_DE.UTF-8 LANGUAGE=de\\n' > /run/systemd/user/app-com.rougeos.Files.service.d/91-lang.conf")
            print(d.sh("systemctl --user daemon-reload; systemctl --user stop app-com.rougeos.Files.service; systemctl --user show -p Environment app-com.rougeos.Files.service"), flush=True)
            time.sleep(3)
        p.open_files()
        places("window-" + lang)
        print(lang, "window words", json.dumps(words(p.front(p.ui())["nodes"])[:30], ensure_ascii=False), flush=True)
        close_files()
        dialog_of("OpenFile", "open" + lang)
        dialog_of("SaveFile", "save" + lang)
    d.sh("systemctl --user set-environment LANG=en_US.UTF-8; systemctl --user unset-environment LANGUAGE")


def t3044():
    close_files()
    u = p.ui()
    d.click(*p.dock_point(p.shell_node("dock-" + TERM)))
    time.sleep(8)
    d.shot("terminal-no-admin")
    print("terminal windows", [[w["app_id"], w["focused"]] for w in p.ui()["windows"]], flush=True)
    d.key("ctrl+shift+q")
    time.sleep(2)


def where():
    for token, extra in (("savew", False), ("saveb", True)):
        job = json.dumps({"method": "SaveFile", "token": token, "options": {}}).replace('"', '\\"')
        d.sh(f"systemd-run --user --quiet --collect --unit=i42-{token} sh -c 'timeout 200 python3 /run/g7/ask.py \"{job}\" > $XDG_RUNTIME_DIR/{token}.log 2>&1'")
        time.sleep(8)
        d.click(440 + 38, 431) if extra else d.click(677, 383)
        time.sleep(3)
        u = p.ui()
        d.shot(token)
        for s_ in surfaces(u, "files").values():
            print(token, s_["title"], json.dumps(words(s_["nodes"]), ensure_ascii=False), flush=True)
        d.key("esc")
        d.key("esc")
        time.sleep(2)
        d.sh(f"systemctl --user stop i42-{token} 2>/dev/null; true")
        time.sleep(2)


part(p, "where", where)
summary()
