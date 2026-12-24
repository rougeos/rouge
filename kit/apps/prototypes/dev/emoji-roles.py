#!/usr/bin/env python3
# Dev-only trial (T131), on its branch only: not to land as it is. Lets one window draw emoji from
# two fonts at once, for the entry that sets the old and the new size side by side.
#
# The renderer has one emoji family for the whole window, but where that family names no font each
# font role draws emoji with the color font in its own list. A role takes the name of its first
# font as its list, so this writes two copies of the interface font whose names are lists: the
# interface letters, then one of the trial's emoji families (backend-rune/src/dev_emoji.rs names
# them "Kit Dev Emoji <label>"). The interface role gets the new size and the code role the old
# one, both with the interface font's letters. The Mac's symbol font stands between, by its name: a
# symbol that is text (U+263A alone) would otherwise come from the emoji font, which it does not
# without this trial. Standard library alone.
#
#   kit/apps/prototypes/dev/emoji-roles.py [DEST]     (default: build/t131/fonts of this checkout)
#
# It prints the two variables to give the canvas (or build/preview.env).
import pathlib
import struct
import sys

KIT = pathlib.Path(__file__).resolve().parents[3]
FILES = KIT / "fonts" / "files"
ROLES = {
    "KIT_FONT_INTERFACE": ("role-new-size.ttf", "3D", ["InterVariable.ttf", "InterVariable-Italic.ttf"]),
    "KIT_FONT_CODE": ("role-old-size.ttf", "3D old size", ["FiraCode-VF.ttf"]),
}


def named(font, family):
    """The font's bytes with a new `name` table at the end that names `family` (Windows, English)."""
    font = bytearray(font)
    tables = struct.unpack_from(">H", font, 4)[0]
    record = next(r for r in range(12, 12 + 16 * tables, 16) if font[r:r + 4] == b"name")
    records, data = b"", b""
    for name_id, text in ((1, family), (2, "Regular"), (4, family), (6, "KitDevRole")):
        encoded = text.encode("utf-16-be")
        records += struct.pack(">6H", 3, 1, 0x409, name_id, len(encoded), len(data))
        data += encoded
    table = struct.pack(">3H", 0, len(records) // 12, 6 + len(records)) + records + data
    font += bytes(-len(font) % 4)
    padded = table + bytes(-len(table) % 4)
    checksum = sum(struct.unpack(f">{len(padded) // 4}I", padded)) & 0xFFFFFFFF
    struct.pack_into(">3I", font, record + 4, checksum, len(font), len(table))
    return bytes(font + padded)


def main():
    dest = pathlib.Path(sys.argv[1]).resolve() if len(sys.argv) > 1 else KIT.parent / "build" / "t131" / "fonts"
    letters = (FILES / "InterVariable.ttf").read_bytes()
    for role, (file, label, files) in ROLES.items():
        (dest / file).write_bytes(named(letters, f'Inter Variable, "Apple Symbols", "Kit Dev Emoji {label}"'))
        print(f"{role}={':'.join(str(p) for p in [dest / file, *(FILES / f for f in files)])}")


main()
