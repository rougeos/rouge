---
id: T1300
title: Files — Trace closing a browser just as it asks another app to open
status: in-progress
owner: Files session agent
area: apps
created: 2026-12-24
updated: 2026-12-24T07:13Z
parent: T644
---

## Goal

Kit T1230 keeps launch requests alive through a normal last-window close once Kit receives them. T1266 can take a press before the folder selection arrives. Find what actually reaches Kit from Files on either side of closing a window.

Review the existing one-file, many-file and installed app controllers with private generated replies. No visible launch, desktop service calls, changes to the design or user documents.

## Done when

- [ ] Compare closing while selecting, looking up a viewer, submitting and awaiting an answer. Count exact calls, canceled requests, press use and any stale action after reopening. Include a submission already accepted by Kit and a save of the default choice.
- [ ] Separate the Files and Kit responsibilities. Report any lost or duplicate delivery, stale preference write or new window that responds to the earlier request, with a minimal repeatable case. Leave real desktop and signal behavior to the relevant installed checks.

## Log

- 2026-12-24T07:07Z started
- 2026-12-24T07:08Z 6783556a2 contains Kit T1230 and Files T1266. The current Files table enables Open only for folders. I will mount the existing document, group and installed-app controllers against real Kit JavaScript with recorded replies. Native code counts Open and Start through return, while viewer lookup and saving a default use separate threads outside that hold.
- 2026-12-24T07:11Z The package runs without a window, so a normal last-browser close keeps the process alive. With a generated in-memory FilesWindows database and the Kit JS reconciler, a held selection sent zero calls on close and exactly one with the retained press when still current.
  - A forced callback in the close handler's turn, before unmount, rejected with Unknown Files window. Checking other routes and later event turns separately. The table does not expose those file actions yet.
- 2026-12-24T07:13Z For one file, several files and an installed app, immediate and delayed close each left the submitted request alone. An old reply did not change a fresh request for the same target. A completed or canceled lookup plus an old viewer action sent no stale launch or write after unmount.
  - Forcing a retained callback before React teardown still reached Kit for grouped Open and Start, or canceled a request. If deleting the saved row was refused, the retained default action also reached Open and Save. This is a controller integration gap. Native late input was not exercised.
