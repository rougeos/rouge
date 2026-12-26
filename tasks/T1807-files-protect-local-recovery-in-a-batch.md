---
id: T1807
title: Files — Protect local recovery in a batch of windows forgotten by the desktop
status: queued
owner: Files recovery agent
area: apps
created: 2026-12-26
updated: 2026-12-26T22:07Z
parent: T1678
---

## Goal

Kit T1771 is on main. Combine its actual forgottenWindows reader with the Files startup and SQLite checks from T1794 and T1678. Test the complete path privately on generated data. A positive desktop answer by itself cannot discard a folder the person might still need.

Use an explicit simulated local release for a saved window lifetime. Keep every row when local recovery is undecided. Leave the choice in T1678 to the owner. Do not enable deletion in the app.

## Done when

- [ ] Exercise a mixed batch with confirmed and uncertain releases using the landed Kit client, Files and SQLite. Check a delayed restore, an opening request, a reused placement, an older desktop and a failed write. Compare the rows in a fresh reader.
- [ ] Show that the independent release applies only to its original window and that failure cannot leave half a batch behind. Provide a private replay, controls and the remaining limits without choosing a recovery policy.
