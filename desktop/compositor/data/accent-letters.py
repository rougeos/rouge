#!/usr/bin/env python3
"""Writes accent-letters.json from Unicode CLDR (NOTICE).
accent-letters.py FOLDER_OF_CLDR_common/main > accent-letters.json"""
import json, re, sys, unicodedata
import xml.etree.ElementTree as ET

LANGUAGES = "af ca cs cy da de es et eu fi fr ga gl hr hu is it lt lv mt nl no pl pt ro sk sl sq sv tr".split()
# Letters that are no plain letter with a mark, and the key they are offered on.
ON = {"æ": "a", "œ": "o", "ø": "o", "ß": "s", "ł": "l", "đ": "d", "ð": "d", "þ": "t", "ħ": "h", "ı": "i"}
# What a letter offers when no language of the person's or of the layout's fills the menu. Our own pick from the
# letters above. Nothing on h, j, k or l: editors move by those, held.
COMMON = {"a": "àáâäæãåā", "c": "çćč", "e": "éèêëēėę", "i": "íìîïīį", "n": "ñń", "o": "óòôöœøõō", "s": "ßśš", "u": "úùûüū", "y": "ýÿ"}
# The language that a keyboard layout (XKB) is for, where one is.
LAYOUTS = {"us": "en", "gb": "en", "au": "en", "fr": "fr", "be": "fr", "ch": "de", "ca": "fr", "de": "de", "at": "de", "es": "es",
           "latam": "es", "it": "it", "pt": "pt", "br": "pt", "pl": "pl", "cz": "cs", "sk": "sk", "hu": "hu", "ro": "ro", "tr": "tr",
           "nl": "nl", "se": "sv", "dk": "da", "no": "no", "fi": "fi", "is": "is", "ee": "et", "lv": "lv", "lt": "lt", "hr": "hr",
           "si": "sl", "al": "sq", "mt": "mt", "ie": "ga", "za": "af"}


def key_of(c):
    if c in ON:
        return ON[c]
    n = unicodedata.normalize("NFD", c)
    return n[0] if len(c) == 1 and len(n) > 1 and "a" <= n[0] <= "z" else None


def main():
    languages = {}
    for language in LANGUAGES:
        root = ET.parse(f"{sys.argv[1]}/{language}.xml").getroot()
        text = next(e.text for e in root.iter("exemplarCharacters") if not e.get("type"))
        letters = {}
        for token in re.findall(r"\{[^}]*\}|\\u[0-9A-Fa-f]{4}|\\.|\S", text.strip()[1:-1]):
            if token.startswith("{"):
                continue
            c = chr(int(token[2:], 16)) if token.startswith("\\u") else token[-1]
            if key_of(c):
                letters.setdefault(key_of(c), []).append(c)
        languages[language] = dict(sorted(letters.items()))
    json.dump({
        "source": "Unicode CLDR release 48, common/main, the main exemplar characters of each language",
        "license": "Unicode-3.0 (NOTICE)",
        "rule": "For a held letter: what the person's languages have, in their order, then the layout's language, then "
                "common; no letter twice; the first nine. None: no menu, and the key repeats. A capital offers the "
                "capitals of the same (the capital of ß is ẞ).",
        "limit": 9,
        "layouts": LAYOUTS,
        "languages": languages,
        "common": {k: list(v) for k, v in COMMON.items()},
    }, sys.stdout, ensure_ascii=False, indent=1)
    print()


main()
