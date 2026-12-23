---
id: T687
title: Kit — Keep long filenames clear of the next button in a wrapping text row
status: in-progress
owner: t317-spell
area: kit
created: 2026-12-23
updated: 2026-12-23T08:05Z
parent: T644
---

## Goal

At the 680 × 360 pt Files minimum size, a long filename draws over Dismiss in the Open With error row. The button must stay legible and usable.

Place a flexible column of text with zero minimum width between an icon and a fixed Dismiss button in a row. Use a sentence containing a 240-character name with no spaces, such as “Lighthouse_” repeated 21 times followed by “Dawn.jpg”. A name with spaces wraps normally.

T644 needs a supported way to show a long unbroken name within the available width. The normal single-line title can use ellipsis. Wrapping text in dialogs and explanations still needs a shared answer.

## Done when

- [ ] Give Files the supported way to wrap or constrain a long unbroken name in multiline text without editing the original string. Check the neighboring control stays clear.
- [ ] Cover the short, spaced and unbroken cases. Include a name with combined characters and keep the full value available for accessibility.

## Log

- 2026-12-23T08:05Z assigned: t317-spell
- 2026-12-23T08:05Z started
