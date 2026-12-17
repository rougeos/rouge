---
id: T012
title: Sidebar: icons at the start, the chevron on hover
status: in-progress
owner: components agent
area: kit
created: 2026-12-16
updated: 2026-12-17T01:07Z
---

## Goal

The owner: "On the sidebar, let's have the icons all the way to the left, aligned with the category titles. We can have the collapse chevron button on hover."

## Done when

- [ ] Icons aligned with the section titles; no reserved disclosure column.
- [ ] The chevron button shows on hover and on keyboard focus; a compare entry for its placement.
- [ ] Checked by the orchestrator and on `main`.

## Log

- 2026-12-17T00:59Z started
- 2026-12-17T01:07Z Started: a core prop reveal (hover or rest) shows an element against the row around it, drawn with the renderer's hover-group opacity, and on the keyboard's row with the list's keyboard focus; the sidebar drops its disclosure column (icons start at the titles' text), its chevron button sits at the row's end, revealed, or in the icon's place for a compare entry; names Expand/Collapse with the row's label. Checks on pictures for hover, leave, keyboard row, toggle without selecting, alignment. Also committed c149d55: the two checks the orchestrator saw fail under load made robust to a late frame.
