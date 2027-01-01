"""T2992/T3003 on image 42: documents opened from Files, by every way, in every view."""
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

HANDLERS = r"""
set -e
data=$(systemctl --user show-environment | sed -n "s/^XDG_DATA_HOME=//p"); data=${data:-$HOME/.local/share}; systemctl --user show-environment | grep ^XDG_
echo "XDG_DATA_HOME=$data"
mkdir -p $data/applications $data/dbus-1/services
entry() { printf '[Desktop Entry]\nType=Application\nName=%s\nExec=%s\nMimeType=%s;\n%s' "$2" "$3" "$4" "$5" > $data/applications/$1.desktop; }
entry org.test.One 'Reader One' "sh -c 'echo %f >> \$XDG_RUNTIME_DIR/one'" text/markdown ''
entry org.test.Two 'Reader Two' "sh -c 'echo %f >> \$XDG_RUNTIME_DIR/two'" text/markdown ''
entry org.test.Mute 'Mute Viewer' 'dbus-test-tool black-hole --name=org.test.Mute' text/csv 'DBusActivatable=true\n'
printf '[D-BUS Service]\nName=org.test.Mute\nExec=/usr/bin/dbus-test-tool black-hole --name=org.test.Mute\n' > $data/dbus-1/services/org.test.Mute.service
command -v dbus-test-tool || echo NO dbus-test-tool
busctl --user call org.freedesktop.DBus /org/freedesktop/DBus org.freedesktop.DBus ReloadConfig >/dev/null && echo reloaded
cd ~/files/Documents
printf '# notes\n' > notes.md; printf 'a,b\n1,2\n' > table.csv; cp /usr/bin/true tool; chmod +x tool; printf '\x00\x01\x02\xfe\xff' > blob.xyz
"""
print("handlers", d.sh(HANDLERS), flush=True)
time.sleep(3)
FIRST = d.disk()
COLOUR = {PIC: (0, 255, 255), JPG: None, DOC: (255, 0, 255)}


def view(v):
    p.press(p.win(), "files-toolbar-view-" + v)
    time.sleep(1.5)


def where(v, name):
    folder_ = "Downloads" if name == JPG else "Documents"
    folder(folder_)
    view(v)
    return folder_


def dialog_words():
    u = p.ui()
    for w in u["wins"]:
        got = p.dialog(w)
        if got:
            return got
    return None


def close_all_preview():
    u = p.ui()
    if pv(u):
        d.key("ctrl+q")
        time.sleep(3)
        if pv(p.ui()):
            print("note: Preview still there after Ctrl+Q", flush=True)
            close_preview()


def try_open(step, v, name, how):
    def run():
        close_all_preview()
        front_files()
        where(v, name)
        if how == "double press":
            p.pick(p.win(), name, count=2)
        else:
            p.pick(p.win(), name)
            if how == "return":
                d.key("ret")
            elif how == "File > Open":
                got = p.menu("File", "Open")
                print("File menu", got[0], "pressed", got[1], flush=True)
            else:
                p.pick(p.win(), name, button="right")
                u = p.until("row menu", lambda u: any(str(m[2]).startswith("Open") for m in p.menu_items(u)), 10)
                print("row menu", [m[2] for m in p.menu_items(u)], flush=True)
                d.click(*next(m for m in p.menu_items(u) if str(m[2]) == "Open" or str(m[2]).startswith("Open "))[5])
        end = time.monotonic() + 25
        while time.monotonic() < end and not pv(p.ui()):
            time.sleep(1)
        time.sleep(4)
        u = p.ui()
        got = [{"title": w["title"], "focused": w["focused"]} for w in pv(u)]
        shot = step.replace(" ", "-").replace(">", "")
        seen = pixels(p, shot, COLOUR[name]) if COLOUR[name] else (d.shot(shot), 999)[1]
        words_ = all_words(u).get(name, [])
        print(step, "preview windows", got, "dialog", dialog_words(), "preview words", words_[:12], "errors", u["errors"], flush=True)
        verdict(f"T2992 {step}", len(got) == 1 and got[0]["title"] == name and got[0]["focused"] and seen > 300, windows=got, pixels=seen)
    part(p, step, run)


for v in ("icons", "list", "columns"):
    for how in ("double press", "return", "File > Open", "row menu"):
        try_open(f"{v} png {how}", v, PIC, how)
    try_open(f"{v} pdf double press", v, DOC, "double press")
    try_open(f"{v} jpg double press", v, JPG, "double press")


