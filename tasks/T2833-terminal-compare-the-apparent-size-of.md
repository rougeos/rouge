---
id: T2833
title: Terminal — Compare the apparent size of monospace and interface text
status: in-progress
owner: Apps font comparison
area: apps
created: 2026-12-31
updated: 2026-12-31T00:50Z
parent: T507
---

## Goal

The owner, 2026-12-30, on T507

“11pt feels good. But it looks like we have a strong sizing difference between our serif font and our mono font. Could we maybe do something to scale the mono font so that it can be used on the same scale? Get a new agent on it with a new task.”

Find out which faces the preview actually draws. Compare text at equal point sizes and explain how to keep the preferred Terminal appearance while using the same size scale elsewhere. Share the evidence with Kit before changing any shared text settings.

## Done when

- [ ] Measure the two faces with the same text at 11, 12 and 13 pt at 1× and 2×. Check the actual Terminal grid against other monospace text.
- [ ] Show the closest match to the preferred 11 pt Terminal sample. Describe the effects of scaling on spacing, cursor alignment and other apps, and give Kit a recommendation with the evidence.

## Log

- 2026-12-31T00:50Z started: Comparing the same glyphs in the Terminal preview grid, Kit monospace and the interface at both display scales.
