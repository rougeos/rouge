"""TRIAL ONLY (T1594): what a typed emoji does where no text field is in use, and in programs
whose text can only be seen. Nothing here is judged: it is told as seen."""
import os, subprocess, sys, time
from rig import A, App, Compositor, BIN, LIB, ROOT, K, ESC, TERMINALS, report, show, windows, toolkits

EMOJI = "\U0001F389"
FILES = os.environ.get("KIT_JOB_FILES", "/tmp")
TREE = '''import gi
gi.require_version("Gtk", "3.0")
from gi.repository import Gtk
w = Gtk.Window(title="tree"); w.set_default_size(400, 300)
m = Gtk.ListStore(str)
for n in ("alpha", "beta", "gamma"): m.append([n])
t = Gtk.TreeView(model=m); t.append_column(Gtk.TreeViewColumn("name", Gtk.CellRendererText(), text=0)); w.add(t)
w.connect("key-press-event", lambda _, e: print("key", e.keyval, e.hardware_keycode, flush=True))
t.get_selection().connect("changed", lambda s: s.get_selected()[1] and print("add", m[s.get_selected()[1]][0].encode().hex(), flush=True))
w.connect("destroy", Gtk.main_quit); w.show_all(); t.grab_focus(); Gtk.main()
'''
QLIST = '''import sys
from PyQt6.QtWidgets import QApplication, QListWidget
a = QApplication(sys.argv); w = QListWidget(); w.addItems(["alpha", "beta", "gamma"]); w.resize(400, 300); w.setWindowTitle("list")
w.currentTextChanged.connect(lambda t: print("add", t.encode().hex(), flush=True)); w.show(); w.setFocus(); sys.exit(a.exec())
'''
NOINPUT = '''<!DOCTYPE html><meta charset="utf-8"><title>page</title><p>nothing to type in</p><script>
addEventListener("keydown", e => document.title = "key " + e.key + " " + e.code + " " + e.keyCode);
</script>'''
PICTURES = {"dosbox": [os.path.join(BIN, "dosbox")], "scummvm": [os.path.join(BIN, "scummvm")]}


def spawn(comp, name, argv):
    env = toolkits.client_env(ROOT, comp.rt, [])
    env["PATH"] = BIN + ":" + env["PATH"]
    out = open(os.path.join(comp.dir, name + ".log"), "w+")
    before = windows(comp)
    p = subprocess.Popen(argv, env=env, stdout=out, stderr=subprocess.STDOUT, start_new_session=True, cwd=comp.dir)
    end = time.monotonic() + 60
    while not windows(comp) - before:
        if time.monotonic() > end or p.poll() is not None:
            out.seek(0); toolkits.stop_window(p)
            raise RuntimeError("no window: " + out.read()[-600:])
        time.sleep(0.2)
    time.sleep(4.0)
    new = max(windows(comp) - before)
    comp.ask(cmd="test_focus", id=new); time.sleep(0.5)
    return p, out


def picture(comp, name):
    path = os.path.join(comp.rt, "toolkits.control")
    data = toolkits.picture(path, (0, 0) + toolkits.SIZE)
    open(os.path.join(FILES, name + ".png"), "wb").write(data)
    return data


def send(comp, kind, on):
    comp.ask(cmd="test_type", text=EMOJI, keymap=kind, codes=[195], send=on)
    time.sleep(1.0)


checked = 0
for name in (A.only or "vim,tree,list,page-firefox,page-chromium,dosbox,scummvm").split(","):
    for kind in ("own", "added"):
        comp = p = None
        try:
            comp = Compositor(f"{name}-{kind}")
            if name == "vim":
                f = os.path.join(comp.dir, "f")
                p, out = spawn(comp, name, TERMINALS["foot"](f"vim -u NONE -i NONE {f}"))
                for c in ("i", "a"): comp.key(K[c])
                comp.key(ESC); time.sleep(0.5); picture(comp, f"vim-{kind}-before")
                send(comp, kind, True); picture(comp, f"vim-{kind}-after")
                # Still in the command mode: "i" starts typing again.
                comp.key(K["i"]); comp.key(K["b"]); comp.key(ESC); time.sleep(0.3)
                comp.key(42, "press"); comp.key(39); comp.key(42, "release"); comp.key(K["w"]); comp.key(K["q"]); comp.key(28); time.sleep(1.5)
                report(app=name, keymap=kind, file=show(open(f).read()))
            elif name in ("tree", "list"):
                src = os.path.join(comp.dir, "a.py"); open(src, "w").write(TREE if name == "tree" else QLIST)
                p, out = spawn(comp, name, [sys.executable, "-u", src])
                before = picture(comp, f"{name}-{kind}-before"); send(comp, kind, True); after = picture(comp, f"{name}-{kind}-after")
                out.seek(0)
                report(app=name, keymap=kind, said=out.read()[-300:], pixels_changed=toolkits.differ(before, after))
            elif name.startswith("page-"):
                import rig
                rig.PAGE = NOINPUT.encode()
                p = None
                app = App(comp, name[5:])
                before = picture(comp, f"{name}-{kind}-before"); send(comp, kind, True); after = picture(comp, f"{name}-{kind}-after")
                titles = [w.get("title") for w in comp.ask(cmd="windows")["windows"] if w.get("mapped")]
                report(app=name, keymap=kind, titles=titles, pixels_changed=toolkits.differ(before, after))
                app.stop()
            else:
                p, out = spawn(comp, name, PICTURES[name])
                if name == "scummvm":  # its search field
                    comp.ask(cmd="test_click", x=487, y=222); time.sleep(0.5)
                comp.key(K["a"]); time.sleep(1.0); one = picture(comp, f"{name}-{kind}-before")
                send(comp, kind, False); same = picture(comp, f"{name}-{kind}-control")
                send(comp, kind, True); two = picture(comp, f"{name}-{kind}-after")
                comp.key(K["b"]); time.sleep(1.0); picture(comp, f"{name}-{kind}-then-b")
                report(app=name, keymap=kind, changed_without=toolkits.differ(one, same), changed_with=toolkits.differ(one, two), alive=p.poll() is None)
            checked += 1
        except Exception as e:
            report(app=name, keymap=kind, error=repr(e)[:800])
        finally:
            if p: toolkits.stop_window(p)
            if comp: comp.stop()
print(f"DONE: {checked} cases", flush=True)
raise SystemExit(0 if checked else 1)
