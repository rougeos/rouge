---
id: T958
title: Text: a word longer than its line breaks with a hyphen where its language says
status: in-progress
owner: t251-fonts
area: kit
created: 2026-12-23
updated: 2026-12-28T02:39Z
blocked: The page is written. Whether we take hyphenation patterns, which stand under other licenses, is asked when a German text first needs one.
---

## Goal

A word that is longer than its line is cut between two letters today, wherever the line ends, with no hyphen.

In a pane 220 points wide, the German title "Keine Wiederherstellungspunkte" is drawn as "Wiederherstellungspun" and, on the next line, "kte". It should read "Wiederherstellungs-" and "punkte".

It was seen in the pictures of the empty state (T951, iteration 1). It is not that control's: any text that wraps in a narrow place does the same, and languages with long compounds meet it most.

Reading the renderer's source at our pin, no hyphenation was found, and none for a soft hyphen written in the text either.

Where a word may be cut depends on its language, so this asks for a dictionary of each. A dictionary is data with a license of its own.

The first step is a page on what exists, with no code: which dictionaries there are, for which languages, under which licenses and of what size, and whether soft hyphens placed by a translator would be enough to begin with.

## Done when

- [x] A page says which hyphenation dictionaries exist, for which languages, with their licenses and sizes, and what each way would cost.
- [ ] A decision on whether we take one, and for which languages.

## Log

- 2026-12-23T19:07Z started: The first page only, on kit/t958-hyphens, from kit/base-d3. Names, sizes and licenses from their own pages; no pattern file is downloaded.
- 2026-12-23T19:32Z The page is written: kit/docs/proposals/hyphens.md on kit/t958-hyphens, ea49536b6.
  - A correction to the goal: a soft hyphen in the text already chooses where the word breaks; only the hyphen is not drawn (pictures of hosted job gh-51416989967, arm64).
  - Found beside it: the first text with a soft hyphen makes an app open 84 of the test runner's 164 font files, against none without it.
  - Smallest first step, with no data: draw the hyphen, count its width, and search no font for the mark. It does not help buttons, which keep one line.
  - If patterns are taken later: hypher (MIT or Apache-2.0, 48 languages, 1.1 MiB in all), with a license for each language.
  - Still open: the decision on patterns and languages, which follows Q153.
- 2026-12-23T19:32Z checked: A page says which hyphenation dictionaries exist, for which languages, with their licenses and sizes, and what each way would cost.
- 2026-12-23T19:35Z The coordinator's word (#7900): yes to the first step, as a proposed patch against the renderer's present pin (ebdc7cf0), for the pin after tree D's. The hyphen is drawn and counted in the width, no font is searched for the mark, selection, caret and copy stay as before, and a screen reader hears the word whole. No patterns until a second language; a button's label stays on one line. Started.
- 2026-12-23T19:50Z The renderer's change is written against ebdc7cf0 and building in a hosted job (gh-51423359043), with a new behaviour part, soft-hyphens.
  - A line that ends at a mark draws the hyphen of its own font, and the hyphen has its room in the line.
  - No font is looked up for the mark, and a screen reader is given the word without it.
- 2026-12-23T20:07Z The change compiles and works on arm64 (gh-51423359043): the marked words are drawn as they must be, pixel for pixel, set to the start, the center and the end.
  - With no room for the hyphen the word is cut without one. Copied text keeps its marks, the accessible name has none, and no font file is opened (84 before).
  - Two of the 13 checks failed on lines I had written down wrong, not on the renderer: corrected.
  - Added: a change of width, and a text cut at its third line. The caret's checks and x86_64 have not run yet; they are in the next job.
- 2026-12-23T20:29Z x86_64 (gh-51426872348): the new check passes with the change but for one case, and the caret, truncation, inline text, field, word break, emoji and fallback font parts pass whole.
  - The one case, a text cut at its third line, is drawn right; the line I compared it with wrapped. Corrected.
  - Selectable text that is not a field shows no highlight in the headless session, with and without the change (known, T181), so the selection over a hyphen is now compared in a text area.
  - The corrected check runs next on arm64.
- 2026-12-23T20:48Z arm64 (gh-51431014622): all 20 cases of the new check pass with the change, and 15 of them fail without it. The caret, truncation, inline text, field, word break, emoji and fallback font parts pass whole.
  - In a text area the highlight covers the drawn hyphen as it covers a written one.
  - Merged with the joint tree abc5c8ab6, and the patch written against its pin d81113d7: the same lines, moved by one. The repeat on x86_64 runs on that merged head.
- 2026-12-23T21:12Z x86_64 on the merged head with pin d81113d7 (gh-51434695744): all 20 cases pass with the change, 15 fail without it, and the other text parts pass whole.
  - The branch is ready at c789cd12c, with the patch kit/patches/rune/proposed/soft-hyphen-drawn.patch. It lands with the pin that carries the patch: its check fails without it.
  - Not run with the change: macOS, a screen reader, the parts description, assistive and lock-screen, and arm64 on the new pin.
- 2026-12-23T21:19Z The coordinator read the patch whole and took it: it is in the joint tree kit/joint-e0 at 18a04cf11, with the renderer's next pin 923ba6f9.
  - When the full run of that tree is named, I read this task's lines in it: soft-hyphens, and description, assistive and lock-screen.
- 2026-12-23T21:33Z The joint tree's full run with this change is going (51443097444 on kit/joint-e1, 0658efee2: arm64, x86_64 and macOS). When it ends I read soft-hyphens, description, assistive and lock-screen in it; until about 22:35Z, then one question to the coordinator.
- 2026-12-23T22:42Z Read in the joint tree's full run (51443097444 on 0658efee2, green on arm64, x86_64 and macOS), on both architectures: soft-hyphens 20 of 20, assistive 5 of 5, description 7 of 7, and every line of lock-screen. None failed and none was left unjudged.
  - macOS: the job passes, but it has no check of hyphens, so the hyphen was not looked at there.
  - Nothing is open in the first step. Patterns wait for a second language.
- 2026-12-23T22:44Z On main in 4d3f412be: a line that ends at a soft hyphen draws it. Left: whether we take patterns, and for which languages (the owner's, with a second language).
- 2026-12-25T07:02Z blocked: Nobody is working on this now. The first step (the hyphen at a soft hyphen) is on main in 4d3f412be. What is left is the decision on hyphenation patterns, which waits for a second language: the coordinator closes this task or keeps it until then.
- 2026-12-27T21:44Z unblocked
- 2026-12-27T21:44Z The second language is decided (D262). The patterns are data under other licenses, which is the owner's call. It is asked when a German text needs it; until then lines break at soft hyphens and spaces.
- 2026-12-28T02:39Z blocked: The page is written. Whether we take hyphenation patterns, which stand under other licenses, is asked when a German text first needs one.
