"""Files: T2885 (Trash) and T3143 (files dragged out)."""
import os
import sys
import time

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from l47 import *  # noqa: E402,F401,F403

d = D  # noqa: F821
p = boot(d)
WHICH = globals().get("WHICH", "trash")
DUMP = ("cd ~/files && find Documents Downloads -type f -exec sha256sum {} + | cut -c1-12,65- | LC_ALL=C sort -k2; echo -- dirs; "
        "find Documents Downloads -mindepth 1 -type d | sort; echo -- trash; "
        "cd ~/trash && find . -mindepth 1 | LC_ALL=C sort | head -60; find files -type f -exec sha256sum {} + | cut -c1-12,65-")


def disk(tag):
    got = p.sh(DUMP, check=False)
    say(tag, "disk:\n" + got)
    return got


def kept(got):
    return got.split("-- trash")[0]


def trashed(got):
    return got.split("-- trash", 1)[1]


def seen(tag):
    look(p, tag, FILES, 80)


def row_node(name):
    return find(p, FILES, lambda n: str(n[2]) in (name, name + ".txt") and n[3][0] > 185 and n[3][1] > 50)


def row(name, button="left", mods=None):
    n = row_node(name)
    if not n:
        say("no row", name, texts(p, FILES)[:60])
        p.shot("no-row-" + name)
        raise LookupError(name)
    if mods:
        d.events([[{"type": "key", "data": {"down": True, "key": {"type": "qcode", "data": mods}}}]], 0.1)
    d.click(*at(p, FILES, n), button=button)
    if mods:
        d.events([[{"type": "key", "data": {"down": False, "key": {"type": "qcode", "data": mods}}}]], 0.1)
    time.sleep(1)
    return n


def place(name):
    tap(p, FILES, lambda n: str(n[2]) == name and n[3][0] < 185, "place " + name)
    time.sleep(2)


def menu(item, tag=None):
    p.ui()
    p.shot(tag or "menu-" + item.split()[0].lower())
    got = find(p, FILES, lambda n: str(n[2]) == item and n[1].startswith("menuitem"), read=False)
    say("context menu:", [(n[2], n[4]) for n in nodes(p, FILES) if n[1].startswith("menuitem")] or
        [(n[2], n[4]) for n in p.u["shell"] if n[1].startswith("menuitem") and n[3] and n[3][1] >= 26 and not str(n[0]).startswith("dock")])
    if got:
        d.click(*at(p, FILES, got))
    else:
        shell(p, lambda n: str(n[2]) == item and n[1].startswith("menuitem"), "menu item " + item)
    time.sleep(2)


def bar(title, item, tag):
    p.ui()
    t = next(n for n in p.u["shell"] if str(n[0]).startswith("menu-bar-app-menu-") and n[2] == title and n[3])
    x, y, w, h = t[3]
    d.click(x + w / 2, y + h / 2)
    time.sleep(1.5)
    p.shot(tag)
    p.ui()
    items = [n for n in p.u["shell"] if n[1].startswith("menuitem") and n[3] and n[3][1] >= 26 and not str(n[0]).startswith("dock")]
    say(tag, "menu", title, [(n[2], "off" if "disabled" in (n[4] or []) else "") for n in items])
    got = next((n for n in items if n[2] == item and "disabled" not in (n[4] or [])), None)
    if got:
        x, y, w, h = got[3]
        d.click(x + w / 2, y + h / 2)
    else:
        d.key("esc")
    time.sleep(2)
    return bool(got)


def buttons(tag):
    p.ui()
    got = [n for n in nodes(p, FILES) if n[1] == "button" and n[3] and n[0] and ("removal" in n[0] or "restore" in n[0] or "trash" in n[0] or "problem" in n[0])]
    say(tag, "dialog buttons:", [(n[0], n[2]) for n in got])
    return got


def dialog_press(word, tag):
    got = buttons(tag)
    n = next((n for n in got if str(n[2]) == word), None) or find(p, FILES, lambda n: str(n[2]) == word and n[1] == "button", read=False)
    if not n:
        say(tag, "no button", word)
        return False
    d.click(*at(p, FILES, n))
    time.sleep(3)
    return True


def seed():
    p.sh("cd ~/files && rm -rf Documents/* Downloads/* && echo note-one > Documents/note.txt && echo report-two > Documents/report.txt "
         "&& mkdir -p Documents/pile/deep && echo a > Documents/pile/a.txt && echo b > Documents/pile/deep/b.txt "
         "&& echo list-three > Documents/list.txt && echo keep > Documents/keep.txt && echo note-other > Downloads/note.txt")


