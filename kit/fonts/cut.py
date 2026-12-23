#!/usr/bin/env python3
"""Cuts Rouge System's Thai and Korean files from their projects' own releases (D232, T251).

Rouge System is an order of fonts: Inter, then a font for Thai, then one for Korean, then Noto.
Each of the two in the middle keeps only the characters it is there for, and has a name of ours:

- Thai: the characters Inter lacks.
- Korean: Hangul alone (syllables, jamo, compatibility jamo). Its kana, full-width forms and
  Chinese and Japanese punctuation go too, so that a Japanese sentence stays in one font.

Outlines, weights (the variable axis), layout rules among the kept characters and line metrics
are the source's. Every name record is ours but the copyright notice, the designers and the
license, which are the source's. The same source and the same fonttools give the same bytes: the
file keeps the source's dates.

    cut.py CUT SOURCE.ttf OUT.ttf      makes one file (CUT: korean, thai-looped, thai-loopless)
    cut.py check CUT SOURCE.ttf OUT.ttf   says how a made file differs from its source, and exits
                                       with 1 if a kept character's outline, width or variation
                                       changed, a character is too many or too few, a line metric
                                       moved, or a name of the source's is left

It needs python3 and fonttools (the version is FONTTOOLS below; README.md says how to run it)."""
import hashlib
import sys
from pathlib import Path

import fontTools
from fontTools import subset
from fontTools.ttLib import TTFont

FONTTOOLS = "4.69.1"
INTER = Path(__file__).resolve().parent / "files/InterVariable.ttf"

HANGUL = [(0x1100, 0x11FF), (0x3130, 0x318F), (0xA960, 0xA97F), (0xAC00, 0xD7A3), (0xD7B0, 0xD7FF)]

# Each cut: the family's name, the release file's SHA-256, what is kept (None: what Inter lacks),
# and what its project calls it, which may stand nowhere but in the copyright notice (Pretendard's
# license reserves the name).
CUTS = {
    "korean": {
        "family": "Rouge System Korean",
        "source": "3090ccde0442bb347aa7685d9ba8b17436a60682df6e8f92a9a670de14056e22",
        "keep": HANGUL,
        "theirs": ["Pretendard", "프리텐다드"],
        "about": "Hangul only, cut from the font by Kil Hyung-jin that the license text beside it names.",
        # The source's own record credits its other scripts too, and says its name.
        "designer": "Hangeul glyphs from Noto Sans CJK (Source Han Sans) by Jang Soo-young and Kang Joo-yeon, "
        "Sandoll Communications; combined and redesigned by Kil Hyung-jin.",
    },
    "thai-looped": {
        "family": "Rouge System Thai",
        "source": "ed9a827d151d35bdcecfe70f06d7c72ced3f606496374124bbff18c9cef77911",
        "keep": None,
        "theirs": ["Inter Thai", "InterThai"],
        "about": "The characters Inter lacks, cut from the font the copyright notice names.",
    },
    "thai-loopless": {
        "family": "Rouge System Thai Loopless",
        "source": "669cdbeb5db4f92e2dafb728ade012ac1992da1461ad611d98832ddbf404c063",
        "keep": None,
        "theirs": ["Inter Thai", "InterThai"],
        "about": "The characters Inter lacks, cut from the font the copyright notice names.",
    },
}

# Name records (the OpenType name table): those kept from the source, in English.
COPYRIGHT, FAMILY, STYLE, UNIQUE, FULL, VERSION, POSTSCRIPT = range(7)
DESIGNER, DESCRIPTION, LICENSE, LICENSE_URL, VARIATIONS_PREFIX = 9, 10, 13, 14, 25
KEPT_NAMES = {COPYRIGHT, STYLE, VERSION, DESIGNER, LICENSE, LICENSE_URL}
WINDOWS_ENGLISH = (3, 1, 0x409)
LINE_METRICS = {
    "hhea": ["ascent", "descent", "lineGap"],
    "OS/2": ["sTypoAscender", "sTypoDescender", "sTypoLineGap", "usWinAscent", "usWinDescent", "sxHeight", "sCapHeight"],
    "head": ["unitsPerEm"],
}


def characters(font, keep):
    """The characters of `font` that a cut keeps."""
    has = set(font.getBestCmap())
    if keep is None:
        return has - set(TTFont(INTER, lazy=True).getBestCmap())
    return {c for c in has if any(lo <= c <= hi for lo, hi in keep)}


