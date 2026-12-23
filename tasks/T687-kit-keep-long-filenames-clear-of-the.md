---
id: T687
title: Kit — Keep long filenames clear of the next button in a wrapping text row
status: done
owner: t317-spell
area: kit
created: 2026-12-23
updated: 2026-12-23T09:48Z
parent: T644
---

## Goal

At the 680 × 360 pt Files minimum size, a long filename draws over Dismiss in the Open With error row. The button must stay legible and usable.

Place a flexible column of text with zero minimum width between an icon and a fixed Dismiss button in a row. Use a sentence containing a 240-character name with no spaces, such as “Lighthouse_” repeated 21 times followed by “Dawn.jpg”. A name with spaces wraps normally.

T644 needs a supported way to show a long unbroken name within the available width. The normal single-line title can use ellipsis. Wrapping text in dialogs and explanations still needs a shared answer.

## Done when

- [x] Give Files the supported way to wrap or constrain a long unbroken name in multiline text without editing the original string. Check the neighboring control stays clear.
- [x] Cover the short, spaced and unbroken cases. Include a name with combined characters and keep the full value available for accessibility.

## Log

- 2026-12-23T08:05Z assigned: t317-spell
- 2026-12-23T08:05Z started
- 2026-12-23T08:07Z Read from the Files samples, before any change: the row's layout is right and the text is wrong.
  - The text's box is 332.3 pt wide and ends at 604.3; the button starts at 616.3. The column shrinks as asked, and the lines before the name wrap at that width.
  - The name has no place to break, so its line runs past its own box, over the button.
  - Next: what the renderer offers for a word longer than its line, then the entry that reproduces it. Branch kit/t687-long-words, from main at 4d147b69.
- 2026-12-23T08:11Z Reproduced off screen with main's module (no compile here), and the cause found. The change is on kit/t687-long-words, not built yet.
  - The entry 'Text: long names' (Components, Text) shows the row with a short name, one with spaces, one with nowhere to break and one with accents as marks. The last two draw over the button.
  - The layout is right: the text's box is 320 pt and ends 12 pt before the button. The renderer breaks a line only where a break is allowed, and lets a longer word run on.
  - The renderer can break such a word between characters, and only when it does not fit a line by itself; our backend never asked for it. It asks now for every wrapping or clamped text, so no new prop.
  - One effect to measure: that option also lowers a wrapping text's minimum width from its longest word to about a character. A remote job draws every component, prototype and app entry both ways and compares pictures and boxes.
  - The check reads the entry's pictures (test/long-names.mjs), and fails on the module without the change: ink over and past the button, joined emoji running on.
- 2026-12-23T08:12Z The minimum-width effect, read from the sources: it reaches no text we have today, so the renderer's own option is enough and no change to it is proposed.
  - Elements here do not shrink unless a class asks for it. Of the 123 wrapping styles in kit and the apps, one also flexes (the radio group's label), and it has min-w-0 already.
  - Where it would show: an app's own row of two texts with 'shrink' and no min-w-0. A short label there could now be squeezed under its longest word. CSS's break-word keeps that floor; the renderer does not offer it.
  - Still to come: the build and the picture comparison. The remote job 20261223-081137-e5e2 was tenth in the line of the shared machine at the last look, so this waits on the machine, not on work of mine.
- 2026-12-23T08:32Z Built and compared on the shared Linux machine (run 20261223-081137-e5e2, at 37e873e5): the fix works, and nothing else on screen changes.
  - The check passes with the change: the unbroken name takes 7 lines, the one with accents 6, and no ink falls between the text and the button or after it. Without the change 18 of its checks fail.
  - No character is broken: accents as marks give the same lines as composed letters, and joined emoji with no place to break the same lines as those with one, at three widths.
  - Of 512 pictures (components, prototypes, Tasks, the menu bar, Files' entry, the examples; light and dark, at scale 2), 508 are the same bytes with and without the change. The other 4 are the two new entries.
  - Main is merged in. The entry and the check now also cover a name as a styled run and a text of two lines at most. A second job runs them at scale 1 and 2 and brings back the picture to look at.
- 2026-12-23T08:49Z checked: Give Files the supported way to wrap or constrain a long unbroken name in multiline text without editing the original string. Check the neighboring control stays clear.
- 2026-12-23T08:49Z checked: Cover the short, spaced and unbroken cases. Include a name with combined characters and keep the full value available for accessibility.
- 2026-12-23T08:49Z Ready for review: kit/t687-long-words at 375459f08, main merged in, merges cleanly.
  - Second remote job (20261223-083232-baeb, at 8b1b49ec) passed: the check gives 34 of 34 at scale 1 and at scale 2, the inline-text and alignment checks pass at both. After it, only a comment's line breaks changed.
  - I looked at the pictures, light and dark: names wrap clear of the button in all six rows, a styled run and a two-line text included, accents and family emoji whole.
  - Both 'Done when' items are ticked for the kit's entry, which has the row's shape at 448 pt.
  - Not verified: macOS with the change (no build there), Files' own page at 680 x 360, and the full workflow run, which is the coordinator's to start.
- 2026-12-23T08:54Z In the coordinator's joint tree (kit/joint-train-1223b at 49e70324d), whose full run on all three platforms started at 08:57Z. The coordinator reads it. I wait on that run and push nothing to the branch until then.
- 2026-12-23T09:48Z done

## Result

On main as eaf213bb2, from run 51291503298 (its tree, both architectures, 0 failures in these checks).
A text that wraps breaks a word longer than its line, between whole characters. Short, spaced and unbroken names, accents and joined emoji are checked, and a screen reader gets the whole string.
