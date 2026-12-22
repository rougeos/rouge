---
id: T371
title: Fonts: our apps draw each script in the system's preferred font (the renderer's fallback lookup goes around it)
status: done
owner: unassigned
area: kit
created: 2026-12-22
updated: 2026-12-22T10:02Z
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

- [x] The fonts probe (kit/tests/tools/font-probe) run at the new pin on the image's fonts with the image's defaults file: the table of script, face drawn, face intended
- [ ] Each script the image has a Noto face for is drawn in it by our apps, at the weight asked for where the family has it; the language of the text (the app's locale, D217) picks the Chinese, Japanese or Korean forms
- [x] The fix is in the renderer fork or in the framework's own font setup, with the probe as its check in the workflow; nothing in what a developer writes names a font library

## Log

- 2026-12-22T04:05Z From the OS coordinator, 2026-12-22: the image now has font preferences of its own (os/docs/fonts.md): the generic families each answer with a named family, text in Han script follows the language, and a family that is not in the image gets the sans-serif answer. To read before this task starts: what our renderer asks the system for when a glyph is missing from our own fonts, and whether its fallback now follows these preferences (the Japanese field on the image is the first place to look).
- 2026-12-22T04:58Z assigned: unassigned
- 2026-12-22T07:13Z started
- 2026-12-22T07:13Z Started on kit/t371-fonts from main. First step: the fonts probe at main's pin on the remote machine, with the image's fonts approximated by the box (Fedora's Noto packages) and the image's defaults file (os/files/fonts/52-rouge-fonts.conf). The image itself is not used; the lab machine is not touched.
- 2026-12-22T07:24Z The probe at main's pin (de03c1af) on the remote machine, with the image's defaults file and Noto unpacked into the box (Fedora's Noto, Noto CJK, Noto Color Emoji), every script against the face we intend:
  - Japanese, Chinese (Simplified, Traditional), Korean: in their Noto Sans CJK variant, at the weight asked (600 draws Bold, the nearest heavier, as CSS matches).
  - Emoji: Noto Color Emoji.
  - Arabic and Hebrew: DejaVu Sans, at every weight (500 too light, 600 Bold), though the renderer's own fontconfig query gets Noto Sans Arabic and Noto Sans Hebrew. Cause in the renderer's source: on Linux its symbol families list starts with DejaVu Sans, and that list is tried before a script's own fallback; DejaVu Sans covers Hebrew and Arabic.
  - Thai and Devanagari: in their Noto face, but in Bold at 400, 500 and 600. The renderer keeps only some of the family's files ('some cut') and the Regular is not among them.
  - fc-match with the same file gives Noto Sans Hebrew, Arabic, Thai and Devanagari for sans-serif.
- 2026-12-22T07:24Z checked: The fonts probe (kit/tests/tools/font-probe) run at the new pin on the image's fonts with the image's defaults file: the table of script, face drawn, face intended
- 2026-12-22T07:24Z unchecked: The fonts probe (kit/tests/tools/font-probe) run at the new pin on the image's fonts with the image's defaults file: the table of script, face drawn, face intended
- 2026-12-22T07:24Z Item 1 is not checked: the table above is on Fedora's Noto in the build box, not the image's own fonts. Running it on the image needs a booted TEST image (the Mac VM), which is the coordinator's call.
- 2026-12-22T07:25Z First reading by the framework agent, on the renderer's current pin with a common font set (not yet the image's own files):
  - Chinese, Japanese and Korean, and emoji, are drawn in the right faces at the weight asked.
  - Arabic and Hebrew are drawn in a general symbol font instead of their own face: the symbol fonts are tried before a script's own font, and one of them happens to cover both scripts.
  - Thai and Devanagari are drawn in the right face but always bold: only the first 16 files of a font family are loaded, and the regular weight is not among them.
  - Both causes are in the renderer's font code. The fix is two commits on our fork, each with a check seen to fail first; the coordinator ruled that it lands between gates, as any change of our own does (D67).
  - The image's own fonts are read next, from the published image's files in a container, without booting anything.
- 2026-12-22T07:35Z The probe at main's pin, on the image's own fonts and fontconfig files.
  - Read from ghcr.io/rougeos/rouge-dev:latest = sha256:6d055e58ca3b4495f4d15bedf3af7b846dadc113f55fa62fbac137b4b01e82c4 (arm64 manifest sha256:9d497b829899559680f868e61e537ac6db9f6d5453960638cfce8ddf146effe0). Only usr/share/fonts, usr/share/fontconfig and etc/fonts were kept, in a box on the remote machine. 52-rouge-fonts.conf is read, and no face from outside the image is seen.
  - Correct: Japanese, both Chinese and Korean in their Noto Sans CJK, and Emoji in Noto Color Emoji.
  - Wrong: Arabic and Hebrew in DejaVu Sans, Thai in FreeSerif, Devanagari in FreeSans.
  - fc-match sans-serif with each script's characters gives the Noto face every time.
  - The image differs from Fedora's Noto in two ways. It carries the GNU FreeFont faces (FreeSans, FreeSerif, FreeMono). And each Noto script family has 6 files, so the renderer's cap of 16 files is never reached on the image.
  - Cause, measured with the renderer's own question (its samples, FcConfigSubstitute, FcDefaultSubstitute, FcFontSort): the query for a script's fallback carries no family and no language. So fontconfig's rules for a language never fire, and the first face that covers the sample wins: DejaVu Sans for Hebrew and Arabic, FreeSerif for Thai, FreeSans for Devanagari.
  - Add either the script's language or the family sans-serif to that query and each of the four comes out as its Noto face.
  - On top of that, DejaVu Sans is in the symbol families, which come before a script's fallback. So Hebrew and Arabic need both changes.
  - The image has a Noto face for every script on the probe's page.
- 2026-12-22T07:36Z Second reading, on the image's own font files (read from the published image, by its digest): Chinese, Japanese, Korean and emoji are right; Arabic and Hebrew come out in a general symbol font, Thai and Devanagari in a general-purpose face, although the image has a proper face for each.
  - Cause, measured with the renderer's own query: its question for a script's fallback names no family and no language, so the first face that covers the characters wins. The earlier theory about 16 files per family does not apply to the image, and that patch is dropped.
  - Fix agreed with the coordinator: two small commits on our renderer fork (a script's own fallback before the symbol fonts; the fallback query asks for a generic family), and in the framework the app's language is passed to the text engine.
  - The image lacks no face: nothing is asked of the OS side.
  - Not covered yet: a person with an English interface who reads Japanese gets the default Han forms until the system has a list of preferred languages.
- 2026-12-22T07:55Z Measured with the renderer patched in a box on the remote machine, on the image's own fonts (rouge-dev sha256:6d055e58...). The patch: the fallback query asks for sans-serif.
  - Hebrew at 400, 500 and 600: Noto Sans Hebrew Regular, Medium and Bold (same pixels). Before: DejaVu Sans.
  - Arabic at 400, 500 and 600: Noto Sans Arabic Regular, Medium and Bold. Before: DejaVu Sans.
  - Thai at 400, 500 and 600: Noto Sans Thai Regular, Medium and Bold (same pixels). Before: FreeSerif.
  - Devanagari at 500 and 600: Noto Sans Devanagari Medium and Bold. Before: FreeSans.
  - Devanagari at 400: the probe cannot tell. Its reference picture draws each candidate face as the line's first font, and there Noto Sans Devanagari places the i-sign differently from the line drawn by fallback. Every face is about 0.13 off, and FreeSans comes out nearest. The drawn line has Noto's letterforms.
  - So the symbol-family patch is not needed on the image: with the query fixed, DejaVu Sans no longer comes first for Hebrew or Arabic.
  - The probe's query helper (queries.py) now asks the renderer's current question: its samples, sans-serif, FcDefaultSubstitute, FcFontSort. --no-family asks the old one.
- 2026-12-22T07:57Z Measured by the framework agent with the patch, on the image's own fonts (its messages, 2026-12-22T07:55Z and 07:57Z): one patch is enough. With the fallback query asking for a sans-serif family, Hebrew, Arabic, Thai and Devanagari are each drawn in their own Noto Sans face at every weight tried; before, in DejaVu Sans, FreeSerif and FreeSans.
  - The second patch (a script's fallback before the symbol families) is dropped: the agent's earlier reading was wrong, and nothing fails without it.
  - The probe's reference pictures are now drawn the real way, through fallback, so that a match is the same pixels.
  - Noted, no task: with a Devanagari face as the interface font itself, the i-sign is placed after its consonant instead of before. No app can reach that today (an element chooses only mono or italic, and the interface font is always Inter). It becomes a fault to fix the day an app or a setting can choose a family.
- 2026-12-22T08:10Z The probe on the image's fonts, before and after the sans-serif patch, the references now drawn by fallback. Image: rouge-dev sha256:decb18f361ae... (latest on 2026-12-22).
  - With the patch, every line of the page is same pixels in the face we intend (Japanese at 500 nearest, 0.006 against 0.118). That is 27 of 27 named, all four CJK, emoji, and:
  - Arabic: Noto Sans Arabic Regular, Medium, Bold at 400, 500, 600 (before: DejaVu Sans).
  - Hebrew: Noto Sans Hebrew Regular, Medium, Bold (before: DejaVu Sans).
  - Thai: Noto Sans Thai Regular, Medium, Bold (before: FreeSerif).
  - Devanagari: Noto Sans Devanagari Regular, Medium, Bold (before: FreeSans).
  - Drawn alone (--only ar,he,th,hi), the same, 12 of 12.
  - The symbol-family patch is dropped (coordinator, 2026-12-22): nothing on the image needs it.
  - The fonts are spread over 12 of the image's 103 layers (252 MB compressed). Pulling the whole image and keeping only the fonts took 81 to 84 s on the remote. What is kept packs to 112 MB with zstd.
  - Committed on kit/t371-fonts (df96ddfb, [skip ci]):
  - the part image-fonts (shard 3), with the workflow steps that carry the fonts as an artifact keyed by digest;
  - the patch file proposed/fallback-query-sans-serif.patch, with its note;
  - the language request (intl to the renderer to the text engine), with its tests.
- 2026-12-22T08:21Z The part image-fonts at the current pin (no patch), remote machine, df96ddfb, image sha256:decb18f361ae...:
  - It fails first, as it should: FAIL image-fonts.page.ar, .he (DejaVu Sans), .th (FreeSerif), .hi (FreeSans), and the same four in image-fonts.first. Every one is a same-pixels identification.
  - PASS: page.ja, zh-hans, zh-hant, ko, emoji.
  - The part takes 16 s once the fonts are there. Reading the image took 79 s, and the packed fonts are 120 MB.
  - The react test of the language request (language.test.mjs), intl's 50 tests and kit-core's protocol tests pass.
- 2026-12-22T08:22Z The one renderer patch (the script fallback asks for sans-serif) is on our fork as 32f51fd9, tag pin-2026-12-22e, pushed by the coordinator after reading it: one line in the fontconfig query, a comment and a changelog line.
  - The agent moves the pin on its branch, merges main and runs both architectures; the landing is on that run, with the image-fonts lines and the count of pictures that differ.
- 2026-12-22T08:25Z Pin moved on kit/t371-fonts to 32f51fd9 (tag pin-2026-12-22e, the sans-serif patch, pushed to the fork by the coordinator), with origin/main merged. Head 48e26867, pushed with [x86_64] for the full run on both architectures.
- 2026-12-22T09:16Z Run 51010311369 at 48e26867 (pin-2026-12-22e) passed on arm64 and x86_64.
  - image-fonts: 14 PASS on each architecture. ar, he, th and hi are drawn in Noto Sans Arabic, Hebrew, Thai and Devanagari at 400, 500 and 600; CJK and emoji also pass.
  - Pictures: 772 of 772 have the same pixels as main's run 51008686063 on both architectures.
  - Reading the image the first time took 90 s in behaviour-3 (arm64).
  - Then I merged origin/main again (T440: back-to-back, now in shard 3 beside image-fonts). The new head is 6d814a3e, pushed with [x86_64].
  - This merge also removes conflict markers that the previous merge had left in changes.md.
- 2026-12-22T09:57Z Landed on main as 385341ad, from run 51019928810 on 6d814a3e, read by the coordinator on both architectures.
  - Arabic, Hebrew, Thai and Devanagari are drawn in their Noto Sans face at 400, 500 and 600 (Regular, Medium, Bold), on a page and in a window's first frame; Japanese, Chinese (both), Korean and emoji pass.
  - The third shard: 567 PASS, no FAIL, nothing UNJUDGED, on arm64 and on x86_64. Pictures: 772 of 772 unchanged against main on arm64, as reported by the agent.
  - Still to answer before the task closes: where the probe's table at the new pin is kept, and whether a line judges the Han forms with a language set.
- 2026-12-22T09:58Z The probe's table at the new pin (pin-2026-12-22e).
  - Taken from behaviour-3 of run 51019928810 (head 6d814a3e, landed as main 385341ad), part image-fonts.
  - Fonts: rougeos/rouge-dev@sha256:decb18f361ae, with the image's own fontconfig files. Only the font folder and cache paths are rewritten to the unpacked root, and fc-list sees no file outside it.
  - The same table on arm64 and x86_64. Columns: script, then the face drawn at 400 / 500 / 600, then whether it is the intended face (each identified as same pixels unless noted).
  - Arabic: Noto Sans Arabic Regular / Medium / Bold; intended at every weight.
  - Hebrew: Noto Sans Hebrew Regular / Medium / Bold; intended.
  - Thai: Noto Sans Thai Regular / Medium / Bold; intended.
  - Devanagari: Noto Sans Devanagari Regular / Medium / Bold; intended.
  - Japanese, Simplified Chinese, Traditional Chinese, Korean: Noto Sans CJK Regular at 400 and 500; intended, and at 500 lighter than asked, because the image's CJK has no Medium. Japanese at 500 is nearest (0.006 against 0.118), not same pixels. The log line's length cap cuts the 600 column.
  - Emoji: Noto Color Emoji at every weight; intended.
  - The same four scripts drawn as the first font (first.*): the same faces.
  - At the old pin (de03c1af), on the remote machine: Arabic and Hebrew in DejaVu Sans, Thai in FreeSerif, Devanagari in FreeSans, at every weight.
  - Han with no language (REPORT image-fonts.han-forms): drawn in the forms of none of ja, zh-TW or ko.
  - Not checked yet: Han forms when a language is set.
- 2026-12-22T10:02Z checked: The fonts probe (kit/tests/tools/font-probe) run at the new pin on the image's fonts with the image's defaults file: the table of script, face drawn, face intended
- 2026-12-22T10:02Z checked: The fix is in the renderer fork or in the framework's own font setup, with the probe as its check in the workflow; nothing in what a developer writes names a font library
- 2026-12-22T10:02Z done

## Result

On the image, a script the interface font lacks is drawn in its Noto Sans face at the weight asked, on main as 385341ad.

Read by the coordinator in the landing run on both architectures: Arabic, Hebrew, Thai and Devanagari at Regular, Medium and Bold, on a page and in a window's first frame; Japanese, Chinese, Korean and emoji in their faces. 772 of 772 pictures unchanged on both architectures (the agent's count).

Not checked, and left unticked on purpose: that a language picks the Chinese, Japanese or Korean forms of Han characters. The language now reaches the text engine, but no line judges the forms with a language set, and no app can set one of these languages yet. That check is its own task (T466).
