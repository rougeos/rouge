"""Installed Notes: what it keeps of what a person wrote and where they were."""
import hashlib, json, time
from box import say

APP = "com.rougeos.Notes"


def verdict(name, good, detail=""):
    say(f"CHECK {'pass' if good else 'FAIL'} {name} | {str(detail)[:600]}")


def typing(m, label):
    """Two letters typed with no click and no focus given: do they reach the note?"""
    time.sleep(2)
    v0 = m.value(APP, "notes-editor")
    focused = [n["id"] for n in m.tree(APP) if "focused" in n["states"]]
    m.type("zq")
    time.sleep(2)
    v1 = m.value(APP, "notes-editor")
    good = isinstance(v0, str) and isinstance(v1, str) and v0 != v1 and len(v1) >= len(v0) - 40
    verdict(f"typing with no click {label}", good, ("focused", focused, "lengths", len(str(v0)), len(str(v1))))
    m.shot("typing-" + label.replace(" ", "-").replace(",", ""))
    if v0 != v1:
        m.key("z", "ctrl")
        time.sleep(2)
        verdict(f"undo gives the same text back {label}", m.value(APP, "notes-editor") == v0)


def bar(m, name):
    """The words in the desktop's bar, left of the middle."""
    w, h, px = m.shot(name)
    lit = [x for x in range(0, 640) if any(min(px[(y * w + x) * 3:(y * w + x) * 3 + 3]) > 140 for y in range(4, 24))]
    words = []
    for x in lit:
        if words and x - words[-1][1] <= 11:
            words[-1][1] = x
        else:
            words.append([x, x])
    return words


