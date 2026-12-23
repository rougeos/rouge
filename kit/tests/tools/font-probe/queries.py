#!/usr/bin/env python3
"""What the renderer asks fontconfig for a script it lacks, asked the same way (T251, T371).

The renderer (rune-text-fonts, system_fonts/fontconfig_ffi.rs, `fallback_family_files`, at
the pin and with our patch `fallback-query-sans-serif`) asks fontconfig in process, not through
fc-match:

- the fallback for a script: a pattern holding the family `sans-serif` (our patch; before it, no
  family at all), the script's sample characters as a charset (system_fonts/fontconfig_ffi/
  samples.rs), and the text's language only when it is one written in that script
  (rune-text-types, locale.rs, `canonical_locale`: an interface in English adds none), then
  FcConfigSubstitute, FcDefaultSubstitute and FcFontSort. The
  first family that covers the whole sample is the answer. (The renderer also prefers, among
  equal coverage, a face with the script's OpenType layout; this does not.)
- the files of a family: FcFontSort on the family name alone, the same way, up to the first face
  of another family. The renderer keeps the first 16 files of a script's fallback.

Without a family, the system's preferences for sans-serif and its rules keyed on a language never
apply, and the first face that covers the sample wins: on the image, DejaVu Sans for Hebrew and
Arabic, FreeSerif for Thai and FreeSans for Devanagari (`--no-family` asks that way).

    queries.py                 # every script below
    queries.py Hebr ja:Hani    # some; LANG:SCRIPT asks with a language
    queries.py --no-family     # as the renderer asked before the patch

Needs python3 and libfontconfig; no session."""
import ctypes
import ctypes.util
import sys

# The renderer's own samples (rune-text-fonts, system_fonts/fontconfig_ffi/samples.rs).
SAMPLES = {
    "Hebr": "אבגדהוזחטיכלמנסעפצקרשת",
    "Arab": "ابتثجحخدذرزسشصضطظعغفقكلمنهوي",
    "Thai": "กขฃคฅฆงจ",
    "Deva": "\u0900\u0901\u0902ःऄअआइ",
    "Hani": "今",
    "Hira": "ぁあぃいぅうぇえ",
    "Hang": "가",
}
# What the renderer asks for each line of the probe (the CJK route passes the text's language).
DEFAULT = ["Hebr", "Arab", "Thai", "Deva", "ja:Hira", "ja:Hani", "zh-CN:Hani", "zh-TW:Hani", "zh-HK:Hani", "ko:Hang", "Hani"]
FILES_KEPT = 16

fc = ctypes.CDLL(ctypes.util.find_library("fontconfig") or "libfontconfig.so.1")
P = ctypes.c_void_p
for name, res, args in [
    ("FcInitLoadConfigAndFonts", P, []), ("FcPatternCreate", P, []), ("FcCharSetCreate", P, []),
    ("FcLangSetCreate", P, []), ("FcCharSetAddChar", ctypes.c_int, [P, ctypes.c_uint32]),
    ("FcLangSetAdd", ctypes.c_int, [P, ctypes.c_char_p]), ("FcPatternAddCharSet", ctypes.c_int, [P, ctypes.c_char_p, P]),
    ("FcPatternAddLangSet", ctypes.c_int, [P, ctypes.c_char_p, P]), ("FcPatternAddString", ctypes.c_int, [P, ctypes.c_char_p, ctypes.c_char_p]),
    ("FcConfigSubstitute", ctypes.c_int, [P, P, ctypes.c_int]), ("FcFontMatch", P, [P, P, ctypes.POINTER(ctypes.c_int)]),
    ("FcFontSort", P, [P, P, ctypes.c_int, P, ctypes.POINTER(ctypes.c_int)]), ("FcFontRenderPrepare", P, [P, P, P]),
    ("FcPatternGetString", ctypes.c_int, [P, ctypes.c_char_p, ctypes.c_int, ctypes.POINTER(ctypes.c_char_p)]),
    ("FcPatternGetInteger", ctypes.c_int, [P, ctypes.c_char_p, ctypes.c_int, ctypes.POINTER(ctypes.c_int)]),
    ("FcPatternGetCharSet", ctypes.c_int, [P, ctypes.c_char_p, ctypes.c_int, ctypes.POINTER(P)]),
    ("FcCharSetHasChar", ctypes.c_int, [P, ctypes.c_uint32]), ("FcDefaultSubstitute", None, [P]),
]:
    f = getattr(fc, name)
    f.restype, f.argtypes = res, args


