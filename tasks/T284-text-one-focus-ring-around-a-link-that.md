---
id: T284
title: Text: one focus ring around a link that wraps, instead of one per line
status: queued
owner: unstarted
area: kit
created: 2026-12-21
updated: 2026-12-21T02:51Z
---

## Goal

Owner, 2026-12-21, answering T212, on a link that wraps over two lines, whose keyboard focus rings (one per line) touch: 'would it be tricky to merge the area when there's overlap so that it's just one big area?'

The coordinator's answer: not very; it is the same one-outline shape over several line boxes that the text selection is getting (T207), so it follows that work.

## Done when

- [ ] An inline run that wraps (a link over two or more lines) shows one focus ring around the union of its line boxes, rounded at its outer corners, instead of one ring per line
- [ ] Checks from the pixels at scale 1 and 2, and the canvas entry 'inline runs' under Components / Text showing it
- [ ] Shown to the owner in the canvas
