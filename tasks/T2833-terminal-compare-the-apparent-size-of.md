---
id: T2833
title: Terminal — Compare the apparent size of monospace and interface text
status: done
owner: Apps font comparison
area: apps
created: 2026-12-31
updated: 2026-12-31T00:58Z
parent: T507
---

## Goal

The owner, 2026-12-30, on T507

“11pt feels good. But it looks like we have a strong sizing difference between our serif font and our mono font. Could we maybe do something to scale the mono font so that it can be used on the same scale? Get a new agent on it with a new task.”

Find out which faces the preview actually draws. Compare text at equal point sizes and explain how to keep the preferred Terminal appearance while using the same size scale elsewhere. Share the evidence with Kit before changing any shared text settings.

## Done when

- [x] Measure the two faces with the same text at 11, 12 and 13 pt at 1× and 2×. Check the actual Terminal grid against other monospace text.
- [x] Show the closest match to the preferred 11 pt Terminal sample. Describe the effects of scaling on spacing, cursor alignment and other apps, and give Kit a recommendation with the evidence.

## Log

- 2026-12-31T00:50Z started: Comparing the same glyphs in the Terminal preview grid, Kit monospace and the interface at both display scales.
- 2026-12-31T00:51Z Round 7 loaded Inter 4.1 for Latin interface text and Fira Code 6.2 for both monospace paths. At equal size Fira Code’s lowercase x is 1.36% shorter by design.
  - Terminal fits the font to a whole-pixel advance measured using ten zeroes. Ordinary Kit text keeps its requested size. Measuring both in the same render.
- 2026-12-31T00:53Z Rendered the archived 5fb40e057a preview and the three text paths offscreen. Both appearances of Restored session and Text size match all eight saved round 7 images byte for byte.
  - Kit reports Inter Variable for the 11 pt and 10 pt dropdown and 13 pt tabs. A second render will give the tallest Terminal sample enough room for its last cursor row.
- 2026-12-31T00:55Z The 11 pt command “~/site $ yarn test” spans 88.4 pt in Inter, 121.9 pt in ordinary Fira Code and 126 pt in Terminal.
  - Its light-mode ink is 88×13, 121×13 and 125×13 pixels at 1× and 176×24, 241×24 and 249×25 pixels at 2×. Most of the width difference comes from fixed spacing.
  - Terminal cells at 11, 12 and 13 pt are 7×15, 7×15 and 8×18 pixels at 1× and 14×31, 15×33 and 16×35 at 2×. All sample cursor boxes match their cells.
- 2026-12-31T00:55Z checked: Measure the two faces with the same text at 11, 12 and 13 pt at 1× and 2×. Check the actual Terminal grid against other monospace text.
- 2026-12-31T00:57Z I compared the captures and measurements. At 11 pt, ten zeros span 69.4 pt in Inter and 70 pt in Terminal. The command is 43% wider in Terminal, while its letters are nearly the same height. A single multiplier cannot match both examples.
  - The preferred Terminal sample fits 7 pt cells and draws like ordinary Fira Code at about 11.37 pt. The cursor still matches the grid. I sent the measurements and recommendation to Kit and answered the owner on T507.
  - These are offscreen Latin samples on macOS. Linux, other scripts and live input were outside this comparison.
- 2026-12-31T00:57Z checked: Show the closest match to the preferred 11 pt Terminal sample. Describe the effects of scaling on spacing, cursor alignment and other apps, and give Kit a recommendation with the evidence.
- 2026-12-31T00:57Z At 11 pt Terminal fits Fira Code to 11.373 pt. Ordinary Kit mono at this size reproduced four lines pixel for pixel at both scales in both appearances when aligned by row. Inter at 11.0 to 11.2 pt matches the letter heights.
  - Recommend keeping the explicit 11 pt in Terminal. A compact Terminal size can map to it before grid fitting. Keep the same metrics for cursor, selection and pointer.
  - A shared reduction would shrink the already smaller code styles and change wrapping in Tasks, CodeView and recovery keys. These are Mac Latin measurements. The Apps coordinator has the evidence for Kit.
- 2026-12-31T00:58Z done

## Result

Keep the 11 pt Terminal preview. At that size the letter heights are close to the interface face. Fixed character spacing explains most of the extra width in the command.
A general reduction would shrink other code labels without making both commands and numbers match. I shared the comparison with Kit and the owner. The shared scale is unchanged.
