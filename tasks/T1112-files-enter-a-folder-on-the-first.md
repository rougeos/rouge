---
id: T1112
title: Files — Enter a folder on the first assistive Open action
status: in-progress
owner: Files session agent
area: apps
created: 2026-12-23
updated: 2026-12-23T23:40Z
parent: T1105
---

## Goal

The real AT-SPI client received success for Open while a document was selected, but Files stayed in Home. Reproduce the interaction with the browser and its actual state. Keep navigation and Back history consistent when a single action both selects and opens the folder.

Keep the stale visit and selection checks for desktop requests and chooser callbacks. Leave the approved layout, portal, and document opening unchanged.

## Done when

- [ ] Reproduce the missed first Open. Cover an unselected folder, an already selected folder, Back, and changing selection or location after capturing a callback. Verify the file remains selectable without an Open action.
- [ ] Review the fix with the real session and affected checks. Keep retained dialog and desktop callbacks from changing a later visit. Check types and structure.
- [ ] On the built app invoke one Open on an unselected folder through AT-SPI, then one Back. Check both Linux targets with Kit and land. Keep spoken or braille verification separate.

## Log

- 2026-12-23T23:31Z started
- 2026-12-23T23:32Z Hosted Linux run gh-51463933150 with the same Files code confirmed two failures when a document was selected. Open selected the new folder and reported success. When already selected, the same folder opened and one Back returned.
- 2026-12-23T23:32Z The row action selects through Table before calling Open in the same turn. The SQLite view already holds the selection when navigation compares its previous snapshot. Reproducing with a generated Home, the real browser and the Table row action.
- 2026-12-23T23:37Z Adapting the local replay to Kit’s real reconciler with a controlled native endpoint. The initial React test renderer only had no way to publish the browser’s active commands. The second run is waiting on the shared Apps lock.
- 2026-12-23T23:38Z Replayed through the live JavaScript Kit reconciler, Files startup, Table action and SQLite with generated data. The first row action changed selected from Readme.txt to Study while path stayed Home. The host and its event delivery were controlled.
- 2026-12-23T23:40Z The new integrated regression fails on the base with Home still open. The browser row selection now keeps the exact state it wrote for its matching Open. One Back returns to Home with Study selected. The initial 30 focused checks passed. Checking retained callbacks and alternate input next.
