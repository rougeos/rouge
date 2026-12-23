---
id: T789
title: Files — Use the same live folders and history for every view
status: in-progress
owner: Files actions agent
area: apps
created: 2026-12-23
updated: 2026-12-23T12:22Z
parent: T775
---

## Goal

Keep T775’s design round independent. Use the existing folder cache, prepared rows and navigation controller for each view. Support an atomic visit to an ancestor or child with the intended exact selection.

Show no second copy of the listing. Keep an existing selection, search and history when only the view changes. A stale column must never act on a later folder.

## Done when

- [ ] Exercise generated directories with a real cache, duplicate-looking names, search, back and forward and a changed or removed ancestor. Keep the active view independent of a slow sibling and discard stale callbacks.
- [ ] Measure overlapping reads and active watches while moving down a deep tree and leaving it. Exercise window and dialog independence. Keep visual verification and view preference decisions in T775 and T786.

## Log

- 2026-12-23T12:13Z started: Starting on the reviewed navigation and folder reader base, separate from the design. Measure shared listings with real temporary folders and guard column actions against later navigation.
- 2026-12-23T12:16Z The existing navigation controller already updates the path and selection together. Its public type now accepts the selected keys. Neighboring columns reuse useFolder and the prepared rows, then check the committed pane, its current listing and each key before calling go. No filesystem read during the gesture.
  - The focused controller typecheck and original navigation checks passed on the reviewed base without installing packages. Adding cases to that same nonvisual fixture.
- 2026-12-23T12:19Z An isolated walk through 24 generated nested folders with a browser and two active choosers recorded 41 enumerations across 25 unique locations. The first 17 needed one each. At the 16-watch limit, entering and leaving an unwatched pane revalidated it. Three reads overlapped at most.
  - At depth there were 25 listed folders and 26 subscriptions, with at most 16 watches. Back in Home there were 3 subscriptions on one folder, 16 warm cache entries and 8 watches. Closing the cache left zero listeners and watches.
  - The focused tests passed 11 on macOS, including same-sort names, one atomic update, a removed and recreated ancestor and a delayed sibling. The Linux raw byte test skipped.
- 2026-12-23T12:21Z A repeat on the Mac exposed two timing assumptions in the new checks. A late watch notification can still be refreshing a replacement after a visible snapshot appears. It can also trigger a second read after the first was shared. Separating deliberate refresh from the gesture and checking overlap during the held read.
- 2026-12-23T12:22Z Signed local b040722a69d87950982f61c837566a184d8ea7a8. No conflicts with 7fee972a2. The updated checks wait for rows that the cache still accepts and count overlapping reads while the first is held. Navigation and row tests passed three times on macOS, 14 plus the skipped Linux byte case each time.
  - One Linux arm64 navigation run requested through the shared lock at 12:22:17 UTC. Bounded to 180 seconds, reusing existing Node modules. No build or install.