def trash():
    seed()
    launch(p, "files", FILES, settle=8)
    place("Documents")
    start_ = disk("start")
    # By key, then Undo.
    row("note")
    d.key("ctrl+backspace")
    time.sleep(3)
    seen("trashed-key")
    got = disk("after Control-Backspace on note.txt")
    verdict("T2885 Move to Trash by key: the file leaves Documents and is in Trash", "Documents/note.txt" not in kept(got) and "note.txt" in trashed(got))
    d.key("ctrl+z")
    time.sleep(3)
    seen("undone")
    got = disk("after Undo")
    verdict("T2885 Undo brings it back, same bytes", kept(got) == kept(start_))
    # A folder by the context menu, then Undo by the menu bar.
    row("pile", button="right")
    menu("Move to Trash", "ctx-folder")
    seen("trashed-folder")
    got = disk("after context Move to Trash on pile")
    verdict("T2885 Move to Trash of a folder by its menu", "Documents/pile" not in kept(got) and "pile/deep/b.txt" in trashed(got))
    bar("Edit", "Undo", "bar-undo")
    got = disk("after Edit > Undo")
    seen("undone-folder")
    verdict("T2885 Undo of a folder by the menu bar", kept(got) == kept(start_))
    # Delete key, and File menu.
    row("report")
    d.key("delete")
    time.sleep(3)
    got = disk("after Delete key")
    verdict("T2885 the Delete key moves to Trash", "Documents/report.txt" not in kept(got) and "report.txt" in trashed(got))
    row("pile")
    ok = bar("File", "Move to Trash", "bar-file")
    got = disk("after File > Move to Trash")
    verdict("T2885 File > Move to Trash", ok and "Documents/pile" not in kept(got))
    # Two of one name in Trash.
    row("note")
    d.key("ctrl+backspace")
    time.sleep(2)
    place("Downloads")
    row("note")
    d.key("ctrl+backspace")
    time.sleep(2)
    place("Trash")
    seen("trash-view")
    disk("four items and a folder in Trash")
    names = [str(x) for x in texts(p, FILES)]
    say("trash view nodes:", [(n[0], n[1], n[2], n[3]) for n in nodes(p, FILES) if n[2] and n[3]][:90])
    # Put Back: the folder by key, a file by the button or its menu.
    row("pile")
    d.key("ctrl+backspace")
    time.sleep(4)
    seen("put-back-folder")
    got = disk("after Put Back of pile")
    verdict("T2885 Put Back of a folder by key: whole again in Documents", "Documents/pile/deep/b.txt" in got.split("-- dirs")[0] and "pile" not in trashed(got))
    place("Trash")
    row("report.txt", button="right")
    menu("Put Back", "ctx-putback")
    time.sleep(2)
    got = disk("after Put Back of report")
    verdict("T2885 Put Back of a file by its menu", "Documents/report.txt" in kept(got) and "report.txt" not in trashed(got))
    # A taken name.
    p.sh("echo a-new-note > ~/files/Documents/note.txt")
    place("Trash")
    rows = [n for n in (p.ui() and nodes(p, FILES)) if str(n[2]) in ("note", "note.txt") and n[3] and n[3][0] > 185]
    say("the two notes:", [(n[0], n[2], n[3]) for n in rows], "folders:", [n[2] for n in nodes(p, FILES) if str(n[2]) in ("Documents", "Downloads")])
    n = find(p, FILES, lambda n: str(n[2]) == "Documents" and n[3][0] > 300, read=False)
    if n and rows:
        y = n[3][1]
        pick = min(rows, key=lambda r: abs(r[3][1] - y))
        d.click(*at(p, FILES, pick))
        time.sleep(1)
        d.key("ctrl+backspace")
        time.sleep(3)
        seen("taken-name")
        buttons("taken")
        before = disk("while asked")
        said = [t for t in texts(p, FILES) if "already" in str(t)]
        verdict("T2885 a taken name: asks first", bool(said) and "a-new-note" not in trashed(before), said=said)
        d.key("esc")
        time.sleep(2)
        got = disk("after Escape")
        verdict("T2885 a taken name: Escape changes nothing", got == before)
        d.click(*at(p, FILES, pick))
        d.key("ctrl+backspace")
        time.sleep(3)
        dialog_press("Keep Both", "keep-both")
        seen("kept-both")
        got = disk("after Keep Both")
        verdict("T2885 Keep Both: the new note stays, the old comes back under another name",
                kept(got).count("note") >= 2, documents=kept(got))
    else:
        verdict("T2885 taken name: rows found (script)", False)
    # Delete Immediately: folder, by menu; cancel first.
    place("Documents")
    row("pile")
    d.key("ctrl+backspace")
    time.sleep(2)
    row("list")
    d.key("ctrl+backspace")
    time.sleep(2)
    place("Trash")
    before = disk("before Delete Immediately")
    row("pile", button="right")
    menu("Delete Immediately…", "ctx-delete")
    seen("delete-question")
    buttons("delete-question")
    d.key("esc")
    time.sleep(2)
    got = disk("after Escape")
    verdict("T2885 Delete Immediately: Escape keeps everything", got == before)
    row("pile")
    d.key("ctrl+alt+backspace")
    time.sleep(3)
    seen("delete-question-key")
    dialog_press("Delete Immediately", "delete-confirm")
    time.sleep(3)
    seen("deleted-folder")
    got = disk("after Delete Immediately of pile")
    verdict("T2885 Delete Immediately of a folder: gone from disk, the rest stays",
            "pile" not in trashed(got) and "list.txt" in trashed(got) and kept(got) == kept(before))
    row("list.txt")
    d.key("ctrl+alt+backspace")
    time.sleep(3)
    p.shot("delete-file-question")
    d.key("ret")
    time.sleep(4)
    got2 = disk("after Delete Immediately of list, confirmed by Return")
    verdict("T2885 Delete Immediately of a file, Return confirms", "list.txt" not in trashed(got2) and kept(got2) == kept(got))
    # Empty Trash.
    place("Documents")
    row("keep")
    d.key("ctrl+backspace")
    time.sleep(2)
    p.sh("mkdir -p ~/files/Documents/two && echo in-two > ~/files/Documents/two/x.txt")
    time.sleep(3)
    row("two")
    d.key("ctrl+backspace")
    time.sleep(3)
    place("Trash")
    before = disk("before Empty Trash")
    row_any = find(p, FILES, lambda n: str(n[2]) == "keep.txt" and n[3][0] > 185)
    if row_any:
        d.click(*at(p, FILES, row_any))
    d.key("ctrl+shift+backspace")
    time.sleep(3)
    seen("empty-question-key")
    buttons("empty-question")
    d.key("esc")
    time.sleep(2)
    got = disk("after Escape")
    verdict("T2885 Empty Trash: Escape keeps everything", got == before)
    ok = bar("File", "Empty Trash…", "bar-empty")
    seen("empty-question-menu")
    ok = dialog_press("Empty Trash", "empty-confirm") and ok
    time.sleep(5)
    seen("emptied")
    got = disk("after Empty Trash")
    files_left = [l for l in trashed(got).splitlines() if l.startswith("./") and any(w in l for w in ("keep", "two", "note", "x.txt", "list", "pile", "report"))]
    verdict("T2885 Empty Trash: nothing left in Trash on disk, Documents as before", ok and not files_left and kept(got) == kept(before), left=files_left)
    quit_(p, FILES)
    launch(p, "files", FILES, settle=8)
    place("Trash")
    seen("trash-after-reopen")


