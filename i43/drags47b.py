"""T3143 again: Text Editor with the home folder allowed, its saved state removed before each drop, so that
no tab comes back from an earlier run."""
import os
f = os.path.dirname(os.path.abspath(__file__)) + "/files47.py"
exec(compile(open(f).read().split('if WHICH == "trash":')[0], f, "exec"))


def fresh():
    boxes()
    seed()
    p.sh("cd ~/files/Documents && echo list-three > list.txt")
    open_files()
    place("Documents")
    move(p, FILES, 5)
    p.sh(f"flatpak override --user --filesystem=home {GTK}")
    for i, (view, key, what, names) in enumerate((("list", "ctrl+2", "file", ["note"]), ("list", "ctrl+2", "several", ["note", "report", "list"]),
                                                  ("icons", "ctrl+1", "file", ["report"]))):
        p.sh(f"flatpak kill {GTK}; sleep 2; rm -rf ~/.var/app/{GTK}; true", check=False)
        gtk_open()
        move(p, GTK, 1050)
        w = wins(p, GTK)[-1]
        front(p, FILES)
        d.key(key)
        time.sleep(3)
        p.shot(f"fresh-{view}-{what}-empty")
        drop_into(f"fresh-{view}-{what}", GTK, (w["x"] + w["width"] - 150, w["y"] + w["height"] * 0.65), names)
        time.sleep(15)
        p.shot(f"fresh-{view}-{what}-later")
        front(p, GTK)
        time.sleep(3)
        p.shot(f"fresh-{view}-{what}-front")
    say("originals:", p.sh("cd ~/files/Documents && grep . note.txt report.txt list.txt", check=False))


part(p, "fresh", fresh)
summary()