def t3003():
    close_all_preview()
    front_files()
    for name in (PIC, DOC, JPG):
        where("list", name)
        p.pick(p.win(), name, count=2)
        time.sleep(6)
        front_files()
    u = p.ui()
    print("preview windows", [w["title"] for w in pv(u)], flush=True)
    print("documents", d.sh("flatpak documents --columns=path,application,permissions 2>&1"), flush=True)
    code = 'for f in $XDG_RUNTIME_DIR/doc/*/*; do if ( echo x >> "$f" ) 2>/dev/null; then echo "WROTE $f"; else echo "refused $f"; fi; test -r "$f" && echo readable; done'
    out = d.call("root", "runuser -u $(getent passwd | awk -F: '$3>=1000 && $3<60000{print $1; exit}') -- true; "
                 "i=$(flatpak ps --columns=instance,application 2>/dev/null | awk '/com.rougeos.Preview/{print $1; exit}'); echo instance=$i")["out"]
    print("root", out, flush=True)
    inner = d.sh("i=$(flatpak ps --columns=instance,application | awk '/com.rougeos.Preview/{print $1; exit}'); echo $i; flatpak enter $i sh -c '" + code + "' 2>&1; true")
    print("inside Preview's sandbox:", inner, flush=True)
    if "instance" not in out or "refused" not in inner:
        i = inner.split()[0] if inner.split() else ""
        print("as root:", d.call("root", f"flatpak enter {i} sh -c 'id; ls -l /run/user/*/doc/*/ ' 2>&1; true")["out"], flush=True)
    now = d.disk()
    bad = diff(FIRST, now, "Documents")
    verdict("T3003 no file changed after opening all and trying to write", not [x for x in bad if x[1] != "Documents"], bad=bad[:5])
    close_all_preview()


part(p, "t3003", t3003)


def refused(step, name, v="list", wait=8):
    def run():
        close_all_preview()
        front_files()
        folder("Documents")
        view(v)
        p.pick(p.win(), name, count=2)
        end = time.monotonic() + wait
        while time.monotonic() < end and not dialog_words() and not pv(p.ui()):
            time.sleep(1)
        time.sleep(2)
        u = p.ui()
        d.shot("no-" + step)
        print(step, "DIALOG", json.dumps(dialog_words(), ensure_ascii=False), "preview", [w["title"] for w in pv(u)],
              "others", [[w["app_id"], w["title"], w["focused"]] for w in u["windows"] if w["app_id"] not in (APP,)], flush=True)
        if dialog_words():
            d.key("ret")
            time.sleep(2)
            print(step, "after Return: dialog", dialog_words(), "selected", p.selected(p.win()), flush=True)
    part(p, "refused " + step, run)


refused("text", "keep.txt")
refused("program", "tool")
refused("unknown", "blob.xyz")
refused("mute app", "table.csv", wait=60)


def openwith():
    front_files()
    folder("Documents")
    view("list")
    for how in ("cancel", "esc", "choose"):
        p.pick(p.win(), "notes.md", count=2)
        u = p.until("Open With", lambda u: any(p.dialog(w) for w in u["wins"]), 20)
        time.sleep(1.5)
        d.shot("openwith-" + how)
        print("Open With DIALOG", json.dumps(dialog_words(), ensure_ascii=False), flush=True)
        w = p.win()
        print("openwith nodes", json.dumps([[n[0], n[1], n[2], n[4]] for n in p.front(p.ui())["nodes"] if str(n[0]).startswith("open-with")], ensure_ascii=False), flush=True)
        if how == "esc":
            d.key("esc")
        elif how == "cancel":
            n = next(n for n in p.front(p.ui())["nodes"] if n[2] == "Cancel" and n[1] == "button")
            d.click(*p.centre(p.front(p.ui()), n))
        else:
            fr = p.front(p.ui())
            n = next(n for n in fr["nodes"] if str(n[2]).startswith("Reader Two"))
            d.click(*p.centre(fr, n))
            time.sleep(1)
            fr = p.front(p.ui())
            b = [n for n in fr["nodes"] if n[1] == "button" and str(n[2]) in ("Open", "Just Once", "Open Once")]
            print("buttons", [n[2] for n in fr["nodes"] if n[1] == "button" and n[0] and str(n[0]).startswith("open-with")], flush=True)
            if b:
                d.click(*p.centre(fr, b[0]))
        time.sleep(3)
        got = d.sh("cat $XDG_RUNTIME_DIR/one $XDG_RUNTIME_DIR/two 2>/dev/null; echo")
        sel = p.selected(p.win())
        print(how, "dialog", dialog_words(), "selected", sel, "delivered", got.strip(), flush=True)
        if how != "choose":
            verdict(f"T2992 Open With, {how}: the dialog goes, the file stays selected, nothing opens", not dialog_words() and sel == ["notes.md"] and not got.strip(), selected=sel, got=got)
        else:
            verdict("T2992 Open With: the chosen app gets the file", "notes.md" in got, got=got)


part(p, "openwith", openwith)
verdict("the files are as they were", not [x for x in diff(FIRST, d.disk(), "Documents") + diff(FIRST, d.disk(), "Downloads") if x[1] not in ("Documents", "Downloads")], bad=[])
summary()
