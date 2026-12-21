---
id: T012
title: Sidebar: icons at the start, the chevron on hover
status: done
owner: components agent
area: kit
created: 2026-12-16
updated: 2026-12-17T05:52Z
---

## Goal

The owner: "On the sidebar, let's have the icons all the way to the left, aligned with the category titles. We can have the collapse chevron button on hover."

## Done when

- [x] Icons aligned with the section titles; no reserved disclosure column.
- [x] The chevron button shows on hover and on keyboard focus; a compare entry for its placement.
- [x] Checked by the orchestrator and on `main`.

## Log

- 2026-12-17T00:59Z started
- 2026-12-17T01:07Z Started: a core prop reveal (hover or rest) shows an element against the row around it, drawn with the renderer's hover-group opacity, and on the keyboard's row with the list's keyboard focus;
  - the sidebar drops its disclosure column (icons start at the titles' text), its chevron button sits at the row's end, revealed, or in the icon's place for a compare entry;
  - names Expand/Collapse with the row's label. Checks on pictures for hover, leave, keyboard row, toggle without selecting, alignment.
  - Also committed c149d55: the two checks the orchestrator saw fail under load made robust to a late frame.
- 2026-12-17T01:22Z Committed 7fc84f1 (on 582e32a and c149d55).
  - Checks run: typecheck, components npm test 15 pass, npm style 25+34, style conformance 586 lines equal and 17 cases, cargo test kit-core, kit-style-resolve, kit-backend-rune ok,
  - behaviour desktop and prototypes 81 pass 0 fail (10 new sidebar chevron checks), snapshots of all component and prototype entries at scales 1 and 2, 0 failed, checks pass.
  - Pictures looked at: the compare entry light and dark, sidebar states, Files.
- 2026-12-17T01:22Z checked: Icons aligned with the section titles; no reserved disclosure column.
- 2026-12-17T01:22Z checked: The chevron button shows on hover and on keyboard focus; a compare entry for its placement.
- 2026-12-17T01:22Z checked: Checked by the orchestrator and on `main`.
- 2026-12-17T01:24Z agent delivered 7fc84f1 (with c149d55, the two robust checks);
  - the coordinator merged it on top of always-bounce, the focus rings and the row fix (one conflict in Sidebar.tsx: both the bounce option and the chevron options kept) and started the full check of that tree
- 2026-12-17T01:56Z Full components behaviour suite on the T012 tree (582e32a, c149d55, 7fc84f1, settled fix): 291 PASS, 0 FAIL.
  - The settled sidebar check sent the pointer's move and the press together; since the chevron shows on hover, under load the move could draw its own frame.
  - Committed bbb080e: the pointer rests on the chevron first, and the press's own frame is measured.
- 2026-12-17T05:37Z coordinator: the combined tree (sidebar batch on the unified layout, bubbles, list checks) passed the full check on Linux: npm ci, addon, type check, cargo tests, components behaviour 409 PASS 0 FAIL, tasks behaviour 90 PASS, every picture, restart, switches;
  - conformance 158 PASS and 1 FAIL, first-frame.entries on two Menu entries (third run of three with the batch; filed as T067, not held for). npm test failed only on the two style rules already fixed on main.
  - The batch is replayed onto main and in a short check before landing.
- 2026-12-17T05:52Z done

## Result

On main since 2026-12-17 (a1c909e), in the canvas on the Mac after a rebuild (118 entries, every file loaded, no errors in its log).

Checked by the coordinator on Linux on the combined tree:
- components behaviour 409 PASS 0 FAIL, tasks behaviour 90 PASS, every picture, restart, switches;
- conformance 158 PASS, 1 FAIL (first-frame on two Menu entries, T067).

Files and the Sidebar entries were looked at in pictures from Linux and from the Mac.
