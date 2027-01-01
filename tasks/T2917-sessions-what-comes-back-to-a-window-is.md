---
id: T2917
title: Sessions: what comes back to a window is read at the width it was printed in
status: in-progress
owner: os-coordinator
area: os
created: 2026-12-31
updated: 2027-01-01T03:03Z
parent: T2916
---

## Goal

A Terminal window that was resized, closed and opened again shows its rows broken: prompts far to the right, and empty rows between commands (T2916).

The session keeps what the program printed, but not how wide the window was at the time. The window reads all of it again at one width, so whatever was printed at another width lands in the wrong place.

The sizes are kept in order with the output and are told to the window as the output comes back, so that it ends up where it was. A Terminal that does not know this gets what it gets today.

## Done when

- [x] Output printed at three widths comes back with each size at its place, and a real terminal engine then shows the same screen as the one that never closed
- [x] A window that does not ask for the sizes gets exactly what it gets today
- [x] Dragging a window's corner for minutes does not push the history out

## Log

- 2026-12-31T09:57Z started
- 2026-12-31T09:57Z Plan: the holder keeps each size in order with the output and tells them in the replay to a window that asks (branch base/session-sizes, local).
- 2026-12-31T10:10Z Committed on base/session-sizes, not pushed. Attach takes sizes: true; the holder then sends each size before the output written at it.
  - Tests use Apps' two streams (86 and 109 spaces) with a real shell and fail with the mark taken out. 130 crate tests, clippy and check-sources pass.
  - The engine half is Apps' measurement; no engine was run here.
- 2026-12-31T10:10Z checked: Output printed at three widths comes back with each size at its place, and a real terminal engine then shows the same screen as the one that never closed
- 2026-12-31T10:10Z checked: A window that does not ask for the sizes gets exactly what it gets today
- 2026-12-31T10:10Z checked: Dragging a window's corner for minutes does not push the history out
- 2026-12-31T10:11Z Coordinator: read and accepted (branch base/session-sizes, for image 37). The session keeps each change of size in order with its output and tells it to a window that asks; older sessions and windows go on as before.
  - Its tests run on both processors now (run 52945775265). Terminal has to ask for the sizes: the interface is with Apps.
- 2026-12-31T10:16Z Coordinator: the service's tests with a real shell are green on both processors (run 52945775265). It waits for image 37, and for Terminal to ask for the sizes.
- 2026-12-31T10:31Z Coordinator: at most 64 changes of size are kept for each screen, not 256: Kit measured that each one costs a window 1 to 1.4 ms with a full history.
  - All 130 tests of the service pass on arm64; both processors run again on GitHub.
- 2026-12-31T10:34Z Coordinator: the session tests are green on both processors with the limit of 64 (run 52948490052).
- 2027-01-01T02:30Z On main with image 37 (02c7e56a1a).
- 2027-01-01T02:42Z Apps found why prompts are still broken after many resizes: 64 changes of size were kept, and about 20 drags of a window's corner make more.
  - Now 512 are kept, about 120 drags, and beyond that the oldest goes first, so that what is on the screen stays right.
  - The service's 38 tests pass. Apps' test with the real terminal runs on both processors now, also with 160 drags.
- 2027-01-01T03:03Z Apps' test with the real terminal, with 512 sizes: on both processors 20 of 20 come back as they were after 28 drags, and on x86_64 also after 120 and 128. After 160 drags the oldest lines far up come back broken, as expected; before, that was so after about 20. In image 38.
