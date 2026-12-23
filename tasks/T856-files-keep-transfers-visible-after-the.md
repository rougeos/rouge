---
id: T856
title: Files — Keep transfers visible after the last browser closes
status: in-progress
owner: Files transfer design agent
area: apps
created: 2026-12-23
updated: 2026-12-23T14:42Z
parent: T797
---

## Goal

T799 keeps the work in Files. On closing the last browser, bring back any collapsed transfers in a dedicated window that cannot be closed while needed. Show a conflict there if the transfer needs a choice. Explicit Quit offers finishing then quitting or stopping safely.

Use the existing queue. Keep the production lifecycle and the generated T797 design distinct.

## Done when

- [ ] Show the last-browser close and reopen in the T797 design. Preserve pop-outs and prevent hiding unfinished transfers, including conflicts.
- [ ] Verify the real window lifecycle with Kit, including explicit Quit and a transfer that has committed. Keep one queue and never silently replay interrupted work.

## Log

- 2026-12-23T14:21Z Kit T858 will supply the window close and explicit Quit hooks. Keep the behavior together in Files so the design can be tried separately. OS T859 covers sign-out. On SIGTERM stop safely without opening a late dialog.
- 2026-12-23T14:35Z started: Reviewing six busy transfers in the existing design and rehearsing the last-browser handoff in isolation. Generated data only.
- 2026-12-23T14:37Z On the existing 980 × 600 canvas, six operations plus one conflict request 614 points before the 84 point offset. Collapse also hides pop-outs in the current draft. I am constraining the list, keeping the active choice reachable, and separating collapse from the pop-out state.
  - T858 still owns real close handling. The Kit frame on this branch draws active controls even when no callbacks are attached. Flagged to Kit.
- 2026-12-23T14:42Z Kit up and down buttons now scroll the transfer list. Skip and Keep Both stay in place. Next switches between two conflicts, and Details shows both full names and sizes. The compact sample displays the complete proposed name Trip itinerary 2.pdf.
  - Seven stress states and two additional conflict drawings used the long names from T855. Both themes drew with two pop-outs, the collapsed strip, the last browser closed and explicit Quit. The sample models all three Quit choices and omits speed and remaining time while finishing.
