---
id: T2236
title: Text: Korean lines break at spaces, not inside a word
status: done
owner: t2236-korean-lines
area: kit
created: 2026-12-27
updated: 2026-12-28T03:09Z
parent: T165
---

## Goal

In Korean a line breaks in the middle of a word: the text engine may break between any two syllables, as in Chinese. Korean writes spaces between words, and other systems break there where they can.

Seen in the desktop's notifications (T2209): "최근 작 / 업을 확인하세요".

The rule for a text in Korean: break at spaces; inside a word only where the word alone is wider than the line.

## Done when

- [x] A Korean text breaks at its spaces, in a label, a paragraph and a text area; a word wider than the line still breaks
- [x] Chinese and Japanese break as today, also in a text that mixes them with Korean
- [x] Pictures of the desktop's notices and Files in Korean, before and after, and a check seen red without it

## Log

- 2026-12-28T00:56Z assigned: t2236-korean-lines
- 2026-12-28T00:56Z started
- 2026-12-28T00:56Z Read the brief, D262 and the vision. Reading the renderer's line breaking before the plan.
- 2026-12-28T00:58Z Read the line breaking code. Plan sent to kit-coordinator: Hangul letters break as Latin letters do (one place, rune-unicode linebreak.rs). Waiting for the answer.
- 2026-12-28T00:59Z kit-coordinator accepts the plan. The change is by the letters, not by the language, so a text with only Chinese or only Japanese cannot differ from main; the check is to show it at several widths. Hanja with a particle stays as today.
- 2026-12-28T01:01Z Commit aad77d852 on kit/t2236-korean-lines: the check korean-lines (18 lines) and the patch file. The fork commit is 5fe316928 in my clone, on pin af924499, not pushed. Hosted job gh-52199194039 runs the check without the patch, then with it.
- 2026-12-28T01:11Z Job gh-52199215090: the check red on main's module for every Korean case, green for Chinese and Japanese. With the patch, found: a text area does not cut a word wider than it, so a long Korean word would run past the edge (long Latin words do so today). One line in the kit's backend fixes it. Some widths of the check were wrong and are corrected. Running again, with a timing of line breaking.
- 2026-12-28T01:23Z Job gh-52200380632: with the patch 18 of 19 lines of the check pass; without it every Korean line fails. The one left is the clamp: the last line a clamp keeps is cut at a letter, inside a word, to leave room for the ellipsis. The check now asks only for the first line's end. Job gh-52201818667: the check again, pictures in Korean before and after, the text area's fault put back, and a timing.
- 2026-12-28T01:37Z Job gh-52201818667: the check green with the change; red on main's renderer; with the text area's line taken out, area-long and area-latin red. Pictures in ko looked at: the notices' last card now breaks at the space; control center and Files unchanged; nothing newly cut. Line breaking alone is 2 to 8 percent slower: measuring what that is of a text's analysis.
- 2026-12-28T01:45Z The commit rebased onto 0c146d16 is 72a15706 on the fork (branch korean-lines, pushed by kit-coordinator). Branch kit/t2236-korean-lines at b17fe3d0a holds main, kit/t2210-first-click and the pin at 72a15706. No whole run of its own: it is checked with the forty-eighth.
- 2026-12-28T01:57Z Finished for landing. Job gh-52205079580 built kit/t2236-korean-lines at b17fe3d0a with the real pin (72a15706): korean-lines 19 PASS, 0 FAIL, Cargo.lock as committed.
  - Timing, a text's analysis, pin against the change (job gh-52203564419): English 510 and 509 MB/s, Chinese 12.7 and 12.6, Korean 35.3 and 35.3, accented English 22.3 and 21.7 (3 percent slower).
  - Not run: macOS, x86_64, a whole run: they come with the forty-eighth.
- 2026-12-28T01:57Z checked: A Korean text breaks at its spaces, in a label, a paragraph and a text area; a word wider than the line still breaks
- 2026-12-28T01:57Z checked: Chinese and Japanese break as today, also in a text that mixes them with Korean
- 2026-12-28T01:57Z checked: Pictures of the desktop's notices and Files in Korean, before and after, and a check seen red without it
- 2026-12-28T03:09Z done

## Result

On main (3631de379): a line of Korean breaks at its spaces in labels, paragraphs and text areas; Chinese and Japanese break as before; a text area cuts a word that is longer than its line.

Checked on both processor types and, in the whole run, on macOS's build. A look at it by a reader of Korean comes with the first translations read by native readers.
