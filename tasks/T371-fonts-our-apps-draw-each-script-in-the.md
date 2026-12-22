---
id: T371
title: Fonts: our apps draw each script in the system's preferred font (the renderer's fallback lookup goes around it)
status: in-progress
owner: unassigned
area: kit
created: 2026-12-22
updated: 2026-12-22T07:13Z
---

## Goal

Found by the fonts probe on our image (T251, 2026-12-21): what our apps draw a script in does not follow the system's font configuration.

At main's renderer pin, text in a script the interface font lacks is drawn in whatever the renderer's own lookup returns:

- Arabic and Hebrew in DejaVu Sans, Thai in FreeSerif (a serif face), Devanagari in FreeSans, where the image has Noto for each.
- The lookup asks the font library with a few sample characters of the script and no language (for Hebrew, cantillation marks; for Arabic, number signs), so the system's preferences never apply.
- A built-in list of symbol fonts is tried before a script's own font.
- Only the first 16 files of a family are loaded, which on a system with many weights drops the regular one (the bold Hebrew seen on the build machine).

A font defaults file for the image (T251, part 2) fixes what other toolkits pick, and changes nothing for our apps until this is fixed.

The renderer update at its gate (T042) changes part of this: it samples letters and sets a default language, and still draws Hebrew and Arabic in DejaVu Sans. So this task starts after that update lands, from the probe's result at the new pin.

## Done when

- [ ] The fonts probe (kit/tests/tools/font-probe) run at the new pin on the image's fonts with the image's defaults file: the table of script, face drawn, face intended
- [ ] Each script the image has a Noto face for is drawn in it by our apps, at the weight asked for where the family has it; the language of the text (the app's locale, D217) picks the Chinese, Japanese or Korean forms
- [ ] The fix is in the renderer fork or in the framework's own font setup, with the probe as its check in the workflow; nothing in what a developer writes names a font library

## Log

- 2026-12-22T04:05Z From the OS coordinator, 2026-12-22: the image now has font preferences of its own (os/docs/fonts.md): the generic families each answer with a named family, text in Han script follows the language, and a family that is not in the image gets the sans-serif answer. To read before this task starts: what our renderer asks the system for when a glyph is missing from our own fonts, and whether its fallback now follows these preferences (the Japanese field on the image is the first place to look).
- 2026-12-22T04:58Z assigned: unassigned
- 2026-12-22T07:13Z started
- 2026-12-22T07:13Z Started on kit/t371-fonts from main. First step: the fonts probe at main's pin on the remote machine, with the image's fonts approximated by the box (Fedora's Noto packages) and the image's defaults file (os/files/fonts/52-rouge-fonts.conf). The image itself is not used; the lab machine is not touched.
