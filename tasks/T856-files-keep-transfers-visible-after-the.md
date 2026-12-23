---
id: T856
title: Files — Keep transfers visible after the last browser closes
status: in-progress
owner: Files transfer design agent
area: apps
created: 2026-12-23
updated: 2026-12-23T14:58Z
blocked: Waiting for Kit T858 to verify native window close and Quit. The design round continues in T797.
parent: T797
---

## Goal

T799 keeps the work in Files. On closing the last browser, bring back any collapsed transfers in a dedicated window that cannot be closed while needed. Show a conflict there if the transfer needs a choice. Explicit Quit offers finishing then quitting or stopping safely.

Use the existing queue. Keep the production lifecycle and the generated T797 design distinct.

## Done when

- [x] Show the last-browser close and reopen in the T797 design. Preserve pop-outs and prevent hiding unfinished transfers, including conflicts.
- [ ] Verify the real window lifecycle with Kit, including explicit Quit and a transfer that has committed. Keep one queue and never silently replay interrupted work.

## Log

- 2026-12-23T14:21Z Kit T858 will supply the window close and explicit Quit hooks. Keep the behavior together in Files so the design can be tried separately. OS T859 covers sign-out. On SIGTERM stop safely without opening a late dialog.
- 2026-12-23T14:35Z started: Reviewing six busy transfers in the existing design and rehearsing the last-browser handoff in isolation. Generated data only.
- 2026-12-23T14:37Z On the existing 980 × 600 canvas, six operations plus one conflict request 614 points before the 84 point offset. Collapse also hides pop-outs in the current draft. I am constraining the list, keeping the active choice reachable, and separating collapse from the pop-out state.
  - T858 still owns real close handling. The Kit frame on this branch draws active controls even when no callbacks are attached. Flagged to Kit.
- 2026-12-23T14:42Z Kit up and down buttons now scroll the transfer list. Skip and Keep Both stay in place. Next switches between two conflicts, and Details shows both full names and sizes. The compact sample displays the complete proposed name Trip itinerary 2.pdf.
  - Seven stress states and two additional conflict drawings used the long names from T855. Both themes drew with two pop-outs, the collapsed strip, the last browser closed and explicit Quit. The sample models all three Quit choices and omits speed and remaining time while finishing.
- 2026-12-23T14:42Z Signed design e4f621713 on kit/t797-files-transfers-design. Scoped Files typecheck passed. Copy and move, compact, last browser closed and quit drew offscreen in light and dark. The existing loader and Kit progress control remain local overlays.
  - Close Browser restores collapsed work without dropping pop-outs. Reopen Browser restores the strip. The dedicated window has a lock and ignores close and minimize while needed. The frame still draws its colored lights until T858.
  - The queue, choices and safe stop are simulated. Native lifecycle, committed work and installed checks remain separate. No real transfers, push or workflow.
- 2026-12-23T14:42Z checked: Show the last-browser close and reopen in the T797 design. Preserve pop-outs and prevent hiding unfinished transfers, including conflicts.
- 2026-12-23T14:43Z checked: Show the last-browser close and reopen in the T797 design. Preserve pop-outs and prevent hiding unfinished transfers, including conflicts.
- 2026-12-23T14:43Z blocked: Waiting for Kit T858 to verify native window close and Quit. The design round continues in T797.
- 2026-12-23T14:50Z Read the OS design in T859, spec 34 §5 and the app guide. Through Kit T858, report all active Files transfers in one localized summary while work is unfinished and clear it when idle. Sign-out may proceed immediately. SIGTERM must be safe even if the session gives no time for cleanup. Leave the login service connection to Kit.
- 2026-12-23T14:56Z Read the proposed Kit interface at cc6f4581e. Accepted one public description for the whole queue, including conflicts and finalization. Use only the operation and count. Disable close and minimize on the only remaining progress window. D225 still keeps Quit out of the Files menu. The sample Quit button imitates an external request.
  - SIGTERM has a proposed 200 ms callback. Do not depend on that time to finish cleanup. The ordinary Quit path can await an outcome. Asked Kit to avoid a gap between closing the last browser and restoring the dedicated view as required by D524.
- 2026-12-23T14:58Z OS agreed in #6523 to the uninterrupted handoff in Kit T858. The system unit allows our apps five seconds on termination, distinct from Kit’s proposed 200 ms callback. Neither is a transfer completion guarantee.