def open_files():
    if not wins(p, FILES):
        launch(p, "files", FILES, settle=8)
    front(p, FILES)


def pick(names):
    place("Documents")
    row(names[0])
    for n in names[1:]:
        row(n, mods="ctrl")


def source(name):
    return at(p, FILES, row_node(name))


def drop_into(tag, target, xy, names):
    front(p, FILES)
    pick(names)
    p.shot(tag + "-picked")
    x0, y0 = source(names[-1])
    before = disk(tag + " before")
    drag(p, x0, y0, *xy)
    time.sleep(6)
    p.ui()
    p.shot(tag + "-dropped")
    say(tag, "windows:", brief(p))
    after = disk(tag + " after")
    verdict(f"T3143 {tag}: the originals stay", kept(after) == kept(before))


GTK = "org.gnome.TextEditor"


def boxes():
    # Text Editor's and GTK's tree are not read: pictures say what it got.
    got = p.sh(f"flatpak remotes --columns=name,url; flatpak install --user -y --noninteractive flathub {GTK} 2>&1 | tail -15", check=False, timeout=900)
    say("install:", got)
    say("permissions:", p.sh(f"flatpak info --show-permissions {GTK}", check=False))


def gtk_open():
    p.sh(f"nohup systemd-run --user --quiet flatpak run {GTK} --new-window >/dev/null 2>&1; true", check=False)
    p.until("text editor or its question", lambda u: wins(p, GTK, read=False) or any(n[0] == "question-answer" for n in u["shell"]), 90)
    if not wins(p, GTK, read=False):
        time.sleep(2)
        p.ui()
        say("asked first:", [n[2] for n in p.u["shell"] if str(n[0]).startswith("question")])
        p.shot("open-new-app")
        shell(p, lambda n: n[0] == "question-answer", "open the new app")
        p.until("text editor", lambda u: wins(p, GTK, read=False), 60)
    time.sleep(8)


