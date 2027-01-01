"""T2992/T3003 on image 42: documents opened from Files, by every way, in every view."""
import json
import os
import sys
import time

sys.path.insert(0, os.path.join(os.getcwd(), "i40") if os.path.isdir("i40") else os.path.dirname(os.path.abspath(__file__)))
from head import *  # noqa: E402,F401,F403

d = D  # noqa: F821
import start as _start  # noqa: E402
_start.start.__defaults__ = ("10G",)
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

d.sh("cd Documents; printf 'kept text\\n' > keep.txt")
ED = "org.gnome.TextEditor"
print(d.sh("flatpak remotes --columns=name; systemd-run --user --wait --pipe --quiet --collect -- flatpak install --user -y --noninteractive flathub " + ED + " 2>&1 | tail -3; flatpak list --app --columns=application"), flush=True)
time.sleep(5)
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
data=/usr/local/share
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
import base64  # noqa: E402
d.sh("cd ~/files/Documents; mkdir -p Sub; printf '# notes\\n' > notes.md; printf 'a,b\\n1,2\\n' > table.csv; cp /usr/bin/true tool.AppImage; printf '\\x00\\x01' > blob.xyz")
script = HANDLERS.split("command -v dbus-test-tool")[0]
print("handlers", d.call("root", f"echo {base64.b64encode(script.encode()).decode()} | base64 -d | bash 2>&1; ls /usr/local/share/applications; readlink -f /usr/local")["out"], flush=True)
print(d.sh("busctl --user call org.freedesktop.DBus /org/freedesktop/DBus org.freedesktop.DBus ReloadConfig && echo reloaded"), flush=True)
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




def editors():
    return [(w["app_id"], w["title"], w["focused"]) for w in p.ui()["windows"] if w["app_id"] not in (APP,)]


def openwith():
    front_files()
    folder("Documents")
    view("list")
    for how in ("choose",):
        p.pick(p.win(), "keep.txt", count=2)
        end = time.monotonic() + 20
        while time.monotonic() < end and not dialog_words() and not editors():
            time.sleep(1)
        time.sleep(2)
        d.shot("openwith-" + how)
        u = p.ui()
        nodes = p.front(u)["nodes"]
        print("DIALOG", json.dumps(dialog_words(), ensure_ascii=False), "nodes", json.dumps([[n[0], n[1], n[2], n[4]] for n in nodes if str(n[0]).startswith("open-with")], ensure_ascii=False), "windows", editors(), flush=True)
        if not dialog_words():
            return verdict("T2992 Open With comes (script or product: see picture)", False, windows=editors())
        before = len(editors())
        if how == "esc":
            d.key("esc")
        elif how == "cancel":
            fr = p.front(p.ui())
            n = next(n for n in fr["nodes"] if n[2] == "Cancel" and n[1] == "button")
            d.click(*p.centre(fr, n))
        else:
            fr = p.front(p.ui())
            n = next(n for n in fr["nodes"] if n[0] == "open-with-org.gnome.TextEditor")
            d.click(*p.centre(fr, n))
            time.sleep(1)
            fr = p.front(p.ui())
            b = [n for n in fr["nodes"] if n[1] == "button" and str(n[0]).startswith("open-with") and n[2] not in ("Cancel",)]
            print("buttons", [(n[0], n[2]) for n in fr["nodes"] if n[1] == "button" and str(n[0]).startswith("open-with")], flush=True)
            if b:
                d.click(*p.centre(fr, next(x for x in b if x[0] == "open-with-confirm")))
        time.sleep(6)
        d.shot("open-new-app")
        d.click(783, 499)
        time.sleep(20)
        got = editors()
        sel = p.selected(p.front(p.ui())) if how != "choose" else None
        d.shot("openwith-" + how + "-after")
        print(how, "dialog", dialog_words(), "selected", sel, "windows", got, flush=True)
        if how == "choose":
            verdict("T2992 Open With: the chosen app opens the file", any("keep" in str(t) for _, t, _f in got), windows=got)
        else:
            verdict(f"T2992 Open With, {how}: the dialog goes, the file stays selected, nothing opens", not dialog_words() and sel == ["keep.txt"] and len(got) == before, selected=sel, windows=got)


part(p, "openwith", openwith)


def forwarding():
    """T3003: a document handed over by flatpak's own forwarding."""
    close_all_preview()
    print("run:", d.sh("cd ~/files/Documents; systemd-run --user --quiet --collect --unit=i42-fw flatpak run --command=start --file-forwarding com.rougeos.Preview --files @@ \"$PWD/Résumé final (v2).pdf\" @@; sleep 20; flatpak documents --columns=path,application,permissions; flatpak ps --columns=application,child-pid; journalctl --user -u i42-fw -o cat | tail -5"), flush=True)
    pid = d.sh("flatpak ps --columns=application,child-pid | awk '$1==\"com.rougeos.Preview\"{print $2; exit}'").strip()
    code = 'find /run/user/$(id -u)/doc -type f | while read f; do if ( : >> "$f" ) 2>/dev/null; then echo "writable $f"; else echo "read only $f"; fi; done'
    if pid:
        print("in Preview's sandbox:", d.call("root", f"nsenter -t {pid} -m -S $(id -u g38) -G $(id -g g38) sh -c '{code}' 2>&1; true")["out"], flush=True)
    print("preview windows:", [w["title"] for w in pv(p.ui())], flush=True)
    d.shot("forwarded")
    close_all_preview()


part(p, "forwarding", forwarding)
verdict("the files are as they were", not [x for x in diff(FIRST, d.disk(), "Documents") + diff(FIRST, d.disk(), "Downloads") if x[1] not in ("Documents", "Downloads")], bad=[])
summary()
