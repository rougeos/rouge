---
id: T015
title: Unified window layout
status: done
owner: motion agent
area: kit
created: 2026-12-16
updated: 2026-12-17T05:15Z
---

## Goal

The owner: "The toolbar doesn't have a separator, the top background and sidebar background are just one background. The content section is rounded, and has a padding in all directions (small right/bottom)."

A trial, built as a choice of the window component.

## Done when

- [x] Files and Messages use it; a compare entry beside the divided layout.
- [x] The content card's scroll bar clears its corner (needs the insets).
- [ ] Checked by the orchestrator and on `main`.

## Log

- 2026-12-17T01:21Z assigned: motion agent
- 2026-12-17T01:31Z started
- 2026-12-17T02:27Z Waited about 4 minutes for a slot on the shared lock (a 1 s check script, scale 2).
- 2026-12-17T05:06Z Interrupted about 2.5 hours (the Mac was offline); the snapshot run in flight had finished. Before that: about 4 minutes waiting for a lock slot.
- 2026-12-17T05:06Z checked: Files and Messages use it; a compare entry beside the divided layout.
- 2026-12-17T05:06Z checked: The content card's scroll bar clears its corner (needs the insets).
- 2026-12-17T05:06Z Ready for review: commit 5ecd353 on branch t015-unified-layout (on main 7dae758).
  - WindowFrame layout="unified" (prop name: layout, values divided | unified; WindowContent for the card; useWindowLayout/useInWindowCard).
  - New token color-chrome: #ececec light, #262626 dark; card edge contrast 1.19:1 light, 1.24:1 dark, plus a 0.5 pt line-1 hairline. Card inset 8, radius 10 (rounded-window-card).
  - Entries: Files and Messages 'window layout (compare)', 'Files: unified tone (compare)' (chrome+hairline, surface-3, no hairline).
  - Checks: window-layout.mjs 28/28 at scale 1 and 2; checks.mjs passes on all 11 prototype entries at both scales; tsc clean. Not run: the prototypes' behaviour suite.
- 2026-12-17T05:14Z done
- 2026-12-17T05:15Z after landing: two style rules failed on main (physical left/right paddings in the window bar and card, from T014 and T015; the card's hairline ring read as a focus style).
  - The coordinator's short check had skipped the unit tests. Fixed forward the same hour: start/end classes, the card allowed like the frame; unit tests all pass, Files' picture is byte-identical.
  - The short lane now always includes npm test.

## Result

The unified window layout:
- one background for the bar and the sidebar (a tone of its own, since we have no material yet), the content on a rounded card inset at the right and the bottom, a hairline on the card;
- Files and Messages use it, with compare entries beside the divided layout and for the tone.

Checked by the coordinator on Linux (type check, all pictures with the layout check at both scales, 248 behaviour checks) and on main;

the owner's open canvas hot-reloaded it (114 entries, no errors) and the Mac's own rendering of Files was looked at.
