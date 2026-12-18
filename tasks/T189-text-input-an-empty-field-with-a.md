---
id: T189
title: Text input: an empty field with a placeholder collapses to one letter wide
status: queued
owner: kit coordinator
area: kit
created: 2026-12-18
updated: 2026-12-18T10:11Z
---

## Goal

Found by the coordinator on 2026-12-18 in the entry Components, Text input (the Empty column, on the Mac's GPU renderer; the same in the renders of 2026-12-17): a text input with a placeholder and no value, in a row sized by its content, collapses to a few points wide and clips the placeholder to its first letter. A field with a value sizes to its text.

## Done when

- [ ] Said why: what an empty field measures as when its width comes from its content, and whether the placeholder should give it its width (what macOS and the web do)
- [ ] An empty field with a placeholder is at least as wide as its placeholder, or a stated minimum; a check holds it; the entry shows whole placeholders
