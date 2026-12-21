#!/usr/bin/env python3
"""What the renderer asks fontconfig for a script it lacks, asked the same way (T251).

The renderer's font library (fontique 0.12, under rune-text at main's pin) asks fontconfig in
process, not through fc-match, and differently from it:

- the fallback for a script: a pattern holding only the script's sample characters as a charset
  (and the language when one is known; kit sets none, so Hebrew, Arabic, Thai and Devanagari are
  asked with none, and Han with zh-CN), then FcConfigSubstitute and FcFontMatch. FcDefaultSubstitute
  is not called, so no family, weight or language is added to the pattern. The answer is one family.
- the files of a family: FcFontSort on the family name alone, the same way, up to the first face
  of another family. The renderer keeps the first 16 files of a script's fallback.

The samples are fontique's own (src/script.rs): Hebrew's is its cantillation marks, Arabic's its
number signs, not letters. So a fontconfig rule keyed on a language does not reach these queries,
and fc-match answers another question.

    queries.py                 # every script below
    queries.py Hebr ja:Hani    # some; LANG:SCRIPT asks with a language

Needs python3 and libfontconfig; no session."""
import ctypes
import ctypes.util
import sys

# fontique 0.12.0, src/script.rs.
SAMPLES = {
    "Hebr": "\u0591\u0592\u0593\u0594\u0595\u0596\u0597\u0598\u0599\u059a\u059b\u059c\u059d\u059e\u059f\u05a0",
    "Arab": "\u0600\u0601\u0602\u0603\u0604\u0606\u0607\u0608\u0609\u060a\u060b\u060d\u060e\u060f\u0610\u0611",
    "Thai": "กขฃคฅฆงจฉชซฌญฎฏฐ",
    "Deva": "\u0900\u0901\u0902ःऄअआइईउऊऋऌऍऎए",
    "Hani": "今",
    "Hira": "ぁあぃいぅうぇえぉおかがきぎくぐ",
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


def fallback(script, lang):
    p = fc.FcPatternCreate()
    if lang:
        ls = fc.FcLangSetCreate()
        fc.FcLangSetAdd(ls, lang.encode())
        fc.FcPatternAddLangSet(p, b"lang", ls)
    cs = fc.FcCharSetCreate()
    for ch in SAMPLES[script]:
        fc.FcCharSetAddChar(cs, ord(ch))
    fc.FcPatternAddCharSet(p, b"charset", cs)
    fc.FcConfigSubstitute(CONFIG, p, 0)
    r = ctypes.c_int()
    m = fc.FcFontMatch(CONFIG, p, ctypes.byref(r))
    return get(m, "family") if m else None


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
    for q in sys.argv[1:] or DEFAULT:
        lang, _, script = q.rpartition(":")
        family = fallback(script, lang or None)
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
