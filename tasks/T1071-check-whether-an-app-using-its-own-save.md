---
id: T1071
title: Check whether an app using its own Save dialog can lose a document on exit
status: queued
owner: OS coordinator
area: os
created: 2026-12-23
updated: 2026-12-23T21:49Z
parent: T277
---

## Goal

The hosted arm64 trial in T935 found that gedit saves to a temporary home even when the desktop offers a file chooser. It never asked the portal. The file disappeared when the test ended the app. The trial used Flatpak 1.18.6 and a forced stop. It did not cover the OS image or a normal exit.

Check on the image with the actual permission rules. Files cannot catch a Save that never reaches the desktop. Keep access to the real home unchanged. Use only generated documents in a disposable test account.

## Done when

- [ ] Save unique contents in an app using its own dialog and a portal-aware control. Distinguish a failed Save from apparent success. Check the bytes after normal exit and relaunch separately from a forced stop.
- [ ] If a successful Save vanishes, identify a way to avoid silent loss without giving access to the account home. Take any new storage or permissions decision to the owner. Tell Apps and Kit what the Store and Files can promise.