def drags():
    seed()
    p.sh("cd ~/files/Documents && echo list-three > list.txt")
    launch(p, "files", FILES, settle=8)
    place("Documents")
    move(p, FILES, 5)
    launch(p, "notes", NOTES, settle=10)
    ids(p, NOTES)
    tap(p, NOTES, lambda n: str(n[0]).startswith("notes-new") or str(n[2]) == "New Note", "new note")
    time.sleep(3)
    p.type("body: ")
    time.sleep(2)
    move(p, NOTES, 1020)
    look(p, "notes-beside", NOTES)
    nw = wins(p, NOTES)[-1]
    body = (nw["x"] + nw["width"] - 150, nw["y"] + nw["height"] * 0.6)
    for view, key in (("list", "ctrl+2"), ("icons", "ctrl+1")):
        front(p, FILES)
        d.key(key)
        time.sleep(3)
        for what, names in (("file", ["note"]), ("folder", ["pile"]), ("several", ["note", "report", "list"])):
            drop_into(f"notes-{view}-{what}", NOTES, body, names)
            look(p, f"notes-{view}-{what}-tree", NOTES, 40)
            front(p, NOTES)
            d.click(*body)
            d.key("ctrl+a")
            p.type("body ")
            time.sleep(1)
    d.key("ctrl+q")
    time.sleep(3)
    front(p, FILES)
    d.key("ctrl+2")
    time.sleep(2)
    launch(p, "terminal", TERM, settle=12)
    if not [n for n in nodes(p, TERM) if str(n[0]).startswith("terminal-screen-")]:
        tap(p, TERM, lambda n: str(n[0]).startswith("terminal-new-"), "new shell", 60)
        time.sleep(10)
    move(p, TERM, 1060)
    tw = wins(p, TERM)[-1]
    shell_at = (tw["x"] + 500, tw["y"] + tw["height"] * 0.7)
    for what, names in (("file", ["note"]), ("several", ["note", "report"])):
        drop_into(f"terminal-{what}", TERM, shell_at, names)
        front(p, TERM)
        d.key("ctrl+c")
        time.sleep(1)
    d.key("ctrl+shift+q")
    time.sleep(3)


def sandbox_drags():
    boxes()
    open_files()
    place("Documents")
    move(p, FILES, 5)
    for mode in ("no-folders", "home-folder"):
        if mode == "home-folder":
            p.sh(f"flatpak override --user --filesystem=home {GTK}")
            say("overrides:", p.sh(f"flatpak override --user --show {GTK}", check=False))
        for view, key, what, names in (("list", "ctrl+2", "file", ["note"]), ("icons", "ctrl+1", "file", ["report"]),
                                       ("list", "ctrl+2", "several", ["note", "report", "list"]), ("list", "ctrl+2", "folder", ["pile"])):
            gtk_open()
            move(p, GTK, 1050)
            w = wins(p, GTK)[-1]
            say("editor window:", brief(p))
            front(p, FILES)
            d.key(key)
            time.sleep(3)
            drop_into(f"gtk-{mode}-{view}-{what}", GTK, (w["x"] + w["width"] - 150, w["y"] + w["height"] * 0.65), names)
            time.sleep(3)
            p.shot(f"gtk-{mode}-{view}-{what}-later")
            say(f"gtk {mode}: windows", brief(p))
            p.sh(f"flatpak kill {GTK}; rm -rf ~/.var/app/{GTK}/data ~/.var/app/{GTK}/cache; true", check=False)
            time.sleep(3)
    say("journal:", p.sh("journalctl --user -b --no-pager | grep -i -E 'portal|filetransfer|document|drag|drop' | tail -30", check=False))


if WHICH == "trash":
    part(p, "trash", trash)
else:
    part(p, "drags", drags)
    part(p, "sandbox drags", sandbox_drags)
summary()
