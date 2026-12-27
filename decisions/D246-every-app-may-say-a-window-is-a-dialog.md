---
id: D246
title: Every app may say that a window is a dialog, and lend its window to the system's dialogs
status: decided
date: 2026-12-26
decided_by: owner
supersedes: []
superseded_by: []
refined_by: []
refines: [D184]
specs:
  - specs/02-desktop-environment.md
  - desktop/compositor/README.md
---

# D246: Every app may say that a window is a dialog, and lend its window to the system's dialogs

Any app, one in a sandbox included, may tell the desktop that one of its windows is a dialog of another of its windows, and may hand out a reference to a window of its own, so that a dialog of the system's, such as Open or Save, stands above it.

**Status:** decided on 2026-12-26 by the owner, on task T1541. Both have worked since the dialogs of T664 reached `main`, for every app; the owner's word was missing.

## Context

Under D184 an app starts with no permission, and the owner rules on each one that every app gets. The base system's coordinator compared what the desktop offers an app in a sandbox with what had been ruled (T611), and found two small things that had come with the dialogs and had no ruling.

- `xdg_wm_dialog_v1`: a window says that it is a dialog of another window of the same app. The desktop keeps it above that window. If it has to be answered first, the window behind takes no press until it is.
- `zxdg_exporter_v2`: an app gets a reference to a window of its own and gives it to the system, which puts its dialog above that window.

## What was considered

1. **Both, for every app.** Chosen.
2. Only the first. An Open or Save dialog would stand loose on the screen, tied to no window.
3. Only the second. A dialog of another maker's app could slip behind its own window.
4. Neither for now.

## Decision and reasons

The owner chose the first, as recommended. No reason was given beyond the choice.

This is what the coordinator put to the owner with the question:

- The first only ever affects the app's own windows.
- The reference tells nothing about the window: no picture, no size, no place, no title.
- An app in a sandbox can only give out references to its own windows. It cannot use another app's: the other half of the protocol (`zxdg_importer_v2`) is not offered to it.

## What it costs

- An app can block its own window behind a dialog that it never closes. The person can still close or end the app, as with any other app that does not answer.
- Two more protocols to keep for every app from now on.

## Links

- What the desktop offers to whom: `desktop/compositor/src/globals.rs`
- The dialogs: [desktop/compositor/README.md](../desktop/compositor/README.md)
