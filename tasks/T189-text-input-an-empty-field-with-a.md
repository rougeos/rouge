---
id: T189
title: Text input: an empty field with a placeholder collapses to one letter wide
status: in-progress
owner: kit coordinator
area: kit
created: 2026-12-18
updated: 2026-12-18T10:50Z
---

## Goal

Found by the coordinator on 2026-12-18 in the entry Components, Text input (the Empty column, on the Mac's GPU renderer; the same in the renders of 2026-12-17): a text input with a placeholder and no value, in a row sized by its content, collapses to a few points wide and clips the placeholder to its first letter. A field with a value sizes to its text.

## Done when

- [ ] Said why: what an empty field measures as when its width comes from its content, and whether the placeholder should give it its width (what macOS and the web do)
- [ ] An empty field with a placeholder is at least as wide as its placeholder, or a stated minimum; a check holds it; the entry shows whole placeholders

## Log

- 2026-12-18T10:47Z started
- 2026-12-18T10:50Z Cause: the renderer measures a single-line field's width from its text alone (the placeholder is measured only for the height of an empty multi-line field), so an empty field whose width comes from its content is its padding and a sliver, and the placeholder is clipped to one letter. Fix on kit/t189 in textInput.tsx: an invisible copy of the placeholder (no height, the field's font and side padding, role none) gives the field's layout at least the placeholder's width; it stays while text is typed so the field does not jump narrower at the first character. Check field.empty-as-wide-as-placeholder in the main part. Checks on the local build machine (remote answers but is busy).
