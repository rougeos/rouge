"""Whether GTK 4 draws our font whole with what the service says of it (T761).

GTK reckons a text's box from the letters as the font has them, and may draw them stretched to whole
rows of pixels (hinting "slight", its own choice). At some sizes a whole row of theirs is then
outside the box, and where GTK cuts to the box that row is lost: a button's word without its top.

No window and no bus: a text as GTK keeps it, drawn on a picture, beside the box it reckons.
By hand, where GTK 4.16 or newer and PyGObject are, and at each new GTK 4: python3 -B letters.py
"""
import os, sys, tempfile
from pathlib import Path

FONTS = Path(__file__).resolve().parents[3] / "kit/fonts/files"
work = tempfile.TemporaryDirectory()
(Path(work.name) / "fonts.conf").write_text(
    f'<?xml version="1.0"?><!DOCTYPE fontconfig SYSTEM "fonts.dtd"><fontconfig><dir>{FONTS}</dir><cachedir>{work.name}</cachedir></fontconfig>')
os.environ["FONTCONFIG_FILE"] = f"{work.name}/fonts.conf"

import cairo, gi
for name, version in (("Gdk", "4.0"), ("Graphene", "1.0"), ("Gsk", "4.0"), ("Gtk", "4.0"), ("PangoCairo", "1.0")):
    gi.require_version(name, version)
from gi.repository import Gdk, Gtk, Pango, PangoCairo
from check import DEFAULTS, INTERFACE

SAID = DEFAULTS[INTERFACE]
FAMILY, POINTS = SAID["font-name"].rsplit(" ", 1)
SIZES = (float(POINTS) * 96 / 72, float(POINTS) * 96 / 72 / 0.75)  # ours, and as an app drawn at three quarters has it
SCALES = (0.75, 0.9375, 1, 1.125, 1.25, 1.5, 1.75, 2, 2.5, 3)
WIDTH, HEIGHT, ABOVE = 600, 260, 60


def hinting():
    """What GTK makes of what the service says (gtkwidget.c, gtk_widget_update_pango_context)."""
    if SAID.get("font-rendering", "automatic") != "manual":
        return cairo.HINT_STYLE_SLIGHT
    return {"none": cairo.HINT_STYLE_NONE, "slight": cairo.HINT_STYLE_SLIGHT, "medium": cairo.HINT_STYLE_MEDIUM, "full": cairo.HINT_STYLE_FULL}[SAID["font-hinting"]]


def outside(weight, size, scale):
    """The pixels of the letters above and below their text's box."""
    options = cairo.FontOptions()
    options.set_antialias(cairo.ANTIALIAS_GRAY)
    options.set_hint_metrics(cairo.HINT_METRICS_OFF)
    options.set_hint_style(hinting())
    context = PangoCairo.FontMap.get_default().create_context()
    PangoCairo.context_set_font_options(context, options)
    context.set_round_glyph_positions(False)
    font = Pango.FontDescription(FAMILY)
    font.set_weight(weight)
    font.set_absolute_size(size * Pango.SCALE)
    context.set_font_description(font)
    if (found := context.load_font(font).describe().get_family()) != FAMILY:
        sys.exit(f"the font is {found}, not {FAMILY}")
    layout = Pango.Layout.new(context)
    layout.set_text("Button Hxgpy", -1)
    snapshot, black = Gtk.Snapshot(), Gdk.RGBA()
    black.parse("black")
    snapshot.append_layout(layout, black)
    node = snapshot.to_node()
    box = node.get_bounds()
    picture = cairo.ImageSurface(cairo.FORMAT_A8, WIDTH, HEIGHT)
    draw = cairo.Context(picture)
    draw.translate(0, ABOVE)
    draw.scale(scale, scale)
    node.draw(draw)
    picture.flush()
    data, stride = picture.get_data(), picture.get_stride()
    drawn = [y for y in range(HEIGHT) if sum(data[y * stride:y * stride + WIDTH]) > 80]
    return ABOVE + box.get_y() * scale - drawn[0], drawn[-1] + 1 - ABOVE - (box.get_y() + box.get_height()) * scale


failed = 0
print(f"GTK {Gtk.get_major_version()}.{Gtk.get_minor_version()}.{Gtk.get_micro_version()}, {FAMILY}, {hinting().name if hasattr(hinting(), 'name') else hinting()}")
for weight in (Pango.Weight.NORMAL, Pango.Weight.BOLD):
    for size in SIZES:
        for scale in SCALES:
            above, below = outside(weight, size, scale)
            whole = max(above, below) < 0.999
            failed += not whole
            print(f"{'PASS' if whole else 'FAIL'}  {weight.value_nick} {size:.2f} px at {scale}: {above:.2f} px above its box, {below:.2f} below", flush=True)
sys.exit(1 if failed else 0)