def rename(font, cut):
    """Our names in the name table, in English alone. What the axes and the named weights are called
    (256 and above) stays, but for the weights' PostScript names, which begin with the family's."""
    table, family = font["name"], cut["family"]
    postscript = family.replace(" ", "")
    version = table.getDebugName(VERSION)
    table.names = [
        n for n in table.names
        if (n.platformID, n.platEncID, n.langID) == WINDOWS_ENGLISH and (n.nameID in KEPT_NAMES or n.nameID >= 256)
    ]
    ours = {
        FAMILY: family,
        STYLE: "Regular",
        UNIQUE: f"{version};{postscript}",
        FULL: family,
        POSTSCRIPT: f"{postscript}-Regular",
        DESCRIPTION: cut["about"],
        VARIATIONS_PREFIX: postscript,
    }
    if "designer" in cut:
        ours[DESIGNER] = cut["designer"]
    for weight in font["fvar"].instances:
        if weight.postscriptNameID != 0xFFFF:
            ours[weight.postscriptNameID] = f"{postscript}-{table.getDebugName(weight.subfamilyNameID).replace(' ', '')}"
    for name_id, text in ours.items():
        table.setName(text, name_id, *WINDOWS_ENGLISH)


def make(cut, source, out):
    if fontTools.version != FONTTOOLS:
        sys.exit(f"cut.py: this is fonttools {fontTools.version}; the files are made with {FONTTOOLS}")
    digest = hashlib.sha256(Path(source).read_bytes()).hexdigest()
    if digest != cut["source"]:
        sys.exit(f"cut.py: {source} is not the release file recorded here (SHA-256 {digest})")
    font = TTFont(source, recalcTimestamp=False)
    options = subset.Options(layout_features=["*"], name_IDs=["*"], name_languages=["*"], notdef_outline=True, glyph_names=False)
    cutter = subset.Subsetter(options)
    cutter.populate(unicodes=characters(font, cut["keep"]))
    cutter.subset(font)
    rename(font, cut)
    font.save(out, reorderTables=True)
    print(f"{hashlib.sha256(Path(out).read_bytes()).hexdigest()}  {out}  {Path(out).stat().st_size:,} B")


def glyph(font, char):
    """What draws `char`: its outline with components drawn out, its width, and how both vary."""
    name = font.getBestCmap()[char]
    points, ends, flags = font["glyf"][name].getCoordinates(font["glyf"])
    parts = [name] + [c.glyphName for c in getattr(font["glyf"][name], "components", [])]
    varies = [[(sorted(v.axes.items()), v.coordinates) for v in font["gvar"].variations.get(p, [])] for p in parts]
    return list(points), list(ends), list(flags), font["hmtx"][name], varies


def check(cut, source, out):
    was, now = TTFont(source), TTFont(out)
    faults = []
    want, have = characters(was, cut["keep"]), set(now.getBestCmap())
    if want != have:
        faults.append(f"{len(want - have)} characters missing, {len(have - want)} too many")
    changed = [c for c in sorted(want & have) if glyph(was, c) != glyph(now, c)]
    if changed:
        faults.append(f"{len(changed)} characters drawn otherwise, first U+{changed[0]:04X}")
    for table, fields in LINE_METRICS.items():
        for field in fields:
            a, b = getattr(was[table], field), getattr(now[table], field)
            if a != b:
                faults.append(f"{table}.{field} was {a}, is {b}")
    axes = [[(a.axisTag, a.minValue, a.defaultValue, a.maxValue) for a in f["fvar"].axes] for f in (was, now)]
    if axes[0] != axes[1]:
        faults.append(f"axes were {axes[0]}, are {axes[1]}")
    for record in now["name"].names:
        if record.nameID != COPYRIGHT and any(t.lower() in record.toUnicode().lower() for t in cut["theirs"]):
            faults.append(f"name {record.nameID} is not ours: {record.toUnicode()}")
    print(f"{len(have)} characters, {len(now.getGlyphOrder())} glyphs (of {len(was.getGlyphOrder())}); axes {axes[1]}; tables {' '.join(now.keys())}")
    for record in now["name"].names:
        print(f"  name {record.nameID}: {record.toUnicode()[:100]}")
    for fault in faults:
        print(f"FAULT {fault}")
    return 1 if faults else 0


if __name__ == "__main__":
    args = sys.argv[1:]
    checking = args[:1] == ["check"]
    args = args[1:] if checking else args
    if len(args) != 3 or args[0] not in CUTS:
        sys.exit(__doc__)
    cut_, source_, out_ = CUTS[args[0]], args[1], args[2]
    sys.exit(check(cut_, source_, out_) if checking else make(cut_, source_, out_))
