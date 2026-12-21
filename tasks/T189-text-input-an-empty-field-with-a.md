---
id: T189
title: Text input: an empty field with a placeholder collapses to one letter wide
status: done
owner: kit coordinator
area: kit
created: 2026-12-18
updated: 2026-12-18T12:01Z
---

## Goal

Found by the coordinator on 2026-12-18 in the entry Components, Text input (the Empty column, on the Mac's GPU renderer; the same in the renders of 2026-12-17):
- a text input with a placeholder and no value,
- in a row sized by its content,
- collapses to a few points wide and clips the placeholder to its first letter.

A field with a value sizes to its text.

## Done when

- [x] Said why: what an empty field measures as when its width comes from its content, and whether the placeholder should give it its width (what macOS and the web do)
- [x] An empty field with a placeholder is at least as wide as its placeholder, or a stated minimum; a check holds it; the entry shows whole placeholders

## Log

- 2026-12-18T10:47Z started
- 2026-12-18T10:50Z Cause: the renderer measures a single-line field's width from its text alone (the placeholder is measured only for the height of an empty multi-line field), so an empty field whose width comes from its content is its padding and a sliver, and the placeholder is clipped to one letter.
  - Fix on kit/t189 in textInput.tsx: an invisible copy of the placeholder (no height, the field's font and side padding, role none) gives the field's layout at least the placeholder's width;
  - it stays while text is typed so the field does not jump narrower at the first character. Check field.empty-as-wide-as-placeholder in the main part.
  - Checks on the local build machine (remote answers but is busy).
- 2026-12-18T11:09Z Pushed kit/t189 at 9d1a0dbd (c2165c2c plus a merge of origin/main).
  - Local build machine: pictures 632/632, 626 identical, differing only in the text input entry (every Empty field shows its whole placeholder, scale 1 and 2) and the motion loops entry (not deterministic).
  - Trees, with generated ids set aside: the same, but the text input entry and loops; the hidden copy is not in the accessibility tree.
  - Check field.empty-as-wide-as-placeholder: 21.7 pt on main (fails), 106.7 pt here (passes). tsc clean, components unit 31/31, canvas examples 8/8, behaviour main passes. Run 50282800365.
- 2026-12-18T11:10Z checked: Said why: what an empty field measures as when its width comes from its content, and whether the placeholder should give it its width (what macOS and the web do)
- 2026-12-18T11:10Z checked: An empty field with a placeholder is at least as wide as its placeholder, or a stated minimum; a check holds it; the entry shows whole placeholders
- 2026-12-18T11:27Z Run 50282800365 on kit/t189 (9d1a0dbd) passed, arm64, all 7 jobs. Ready for the coordinator to land.
- 2026-12-18T11:27Z Landed on main as 87cd60f8 (run 50282800365 read: arm64 green; merged tree type-checked). The entry's Empty column read by the coordinator: whole placeholders in all five rows.
- 2026-12-18T12:01Z done

## Result

Landed as 87cd60f8: an empty text input is as wide as its placeholder. Main's run 50285756368 on that commit read by the coordinator: passed, both architectures and the macOS compile.

The entry's Empty column looked at: whole placeholders in all five rows.
