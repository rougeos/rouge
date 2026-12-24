---
id: T1343
title: Files — Carry a browser selection into Copy To and Move To
status: in-progress
owner: Files session agent
area: apps
created: 2026-12-24
updated: 2026-12-24T08:44Z
parent: T797
---

## Goal

T1173 checks the folder chosen for a transfer. The caller still needs to supply the selected rows, cancel a choice that has gone stale and surrender the work to the queue once it accepts the group.

Connect these in a browser controller. Keep the current window, controls, keyboard commands and desktop dialog protocol unchanged. Use generated data only.

## Done when

- [ ] Confirm an ordered visible selection once with the existing local chooser. Try two rapid presses, an old handler, a changed selection, folder or listing, a cancel and an explicit close before admission. Do not dispatch a partial group.
- [ ] After admission check that closing a browser or changing its selection leaves the jobs and speeds with the shared queue. Keep other windows independent. Verify types, structure and targeted tests on both Linux targets.

## Log

- 2026-12-24T08:42Z started
- 2026-12-24T08:44Z FolderCache already checks the caller signal, both listings and directory stamps immediately before group admission. The queue gives each admitted job its own signal. I will bind only the pending choice to its browser and test each side of that boundary.
