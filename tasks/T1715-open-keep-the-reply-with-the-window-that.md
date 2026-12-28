---
id: T1715
title: Open — Keep the reply with the window that accepted the request
status: done
owner: kit-coordinator
area: kit
created: 2026-12-26
updated: 2026-12-26T16:57Z
parent: T1709
---

## Goal

An Open request can bring the wrong Files window forward when the original closes. T1490 reuses a placement for the first browser after the last one closes. That placement can belong to a different folder by the time Kit answers.

In the Kit window host at 7051073c9, mount P and Q, then close Q. Accept an Open for P on root 1. Before Kit looks up the reply, close P and Activate a new window with placement P. The outgoing reply now names root 3. Without Activate it names P after P has closed.

Preserve Open for an existing browser and for one still being created. T1713 covers the separate question of what was drawn.

## Done when

- [x] Reproduce the delayed reply with the real window handler and check what the launcher can focus. A replacement must never inherit the original request, including during the wait for a named window.
- [x] Cover an unchanged target, a closed target, a replacement with the same placement and a cold Open waiting for its first window. Keep normal activation and restore working. Document which reply Files should return.

## Log

- 2026-12-26T15:53Z started
- 2026-12-26T15:53Z Coordinator: read in the source. The reply is a window's id, and Kit looks for the window that has it two turns after the handler has answered. By then another may have it.
  - The rule from now on:
  - The id is bound when the handler answers. If a window with that id is open then, that window is meant and no other: once it has gone, nothing comes forward for the launch.
  - If none is open then, it is the first one that opens with that id, as today, so a cold Open still works.
  - What stays the app's to say: a handler that has waited, and whose window has gone in the meantime, returns false rather than the old id. Kit cannot know that the id now stands for another folder.
- 2026-12-26T16:03Z Built on the same branch (70991828d): the reply means the window that has the id as the handler answers. Checked with the framework's window code and a stand-in for the desktop: still there, closed, closed and replaced, not there yet but opened by the change, and not there at all. The page Launches says what a handler returns.
- 2026-12-26T16:05Z The independent Apps replay on 70991828d passed both close orders and both delayed answers. The original browser got the first request. Closing it before the delayed reply refused that request, even when its replacement reused the same id. This used Kit’s stand-in for the desktop.
- 2026-12-26T16:56Z Apps verified that the landed reconciler and window tests in be8a62d11 match the replay at 70991828d. Kit run 51975667918 passed both architectures. In Files, closing a browser rejects pending and queued Open requests. Settings’ link handler returns no window ID.
- 2026-12-26T16:56Z checked: Reproduce the delayed reply with the real window handler and check what the launcher can focus. A replacement must never inherit the original request, including during the wait for a named window.
- 2026-12-26T16:56Z checked: Cover an unchanged target, a closed target, a replacement with the same placement and a cold Open waiting for its first window. Keep normal activation and restore working. Document which reply Files should return.
- 2026-12-26T16:57Z checked: Reproduce the delayed reply with the real window handler and check what the launcher can focus. A replacement must never inherit the original request, including during the wait for a named window.
- 2026-12-26T16:57Z checked: Cover an unchanged target, a closed target, a replacement with the same placement and a cold Open waiting for its first window. Keep normal activation and restore working. Document which reply Files should return.
- 2026-12-26T16:57Z done

## Result

On main in be8a62d11. The window that a launch is answered with is the one that has the id at that moment, and no window that takes the id later comes forward for it. A cold Open still waits for its first window. What a handler returns is on the page Launches. Apps replayed both orders of closing and both late answers against its real Files code.
