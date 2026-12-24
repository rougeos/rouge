---
id: T1300
title: Files — Trace closing a browser just as it asks another app to open
status: in-progress
owner: Files session agent
area: apps
created: 2026-12-24
updated: 2026-12-24T07:08Z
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
