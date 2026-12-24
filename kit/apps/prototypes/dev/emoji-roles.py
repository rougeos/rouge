#!/usr/bin/env python3
# Dev-only trial (T131), on its branch only: not to land as it is. Lets one window draw emoji at
# three sizes at once, for the entry that sets them side by side in text fields.
#
# The renderer has one emoji family for the whole window, but where that family names no font each
# font role draws emoji with the color font in its own list. A role takes the name of its first
# font as its list, so this writes two copies of the interface font whose names are lists: the
# interface letters, then one of the trial's emoji families (backend-rune/src/dev_emoji.rs names
# them "Kit Dev Emoji <label>"). The interface role gets the new size and the code role the old
# one, both with the interface font's letters. The Mac's symbol font stands between, by its name: a
# symbol that is text (U+263A alone) would otherwise come from the emoji font, which it does not
# without this trial.
#
# The third size is a second face of the new size's family, of weight 500: text of weight 401 takes
# it, with letters no eye can tell from 400. It is our emoji as large as the Mac draws its own in
# text up to 16 pt: 1.25 em (ours are 48 px of 39, 1.23), 1.31 em apart, their middle at the same
# height as the new size's. Standard library alone.
#
#   kit/apps/prototypes/dev/emoji-roles.py [DEST]     (default: build/t131/fonts of this checkout,
#                                                      where Noto-3D-128.ttf is)
#
# It prints the two variables to give the canvas (or build/preview.env).
import importlib.util
import pathlib
import struct
import sys

HERE = pathlib.Path(__file__).resolve().parent
KIT = HERE.parents[2]
FILES = KIT / "fonts" / "files"
MAC = "emoji-mac-size.ttf"


def named(font, family, weight=None):
    """The font's bytes with a new `name` table at the end that names `family` (Windows, English)."""
    font = bytearray(font)
    tables = struct.unpack_from(">H", font, 4)[0]
    at = {bytes(font[r:r + 4]): r for r in range(12, 12 + 16 * tables, 16)}
    if weight is not None:
        struct.pack_into(">H", font, struct.unpack_from(">I", font, at[b"OS/2"] + 8)[0] + 4, weight)
    record = at[b"name"]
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


def mac_size(dest):
    """The published font at the Mac's size for small text, made as emoji-build.py makes ours."""
    spec = importlib.util.spec_from_file_location("emoji_build", HERE / "emoji-build.py")
    build = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(build)
    build.STRIKES, build.EM = {41: (39, 1), 82: (78, 3)}, round(build.OLD_EM * 39 / 41)
    build.one_em = lambda header, metrics, old: None  # The published advance is 1.31 of this em.
    sys.argv = [sys.argv[0], str(dest / "Noto-3D-128.ttf"), str(dest / MAC)]
    build.main()
    (dest / MAC).write_bytes(named((dest / MAC).read_bytes(), "Kit Dev Emoji 3D", weight=500))


def main():
    dest = pathlib.Path(sys.argv[1]).resolve() if len(sys.argv) > 1 else KIT.parent / "build" / "t131" / "fonts"
    letters = (FILES / "InterVariable.ttf").read_bytes()
    mac_size(dest)
    for role, file, label, files in (
        ("KIT_FONT_INTERFACE", "role-new-size.ttf", "3D", [FILES / "InterVariable.ttf", FILES / "InterVariable-Italic.ttf", dest / MAC]),
        ("KIT_FONT_CODE", "role-old-size.ttf", "3D old size", [FILES / "FiraCode-VF.ttf"]),
    ):
        (dest / file).write_bytes(named(letters, f'Inter Variable, "Apple Symbols", "Kit Dev Emoji {label}"'))
        print(f"{role}={':'.join(str(p) for p in [dest / file, *files])}")


main()