class FcFontSet(ctypes.Structure):
    _fields_ = [("nfont", ctypes.c_int), ("sfont", ctypes.c_int), ("fonts", ctypes.POINTER(P))]


CONFIG = fc.FcInitLoadConfigAndFonts()


def get(pattern, key, kind=str):
    if kind is str:
        s = ctypes.c_char_p()
        return s.value.decode() if fc.FcPatternGetString(pattern, key.encode(), 0, ctypes.byref(s)) == 0 else None
    i = ctypes.c_int()
    return i.value if fc.FcPatternGetInteger(pattern, key.encode(), 0, ctypes.byref(i)) == 0 else None


def covered(pattern, text):
    cs = P()
    if fc.FcPatternGetCharSet(pattern, b"charset", 0, ctypes.byref(cs)) != 0:
        return 0
    return sum(1 for ch in text if fc.FcCharSetHasChar(cs, ord(ch)))


def fallback(script, lang, family="sans-serif"):
    p = fc.FcPatternCreate()
    if family:
        fc.FcPatternAddString(p, b"family", family.encode())
    if lang:
        ls = fc.FcLangSetCreate()
        fc.FcLangSetAdd(ls, lang.encode())
        fc.FcPatternAddLangSet(p, b"lang", ls)
    cs = fc.FcCharSetCreate()
    sample = SAMPLES[script]
    for ch in sample:
        fc.FcCharSetAddChar(cs, ord(ch))
    fc.FcPatternAddCharSet(p, b"charset", cs)
    fc.FcConfigSubstitute(CONFIG, p, 0)
    fc.FcDefaultSubstitute(p)
    r = ctypes.c_int()
    fs = ctypes.cast(fc.FcFontSort(CONFIG, p, 0, None, ctypes.byref(r)), ctypes.POINTER(FcFontSet)).contents
    # The first family that covers the most of the sample, in fontconfig's order.
    best, best_n = None, -1
    for i in range(fs.nfont):
        n = covered(fs.fonts[i], sample)
        if n > best_n:
            best, best_n = get(fs.fonts[i], "family"), n
        if n == len(sample):
            break
    return best


def family_files(name):
    p = fc.FcPatternCreate()
    fc.FcPatternAddString(p, b"family", name.encode())
    fc.FcConfigSubstitute(CONFIG, p, 0)
    r = ctypes.c_int()
    fs = ctypes.cast(fc.FcFontSort(CONFIG, p, 0, None, ctypes.byref(r)), ctypes.POINTER(FcFontSet)).contents
    out = []
    for i in range(fs.nfont):
        f = fc.FcFontRenderPrepare(CONFIG, p, fs.fonts[i])
        if get(f, "family") != name:
            break
        out.append((get(f, "file").rsplit("/", 1)[-1], get(f, "style"), get(f, "weight", int), get(f, "width", int)))
    return out


def main():
    args = sys.argv[1:]
    generic = None if "--no-family" in args else "sans-serif"
    for q in [a for a in args if a != "--no-family"] or DEFAULT:
        lang, _, script = q.rpartition(":")
        family = fallback(script, lang or None, generic)
        if not family:
            print(f"{q}: no answer")
            continue
        files = family_files(family)
        kept = files[:FILES_KEPT]
        normal = [f"{s} ({w})" for _, s, w, wd in kept if wd in (None, 100)]
        cut = [f"{s} ({w})" for _, s, w, wd in files[FILES_KEPT:] if wd in (None, 100)]
        print(f"{q}: {family}; {len(files)} files, the first {len(kept)} kept; normal width kept: {', '.join(normal) or 'none'}"
              + (f"; normal width cut: {', '.join(cut)}" if cut else ""))


if __name__ == "__main__":
    main()