def menu_new_note(m):
    """File, New Note from the bar: a new note that takes typing."""
    m.move(1270, 400)
    words = bar(m, "bar-notes")
    verdict("menus: the bar holds Notes' name and two menus", len(words) == 4, words)
    if len(words) < 4:
        return
    had = len(m.guest("notesdb", f"/home/{m.user}/apps/{APP}/data/notes.sqlite").get("notes", []))
    m.click(sum(words[3]) // 2, 14)
    time.sleep(1.5)
    m.shot("menu-notes-file")
    # The menu opens under its word; its first row is New Note.
    m.key("down")
    m.key("ret")
    time.sleep(2)
    m.type("made from the bar")
    time.sleep(2)
    now = len(m.guest("notesdb", f"/home/{m.user}/apps/{APP}/data/notes.sqlite").get("notes", []))
    verdict("menus: File, New Note from the bar makes a note that takes typing",
            now == had + 1 and "made from the bar" in str(m.value(APP, "notes-editor")), (had, now, str(m.value(APP, "notes-editor"))[:80]))


def sha(s):
    return hashlib.sha256(str(s).encode()).hexdigest()[:12]


def run(m):
    u = m.user
    db = f"/home/{u}/apps/{APP}/data/notes.sqlite"

    last = {}

    def state(label):
        w = m.window(APP) or {}
        ed = m.node(APP, "notes-editor") or {}
        d = m.guest("notesdb", db)
        say(f"== {label}: window {w.get('w')}x{w.get('h')} at {w.get('x')},{w.get('y')} focused={w.get('focused')}; "
            f"editor len={ed.get('len')} sha={ed.get('sha')} states={ed.get('states')} bounds={ed.get('bounds')}")
        say("   db", json.dumps(d))
        return {"w": w, "ed": ed, "db": d}

    def pic(name):
        time.sleep(1.5)
        # The pointer away from the window, so that it is in no picture.
        m.move(1270, 400)
        time.sleep(1)
        w = m.window(APP)
        ed = m.node(APP, "notes-editor")
        W, H, px = m.shot(name)
        x, y, wd, ht = ed["bounds"]
        x0, y0 = int(w["x"] + x), int(w["y"] + y)
        # The left 250 points of the editor, without its edges: short lines never wrap.
        # Only what is inside the window below its toolbar.
        last["x0"] = x0
        top, end = max(y0 + 2, w["y"] + 46), min(H, y0 + int(ht) - 8, w["y"] + w["h"] - 14)
        return [px[(r * W + x0 + 2) * 3:(r * W + x0 + 250) * 3] for r in range(top, end)]

    def pic_at(name):
        m.move(1270, 400)
        time.sleep(1.5)
        w = m.window(APP)
        W, H, px = m.shot(name)
        x0, top, end = last["x0"], w["y"] + 46, w["y"] + w["h"] - 14
        return [px[(r * W + x0 + 2) * 3:(r * W + x0 + 250) * 3] for r in range(top, end)]

    def same(a, b, label):
        n = min(len(a), len(b))
        rows = [i for i in range(n) if a[i] != b[i]]
        pixels = sum(1 for i in rows for k in range(0, len(a[i]), 3) if sum(abs(a[i][k + j] - b[i][k + j]) for j in range(3)) > 48)
        say(f"   picture {label}: heights {len(a)}/{len(b)}, differing rows {len(rows)}, differing pixels {pixels}"
            + (f", rows {rows[0]}..{rows[-1]}" if rows else ""))

    def rows():
        return [n for n in m.tree(APP) if str(n["id"]).startswith("notes-list") and n["bounds"]]

    def pick(title):
        row = next((n for n in rows() if n["role"] not in ("list", "listbox") and title.lower() in (n["label"] + n.get("head", "")).lower()), None)
        if not row:
            say("   no row for", title, json.dumps(rows())[:1500])
            return False
        m.click(*m.center(APP, row))
        time.sleep(2)
        return True

    w = m.launch(APP, "notes")
    say("launched", json.dumps(w))
    say("tree", json.dumps([[n["id"], n["role"], n["bounds"]] for n in m.tree(APP) if n["id"]]))

    # 1. New Note takes typing with no click: once by the pencil, once by Control-N.
    m.press_node(APP, "notes-toolbar-new")
    m.type("short note alpha\nsecond row of it")
    time.sleep(2)
    v = m.value(APP, "notes-editor")
    say("STEP1 pencil then typing, no click:", "typed text is there" if v and "short note alpha" in str(v) else "NOT there", repr(v)[:200])
    m.key("n", "ctrl")
    time.sleep(1.5)
    long_text = "long note bravo\n" + "".join(f"line {i:02d} text number {i:02d}\n" for i in range(2, 61))
    m.type(long_text)
    time.sleep(3)
    v = m.value(APP, "notes-editor")
    say("STEP1 Control-N then typing, no click:", "typed text is there" if v and "line 60 text number 60" in str(v) else "NOT there",
        "len", len(str(v)), "sha", sha(v))
    say("value head", repr(v)[:300])
    state("two notes written")

    # 2. A selection in the middle, scrolled so that it is not at the top.
    m.key("up", times=31)
    m.key("end")
    m.key("home", "shift")
    time.sleep(1)
    ed = m.node(APP, "notes-editor")
    ex, ey = m.center(APP, ed)
    m.wheel(ex, ey, -2)
    time.sleep(3)
    before = pic("n1-before")
    s0 = state("selected and scrolled")

    pick("short note")
    state("other note open")
    pick("long note")
    state("back on the long note")
    same(before, pic("n2-switched"), "after switching notes and back")

    m.key("w", "ctrl")
    say("closed by Control-W:", bool(m.gone(APP)))
    state("closed")
    w = m.launch(APP, "notes")
    s1 = state("reopened")
    same(before, pic("n3-reopened"), "after close and reopen")

    # 4. Where the keyboard is on reopening: type with no click.
    v0 = m.value(APP, "notes-editor")
    m.type("zq")
    time.sleep(2)
    v1 = m.value(APP, "notes-editor")
    say("STEP4 typing zq with no click after reopen:", "changed the note" if v0 != v1 else "changed NOTHING",
        "| focused nodes:", json.dumps([[n["id"], n["role"], n["states"]] for n in m.tree(APP) if "focused" in n["states"]]))
    state("after typing with no click")
    m.shot("n4-typed-no-click")
    if v0 != v1:
        m.key("z", "ctrl")
        time.sleep(2)
        say("undo: back to the same text:", m.value(APP, "notes-editor") == v0)

    # Narrower, then sign out and in.
    say("focus by accessibility:", m.guest("op", m.sock(APP), json.dumps({"op": "act", "id": "notes-editor", "action": "focus"})))
    time.sleep(2)
    same(before, pic("n4b-reopened-focused"), "after reopen, editor given the keyboard by accessibility (selection drawn)")
    state("reopened, focused")
    w = m.window(APP)
    m.drag(w["x"] + w["w"] + 1, w["y"] + w["h"] / 2, w["x"] + w["w"] - 220, w["y"] + w["h"] / 2)
    time.sleep(2)
    n = m.window(APP)
    if n["w"] >= w["w"] - 50:
        say("pointer drag did not resize; asking the app's inspect interface")
        say(m.guest("op", m.sock(APP), json.dumps({"op": "resize", "width": 640, "height": 550})))
        time.sleep(2)
    s2 = state("made narrower")
    same(before, pic("n5-narrower"), "narrower, live")
    m.key("w", "ctrl")
    say("closed:", bool(m.gone(APP)))
    def cycle(how):
        # Sign Out from the system menu, as a person does: "*" at the left of the bar, its last row.
        m.click(23, 14)
        time.sleep(1.5)
        m.click(64, 182)
        say("signed out by the menu:", bool(m.wait(lambda: m.run(f"findmnt -rn /home/{u} | wc -l")[1].strip().endswith("0"), 60, 2)))
        time.sleep(3)
        m.signin()
        time.sleep(15)
        w = m.window(APP)
        say(f"RESTORE after {how}, Sign Out and sign-in, nothing pressed: Notes window", json.dumps(w))
        m.shot("restore-" + how.replace(" ", "-"))
        return w

    # Open at Sign Out: it should come back where the person was.
    w = m.launch(APP, "notes")
    if cycle("Notes open"):
        typing(m, "after sign-in, window came back by itself")
        same(before, pic_at("r1-came-back"), "came back by itself, narrower (selection not drawn without the keyboard)")
        m.click(w["x"] + w["w"] / 2, w["y"] + 22)
        m.key("w", "ctrl")
    else:
        m.key("w", "ctrl")
    say("closed by Control-W:", bool(m.gone(APP)))
    time.sleep(1)
    cycle("Control-W")
    w = m.launch(APP, "notes")
    s3 = state("opened after sign-in")
    typing(m, "after sign-in, opened by the person")
    say("focus by accessibility:", m.guest("op", m.sock(APP), json.dumps({"op": "act", "id": "notes-editor", "action": "focus"})))
    time.sleep(2)
    pic("n6-signed-in")
    say("window width before narrowing / narrowed / after sign-in:", s1["w"].get("w"), s2["w"].get("w"), s3["w"].get("w"))
    m.key("w", "ctrl")
    m.gone(APP)
    m.launch(APP, "notes")

    # The selection as the editor really holds it: give the editor the keyboard without a pointer and type one letter.
    v0 = m.value(APP, "notes-editor")
    say("focus by accessibility:", m.guest("op", m.sock(APP), json.dumps({"op": "act", "id": "notes-editor", "action": "focus"})))
    time.sleep(2)
    m.type("Q")
    time.sleep(2)
    v1 = str(m.value(APP, "notes-editor"))
    a, b = str(v0).split("\n"), v1.split("\n")
    diff = [(i, x, y) for i, (x, y) in enumerate(zip(a, b)) if x != y]
    say("STEP2 one letter over the kept selection: lines", len(a), "->", len(b), "changed", repr(diff[:4]))
    m.shot("n7-replaced")

    # 3. Killed 2 seconds after typing.
    m.key("n", "ctrl")
    time.sleep(1.5)
    m.type("kept after kill one two three four five")
    time.sleep(2)
    rc, out = m.run(f"{m.mgr} flatpak kill {APP} 2>&1; sleep 2; echo left: $({m.mgr} flatpak ps --columns=application)")
    say("killed 2 s after the last key: rc", rc, out.strip()[-200:], "| window gone:", bool(m.gone(APP)))
    say("   db after kill", json.dumps(m.guest("notesdb", db)))
    w = m.launch(APP, "notes")
    say("STEP3 reopened after kill:", repr(m.value(APP, "notes-editor")))
    state("after kill")
    m.shot("n8-after-kill")
    menu_new_note(m)
    m.key("w", "ctrl")
    m.gone(APP)
    m.launch(APP, "notes")
    typing(m, "after close and reopen, again")
    verdict("typed text is there after it all", "made from the bar" in str(m.value(APP, "notes-editor")), str(m.value(APP, "notes-editor"))[:80])
    m.key("w", "ctrl")
    m.gone(APP)
    rc, out = m.run(f"ls -l /home/{u}/apps/{APP}/data")
    say(out)
