---
id: T2895
title: Task Manager — Remove transient quit status bar; show failures with Notes' standard banner
status: in-progress
owner: apps-coordinator
area: apps
created: 2026-12-31
updated: 2026-12-31T07:49Z
parent: T506
---

## Goal

Remove the transient bottom status bar in Task Manager that briefly flashes for a few frames while quitting an app; only show a notice if quitting actually fails, using the standard in-window banner pattern used in Notes (and Kit's standard banner component in T2784 once settled).

Owner, 2026-12-30 (M1 Air on Image 34):

The task manager has a sort of weird status bar at the bottom that shows for just a few frames while it's trying to quit an app. We don't need that. Just show it if it failed maybe, and use the standard banner we used with notes.

Keep Quit / Force Quit quiet on success (no brief bottom status strip while the quit request is in flight); if Quit fails, surface the failure with the standard in-window banner used in Notes.

## Done when

- [ ] Remove the transient bottom status bar shown while Task Manager is quitting an app.
- [ ] Show only Quit failures (not in-flight/success states) using the same standard in-window banner pattern as Notes (aligned with T2784).
- [ ] Update Task Manager tests and preview, and verify on both architectures.

## Log

- 2026-12-31T07:47Z started: Compare the brief status strip reported on the Air with the failure banner in T2784. Keep the memory preview in T2887 separate.
- 2026-12-31T07:49Z Kit confirmed the shared Banner at b45173b6d3. Table does not yet reserve space below its last row. Kit is adding that in T2784. The preview uses the current Task Manager and canvas over the shared component at 49daa9cab3.
  - The first offline dependency check lacked the older branch’s package versions. The pinned install passed using a matching project cache.
