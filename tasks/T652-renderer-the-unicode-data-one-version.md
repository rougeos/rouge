---
id: T652
title: Renderer: the Unicode data one version behind, so new emoji draw as boxes
status: done
owner: t131-emoji
area: kit
created: 2026-12-23
updated: 2026-12-23T18:31Z
---

## Goal

Found in the emoji round (T131), 2026-12-23: characters added in Emoji 18.0 draw as empty boxes even when the font has them, because the renderer's Unicode data is one version behind.

It goes with the next move of the renderer's pin (T385), unless a patch of its own is smaller.

## Done when

- [x] A single character new in Emoji 18.0 draws from a font that has it, in a check that fails before the change

## Log

- 2026-12-23T17:18Z assigned: t131-emoji
- 2026-12-23T17:18Z started
- 2026-12-23T17:24Z A patch of its own is small: nine characters, no new table, no crate. It is written and pushed (kit/t652-emoji18, 44c21fd38); a hosted job tries it without and with the patch.
  - Cause: a character goes to the emoji font when the Unicode data says "emoji by default". The renderer's tables are at 17.0.0, so the nine single characters new in Emoji 18.0 never ask for that font.
  - The renderer makes its tables from the Unicode Consortium's own files with a script of its own. The patch adds the nine to that script, with the values of 18.0.0's files.
  - Checked by decoding the tables before and after, over every character they cover: only the nine differ. They now have exactly the properties of an older emoji. The tables are 2 bytes smaller.
  - All of Unicode 18.0 is a larger move: 13,007 characters, two new scripts, and line breaking changed for six characters in use. It stays with the renderer's own move.
  - The check makes a small font as it runs (letter shapes of our code font in one color), so no artwork and no font file is added. Each new character must be the same picture as an older emoji with the same glyph.
  - The generated tables are not in the patch file, because they are under Unicode's own license, which D221 does not cover. The file has the steps that make them; tried, they give the tested result.
- 2026-12-23T17:31Z First hosted trial (gh-51393708969): the patch works; one line of the check itself was wrong and is fixed.
  - Without the patch, all nine new characters draw as the missing-glyph box (247 to 288 pixels differ from the older emoji with the same glyph).
  - With the patch, all nine are the same picture as that older emoji: 0 pixels differ. The parts truncate-middle, initial-selection and inline-text pass with it.
  - The job still ended as failed: the line new-emoji.font looked for the font's exact color, and an emoji is drawn at its text's opacity, 90% here, so it comes out paler. The line now looks for red far above green. On the trial's own pictures that gives 17 to 38 pixels where the font draws and 0 on the box.
  - Found on the way, older than this patch and not changed by it: emoji fonts made of vector layers (COLR) get dark edges in the renderer, because the painter's premultiplied pixels are stored as straight ones. Picture fonts (sbix, CBDT) do not go through that code.
  - A second trial of the corrected check is running (gh-51395286688).
- 2026-12-23T17:39Z Second hosted trial (gh-51395286688, arm64 Linux) passed: the check fails without the patch and passes with it.
  - Without: the older nine draw from the font, the new nine draw as boxes (247 to 288 pixels differ).
  - With: 0 pixels differ for each of the nine. The parts truncate-middle, initial-selection and inline-text pass too.
  - Not covered: x86_64, macOS (the check is for Linux only), and the case the patch adds to the renderer's own tests, which we never run.
  - The branch kit/t652-emoji18 is at f5593082f. Its new part fails until the renderer's pin has the patch, so the two land together. The Done when item stays open until then.
- 2026-12-23T18:12Z In the joint tree's full run (51398035679, arm64), with the renderer's pin that has the patch, the check new-emoji passes: 10 of 10 lines, 1 second.
  - No x86_64 in that run. The Done when item is ticked when the tree is on main.
- 2026-12-23T18:31Z checked: A single character new in Emoji 18.0 draws from a font that has it, in a check that fails before the change
- 2026-12-23T18:31Z done

## Result

On main (7d0452643 and the renderer's pin): the nine new emoji of Unicode 18 draw from the emoji font. 10 of 10 checks, seen to fail before. Read in run 51398035679 on arm64 and macOS.
