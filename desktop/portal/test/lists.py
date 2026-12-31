#!/usr/bin/env python3
"""GTK 3's drop-down lists with our larger text (docs/gtk-style.md, T1844): the file that the built program
writes, read by a real GTK 3. Some apps hold these lists at a fixed height, and our text does not fit in it
without a rule of its own.

    python3 test/lists.py --program target/checked/rouge-gtk-style

Needs GTK 3 with its Python module, and Xvfb for a screen. All is measured once more without the rule. If
that is right too, either this check sees nothing or GTK has changed, and the rule may go.
"""
import argparse, json, os, subprocess, sys, tempfile
from pathlib import Path

sys.path.insert(0, str(Path(__file__).parent))
from check import DEFAULTS, INTERFACE, check, failures  # noqa: E402

FONTS = Path(__file__).resolve().parents[3] / "kit/fonts/files"
RULE = "combobox button cellview { margin-top: -3px; margin-bottom: -3px; }\n"
# What two apps built on wxWidgets hold their lists at (seen in Aegisub and in Tenacity), and how many rows of
# pixels a word may lose there when it has letters that go below the line.
HELD = {25: 3, 27: 1}
WORDS = ("Hxn", "Hxgpy")


def measure():
    """In a process of its own, for GTK reads the file once: the heights, and the rows of pixels of a list's words."""
    import gi
    gi.require_version("Gtk", "3.0")
    from gi.repository import Gdk, Gtk

    class Holder(Gtk.Fixed):
        """Gives its list the height it wants, as wxWidgets does, whatever the list asks for."""
        height = 0

        def do_size_allocate(self, given):
            Gtk.Fixed.do_size_allocate(self, given)
            place = Gdk.Rectangle()
            place.width, place.height = 200, self.height
            self.get_children()[0].size_allocate(place)

    def a_list(words):
        made = Gtk.ComboBoxText()
        for text in (words, "Another"):
            made.append_text(text)
        made.set_active(0)
        return made

    def picture(words, height):
        window, holder = Gtk.OffscreenWindow(), Holder()
        holder.height = height
        holder.set_size_request(220, 60)
        holder.put(a_list(words), 0, 0)
        window.add(holder)
        window.show_all()
        while Gtk.events_pending():
            Gtk.main_iteration()
        drawn = window.get_pixbuf()
        data, stride = drawn.get_pixels(), drawn.get_rowstride()
        return [data[y * stride:(y + 1) * stride] for y in range(drawn.get_height())]

    def rows(words, height):
        """Where the words are: what differs from the same list with none."""
        there = [y for y, (one, other) in enumerate(zip(picture(words, height), picture(" ", height))) if one != other]
        return there[-1] + 1 - there[0] if there else 0

    window, box, ordinary, button = Gtk.OffscreenWindow(), Gtk.Box(), a_list(WORDS[1]), Gtk.Button(label=WORDS[1])
    window.add(box)
    box.add(ordinary)
    box.add(button)
    window.show_all()
    asked = ordinary.get_preferred_height().natural_height
    opened = [item.get_preferred_height().natural_height for item in ordinary.get_popup_accessible().get_widget().get_children()]
    version = f"{Gtk.get_major_version()}.{Gtk.get_minor_version()}.{Gtk.get_micro_version()}"
    family = window.get_style_context().get_property("font", Gtk.StateFlags.NORMAL).to_string()
    print(json.dumps({"gtk": version, "font": family, "list": asked, "button": button.get_preferred_height().natural_height,
                      "opened": opened, "rows": [rows(words, asked) for words in WORDS], "held": {height: [rows(words, height) for words in WORDS] for height in HELD}}))


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--program", type=Path)
    parser.add_argument("--measure", action="store_true")
    options = parser.parse_args()
    if options.measure:
        return measure()
    with tempfile.TemporaryDirectory() as folder:
        folder = Path(folder)
        (folder / "fonts.conf").write_text(
            f'<?xml version="1.0"?><!DOCTYPE fontconfig SYSTEM "fonts.dtd"><fontconfig><dir>{FONTS}</dir><cachedir>{folder}/fonts</cachedir></fontconfig>')
        given = {**os.environ, "XDG_CONFIG_HOME": f"{folder}/config", "XDG_DATA_HOME": f"{folder}/data", "XDG_RUNTIME_DIR": f"{folder}", "FONTCONFIG_FILE": f"{folder}/fonts.conf",
                 "GDK_BACKEND": "x11", "GDK_SCALE": "1", "NO_AT_BRIDGE": "1", "GTK_THEME": "Adwaita"}
        ours = folder / "config/gtk-3.0"
        ours.mkdir(parents=True)
        # (The base system makes this one for each account: docs/gtk-style.md.)
        (folder / "data/icons/rouge-look").mkdir(parents=True)
        (ours / "settings.ini").write_text(f"[Settings]\ngtk-font-name={DEFAULTS[INTERFACE]['font-name']}\ngtk-xft-dpi=98304\n")
        subprocess.run([options.program.resolve(), "on"], env=given, check=True)
        text = (ours / "gtk.css").read_text()

        def measured(css):
            (ours / "gtk.css").write_text(css)
            done = subprocess.run(["xvfb-run", "-a", sys.executable, __file__, "--measure"], env=given, capture_output=True, text=True, timeout=60)
            if done.returncode:
                sys.exit(f"GTK 3 could not be asked: {done.stderr[-2000:]}")
            return json.loads(done.stdout.splitlines()[-1])

        check("the file for GTK 3 has the rule once", text.count(RULE) == 1, text)
        now, without = measured(text), measured(text.replace(RULE, ""))
    print(f"with the rule: {now}\nwithout it: {without}")
    plain, tails = now["rows"]
    for height, lost in HELD.items():
        held, before = now["held"][str(height)], without["held"][str(height)]
        check(f"a list held at {height} px shows its words whole, down to the line", held[0] == plain > 0, (held[0], plain))
        check(f"and no more than {lost} rows of what goes below it are lost", held[1] >= tails - lost, (held[1], tails))
        check("without the rule the words themselves are cut", before[0] < plain, (before[0], plain))
    check("an ordinary list is as high as the button beside it", now["list"] == now["button"], (now["list"], now["button"]))
    check("the rows of an opened list stay as they were", now["opened"] == without["opened"], (now["opened"], without["opened"]))
    check("without the rule an ordinary list is higher than the button", without["list"] > without["button"], (without["list"], without["button"]))
    print(f"{len(failures)} failed" if failures else "all passed")
    sys.exit(bool(failures))


main()
